use crate::{
    BytecodeBlock, BytecodeFunction, BytecodeInstruction, BytecodeModule, BytecodeOp,
    BytecodeTerminator,
};
use inl_ir::{
    AssignOp, BinaryOp, BlockId, Constant, IrGlobal, IrParameter, IrType, IrTypeDeclaration,
    UnaryOp, ValueId,
};

pub const BYTECODE_MAGIC: &[u8; 4] = b"INBC";
pub const BYTECODE_VERSION: u16 = 1;
const MAX_ITEMS: usize = 1_000_000;
const MAX_STRING_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeFormatError {
    pub message: String,
}
impl std::fmt::Display for BytecodeFormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for BytecodeFormatError {}
fn error(message: impl Into<String>) -> BytecodeFormatError {
    BytecodeFormatError {
        message: message.into(),
    }
}

pub fn serialize(module: &BytecodeModule) -> Result<Vec<u8>, BytecodeFormatError> {
    if module.version != BYTECODE_VERSION {
        return Err(error(format!(
            "unsupported bytecode version {}",
            module.version
        )));
    }
    let mut w = Writer { bytes: Vec::new() };
    w.bytes.extend_from_slice(BYTECODE_MAGIC);
    w.u16(module.version);
    w.string(&module.name)?;
    w.len(module.globals.len())?;
    for global in &module.globals {
        w.string(&global.name)?;
        w.ty(&global.ty, 0)?;
        w.bool(global.mutable);
        w.option(&global.initializer, |w, c| w.constant(c))?;
    }
    w.len(module.type_declarations.len())?;
    for declaration in &module.type_declarations {
        w.string(&declaration.name)?;
        w.string(&declaration.kind)?;
    }
    w.len(module.functions.len())?;
    for function in &module.functions {
        w.function(function)?;
    }
    Ok(w.bytes)
}

pub fn deserialize(bytes: &[u8]) -> Result<BytecodeModule, BytecodeFormatError> {
    let mut r = Reader { bytes, offset: 0 };
    if r.take(4)? != BYTECODE_MAGIC {
        return Err(error("invalid bytecode magic; expected INBC"));
    }
    let version = r.u16()?;
    if version != BYTECODE_VERSION {
        return Err(error(format!("unsupported bytecode version {version}")));
    }
    let name = r.string()?;
    let globals = r.vector(|r| {
        Ok(IrGlobal {
            name: r.string()?,
            ty: r.ty(0)?,
            mutable: r.bool()?,
            initializer: r.option(|r| r.constant())?,
        })
    })?;
    let type_declarations = r.vector(|r| {
        Ok(IrTypeDeclaration {
            name: r.string()?,
            kind: r.string()?,
        })
    })?;
    let functions = r.vector(|r| r.function())?;
    if r.offset != bytes.len() {
        return Err(error(format!(
            "{} trailing bytes after bytecode module",
            bytes.len() - r.offset
        )));
    }
    Ok(BytecodeModule {
        name,
        version,
        globals,
        type_declarations,
        functions,
    })
}

struct Writer {
    bytes: Vec<u8>,
}
impl Writer {
    fn u8(&mut self, v: u8) {
        self.bytes.push(v);
    }
    fn bool(&mut self, v: bool) {
        self.u8(u8::from(v));
    }
    fn u16(&mut self, v: u16) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }
    fn u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }
    fn len(&mut self, n: usize) -> Result<(), BytecodeFormatError> {
        if n > MAX_ITEMS {
            return Err(error("collection exceeds bytecode format limit"));
        }
        self.u32(n as u32);
        Ok(())
    }
    fn string(&mut self, s: &str) -> Result<(), BytecodeFormatError> {
        if s.len() > MAX_STRING_BYTES {
            return Err(error("string exceeds bytecode format limit"));
        }
        self.u32(s.len() as u32);
        self.bytes.extend_from_slice(s.as_bytes());
        Ok(())
    }
    fn option<T>(
        &mut self,
        value: &Option<T>,
        f: impl FnOnce(&mut Self, &T) -> Result<(), BytecodeFormatError>,
    ) -> Result<(), BytecodeFormatError> {
        self.bool(value.is_some());
        if let Some(v) = value {
            f(self, v)?;
        }
        Ok(())
    }
    fn values(&mut self, values: &[ValueId]) -> Result<(), BytecodeFormatError> {
        self.len(values.len())?;
        for v in values {
            self.u32(v.0);
        }
        Ok(())
    }
    fn ty(&mut self, ty: &IrType, depth: usize) -> Result<(), BytecodeFormatError> {
        if depth > 128 {
            return Err(error("type nesting exceeds bytecode format limit"));
        }
        match ty {
            IrType::Unknown => self.u8(0),
            IrType::Void => self.u8(1),
            IrType::Bool => self.u8(2),
            IrType::I64 => self.u8(3),
            IrType::F64 => self.u8(4),
            IrType::String => self.u8(5),
            IrType::Char => self.u8(6),
            IrType::Named(n) => {
                self.u8(7);
                self.string(n)?;
            }
            IrType::Array(t) => {
                self.u8(8);
                self.ty(t, depth + 1)?;
            }
            IrType::Tuple(ts) => {
                self.u8(9);
                self.len(ts.len())?;
                for t in ts {
                    self.ty(t, depth + 1)?;
                }
            }
            IrType::Function {
                parameters,
                return_type,
            } => {
                self.u8(10);
                self.len(parameters.len())?;
                for t in parameters {
                    self.ty(t, depth + 1)?;
                }
                self.ty(return_type, depth + 1)?;
            }
        }
        Ok(())
    }
    fn constant(&mut self, c: &Constant) -> Result<(), BytecodeFormatError> {
        match c {
            Constant::Integer(v) => {
                self.u8(0);
                self.string(v)?
            }
            Constant::Float(v) => {
                self.u8(1);
                self.string(v)?
            }
            Constant::String(v) => {
                self.u8(2);
                self.string(v)?
            }
            Constant::Character(v) => {
                self.u8(3);
                self.string(v)?
            }
            Constant::Boolean(v) => {
                self.u8(4);
                self.bool(*v)
            }
            Constant::Null => self.u8(5),
        }
        Ok(())
    }
    fn unary(&mut self, op: UnaryOp) {
        self.u8(match op {
            UnaryOp::Positive => 0,
            UnaryOp::Negative => 1,
            UnaryOp::Not => 2,
            UnaryOp::BitwiseNot => 3,
        });
    }
    fn binary(&mut self, op: BinaryOp) {
        self.u8(match op {
            BinaryOp::Add => 0,
            BinaryOp::Subtract => 1,
            BinaryOp::Multiply => 2,
            BinaryOp::Divide => 3,
            BinaryOp::Remainder => 4,
            BinaryOp::Equal => 5,
            BinaryOp::NotEqual => 6,
            BinaryOp::Less => 7,
            BinaryOp::Greater => 8,
            BinaryOp::LessEqual => 9,
            BinaryOp::GreaterEqual => 10,
            BinaryOp::And => 11,
            BinaryOp::Or => 12,
            BinaryOp::BitwiseAnd => 13,
            BinaryOp::BitwiseOr => 14,
            BinaryOp::BitwiseXor => 15,
            BinaryOp::ShiftLeft => 16,
            BinaryOp::ShiftRight => 17,
            BinaryOp::Range => 18,
            BinaryOp::RangeInclusive => 19,
        });
    }
    fn assign(&mut self, op: AssignOp) {
        self.u8(match op {
            AssignOp::Assign => 0,
            AssignOp::Add => 1,
            AssignOp::Subtract => 2,
            AssignOp::Multiply => 3,
            AssignOp::Divide => 4,
            AssignOp::Remainder => 5,
        });
    }
    fn function(&mut self, f: &BytecodeFunction) -> Result<(), BytecodeFormatError> {
        self.string(&f.name)?;
        self.len(f.parameters.len())?;
        for p in &f.parameters {
            self.string(&p.name)?;
            self.ty(&p.ty, 0)?;
        }
        self.ty(&f.return_type, 0)?;
        self.u32(f.entry.0);
        self.len(f.blocks.len())?;
        for b in &f.blocks {
            self.u32(b.id.0);
            self.string(&b.name)?;
            self.len(b.instructions.len())?;
            for i in &b.instructions {
                self.option(&i.destination, |w, v| {
                    w.u32(v.0);
                    Ok(())
                })?;
                self.ty(&i.ty, 0)?;
                self.operation(&i.operation)?;
            }
            self.terminator(&b.terminator);
        }
        Ok(())
    }
    fn operation(&mut self, op: &BytecodeOp) -> Result<(), BytecodeFormatError> {
        match op {
            BytecodeOp::LoadConstant(c) => {
                self.u8(0);
                self.constant(c)?
            }
            BytecodeOp::LoadName(n) => {
                self.u8(1);
                self.string(n)?
            }
            BytecodeOp::StoreName { name, value } => {
                self.u8(2);
                self.string(name)?;
                self.u32(value.0)
            }
            BytecodeOp::Unary { op, operand } => {
                self.u8(3);
                self.unary(*op);
                self.u32(operand.0)
            }
            BytecodeOp::Binary { op, left, right } => {
                self.u8(4);
                self.binary(*op);
                self.u32(left.0);
                self.u32(right.0)
            }
            BytecodeOp::Call { callee, arguments } => {
                self.u8(5);
                self.u32(callee.0);
                self.values(arguments)?
            }
            BytecodeOp::GetMember { object, name } => {
                self.u8(6);
                self.u32(object.0);
                self.string(name)?
            }
            BytecodeOp::GetIndex { object, index } => {
                self.u8(7);
                self.u32(object.0);
                self.u32(index.0)
            }
            BytecodeOp::BuildArray(v) => {
                self.u8(8);
                self.values(v)?
            }
            BytecodeOp::BuildTuple(v) => {
                self.u8(9);
                self.values(v)?
            }
            BytecodeOp::BuildStruct { name, fields } => {
                self.u8(10);
                self.string(name)?;
                self.len(fields.len())?;
                for (n, v) in fields {
                    self.string(n)?;
                    self.u32(v.0);
                }
            }
            BytecodeOp::Cast { value, target } => {
                self.u8(11);
                self.u32(value.0);
                self.ty(target, 0)?
            }
            BytecodeOp::Propagate(v) => {
                self.u8(12);
                self.u32(v.0)
            }
            BytecodeOp::Assign { name, op, value } => {
                self.u8(13);
                self.string(name)?;
                self.assign(*op);
                self.u32(value.0)
            }
        }
        Ok(())
    }
    fn terminator(&mut self, t: &BytecodeTerminator) {
        match t {
            BytecodeTerminator::Jump(b) => {
                self.u8(0);
                self.u32(b.0)
            }
            BytecodeTerminator::JumpIf {
                condition,
                then_block,
                else_block,
            } => {
                self.u8(1);
                self.u32(condition.0);
                self.u32(then_block.0);
                self.u32(else_block.0)
            }
            BytecodeTerminator::Return(v) => {
                self.u8(2);
                self.bool(v.is_some());
                if let Some(v) = v {
                    self.u32(v.0);
                }
            }
            BytecodeTerminator::Throw(v) => {
                self.u8(3);
                self.u32(v.0)
            }
            BytecodeTerminator::Trap => self.u8(4),
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    offset: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], BytecodeFormatError> {
        let end = self
            .offset
            .checked_add(n)
            .ok_or_else(|| error("bytecode offset overflow"))?;
        if end > self.bytes.len() {
            return Err(error("unexpected end of bytecode"));
        }
        let out = &self.bytes[self.offset..end];
        self.offset = end;
        Ok(out)
    }
    fn u8(&mut self) -> Result<u8, BytecodeFormatError> {
        Ok(self.take(1)?[0])
    }
    fn bool(&mut self) -> Result<bool, BytecodeFormatError> {
        match self.u8()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(error("invalid boolean encoding")),
        }
    }
    fn u16(&mut self) -> Result<u16, BytecodeFormatError> {
        Ok(u16::from_le_bytes(
            self.take(2)?.try_into().expect("fixed length"),
        ))
    }
    fn u32(&mut self) -> Result<u32, BytecodeFormatError> {
        Ok(u32::from_le_bytes(
            self.take(4)?.try_into().expect("fixed length"),
        ))
    }
    fn len(&mut self) -> Result<usize, BytecodeFormatError> {
        let n = self.u32()? as usize;
        if n > MAX_ITEMS {
            Err(error("collection exceeds bytecode format limit"))
        } else {
            Ok(n)
        }
    }
    fn string(&mut self) -> Result<String, BytecodeFormatError> {
        let n = self.u32()? as usize;
        if n > MAX_STRING_BYTES {
            return Err(error("string exceeds bytecode format limit"));
        }
        String::from_utf8(self.take(n)?.to_vec())
            .map_err(|_| error("invalid UTF-8 string in bytecode"))
    }
    fn option<T>(
        &mut self,
        f: impl FnOnce(&mut Self) -> Result<T, BytecodeFormatError>,
    ) -> Result<Option<T>, BytecodeFormatError> {
        if self.bool()? {
            Ok(Some(f(self)?))
        } else {
            Ok(None)
        }
    }
    fn vector<T>(
        &mut self,
        mut f: impl FnMut(&mut Self) -> Result<T, BytecodeFormatError>,
    ) -> Result<Vec<T>, BytecodeFormatError> {
        let n = self.len()?;
        (0..n).map(|_| f(self)).collect()
    }
    fn values(&mut self) -> Result<Vec<ValueId>, BytecodeFormatError> {
        self.vector(|r| Ok(ValueId(r.u32()?)))
    }
    fn ty(&mut self, depth: usize) -> Result<IrType, BytecodeFormatError> {
        if depth > 128 {
            return Err(error("type nesting exceeds bytecode format limit"));
        }
        Ok(match self.u8()? {
            0 => IrType::Unknown,
            1 => IrType::Void,
            2 => IrType::Bool,
            3 => IrType::I64,
            4 => IrType::F64,
            5 => IrType::String,
            6 => IrType::Char,
            7 => IrType::Named(self.string()?),
            8 => IrType::Array(Box::new(self.ty(depth + 1)?)),
            9 => IrType::Tuple(self.vector(|r| r.ty(depth + 1))?),
            10 => {
                let parameters = self.vector(|r| r.ty(depth + 1))?;
                let return_type = Box::new(self.ty(depth + 1)?);
                IrType::Function {
                    parameters,
                    return_type,
                }
            }
            _ => return Err(error("unknown IR type tag")),
        })
    }
    fn constant(&mut self) -> Result<Constant, BytecodeFormatError> {
        Ok(match self.u8()? {
            0 => Constant::Integer(self.string()?),
            1 => Constant::Float(self.string()?),
            2 => Constant::String(self.string()?),
            3 => Constant::Character(self.string()?),
            4 => Constant::Boolean(self.bool()?),
            5 => Constant::Null,
            _ => return Err(error("unknown constant tag")),
        })
    }
    fn unary(&mut self) -> Result<UnaryOp, BytecodeFormatError> {
        Ok(match self.u8()? {
            0 => UnaryOp::Positive,
            1 => UnaryOp::Negative,
            2 => UnaryOp::Not,
            3 => UnaryOp::BitwiseNot,
            _ => return Err(error("unknown unary opcode")),
        })
    }
    fn binary(&mut self) -> Result<BinaryOp, BytecodeFormatError> {
        Ok(match self.u8()? {
            0 => BinaryOp::Add,
            1 => BinaryOp::Subtract,
            2 => BinaryOp::Multiply,
            3 => BinaryOp::Divide,
            4 => BinaryOp::Remainder,
            5 => BinaryOp::Equal,
            6 => BinaryOp::NotEqual,
            7 => BinaryOp::Less,
            8 => BinaryOp::Greater,
            9 => BinaryOp::LessEqual,
            10 => BinaryOp::GreaterEqual,
            11 => BinaryOp::And,
            12 => BinaryOp::Or,
            13 => BinaryOp::BitwiseAnd,
            14 => BinaryOp::BitwiseOr,
            15 => BinaryOp::BitwiseXor,
            16 => BinaryOp::ShiftLeft,
            17 => BinaryOp::ShiftRight,
            18 => BinaryOp::Range,
            19 => BinaryOp::RangeInclusive,
            _ => return Err(error("unknown binary opcode")),
        })
    }
    fn assign(&mut self) -> Result<AssignOp, BytecodeFormatError> {
        Ok(match self.u8()? {
            0 => AssignOp::Assign,
            1 => AssignOp::Add,
            2 => AssignOp::Subtract,
            3 => AssignOp::Multiply,
            4 => AssignOp::Divide,
            5 => AssignOp::Remainder,
            _ => return Err(error("unknown assignment opcode")),
        })
    }
    fn function(&mut self) -> Result<BytecodeFunction, BytecodeFormatError> {
        let name = self.string()?;
        let parameters = self.vector(|r| {
            Ok(IrParameter {
                name: r.string()?,
                ty: r.ty(0)?,
            })
        })?;
        let return_type = self.ty(0)?;
        let entry = BlockId(self.u32()?);
        let blocks = self.vector(|r| {
            let id = BlockId(r.u32()?);
            let name = r.string()?;
            let instructions = r.vector(|r| {
                Ok(BytecodeInstruction {
                    destination: r.option(|r| Ok(ValueId(r.u32()?)))?,
                    ty: r.ty(0)?,
                    operation: r.operation()?,
                })
            })?;
            let terminator = r.terminator()?;
            Ok(BytecodeBlock {
                id,
                name,
                instructions,
                terminator,
            })
        })?;
        Ok(BytecodeFunction {
            name,
            parameters,
            return_type,
            blocks,
            entry,
        })
    }
    fn operation(&mut self) -> Result<BytecodeOp, BytecodeFormatError> {
        Ok(match self.u8()? {
            0 => BytecodeOp::LoadConstant(self.constant()?),
            1 => BytecodeOp::LoadName(self.string()?),
            2 => BytecodeOp::StoreName {
                name: self.string()?,
                value: ValueId(self.u32()?),
            },
            3 => BytecodeOp::Unary {
                op: self.unary()?,
                operand: ValueId(self.u32()?),
            },
            4 => BytecodeOp::Binary {
                op: self.binary()?,
                left: ValueId(self.u32()?),
                right: ValueId(self.u32()?),
            },
            5 => BytecodeOp::Call {
                callee: ValueId(self.u32()?),
                arguments: self.values()?,
            },
            6 => BytecodeOp::GetMember {
                object: ValueId(self.u32()?),
                name: self.string()?,
            },
            7 => BytecodeOp::GetIndex {
                object: ValueId(self.u32()?),
                index: ValueId(self.u32()?),
            },
            8 => BytecodeOp::BuildArray(self.values()?),
            9 => BytecodeOp::BuildTuple(self.values()?),
            10 => {
                let name = self.string()?;
                let fields = self.vector(|r| Ok((r.string()?, ValueId(r.u32()?))))?;
                BytecodeOp::BuildStruct { name, fields }
            }
            11 => BytecodeOp::Cast {
                value: ValueId(self.u32()?),
                target: self.ty(0)?,
            },
            12 => BytecodeOp::Propagate(ValueId(self.u32()?)),
            13 => BytecodeOp::Assign {
                name: self.string()?,
                op: self.assign()?,
                value: ValueId(self.u32()?),
            },
            _ => return Err(error("unknown bytecode instruction opcode")),
        })
    }
    fn terminator(&mut self) -> Result<BytecodeTerminator, BytecodeFormatError> {
        Ok(match self.u8()? {
            0 => BytecodeTerminator::Jump(BlockId(self.u32()?)),
            1 => BytecodeTerminator::JumpIf {
                condition: ValueId(self.u32()?),
                then_block: BlockId(self.u32()?),
                else_block: BlockId(self.u32()?),
            },
            2 => BytecodeTerminator::Return(self.option(|r| Ok(ValueId(r.u32()?)))?),
            3 => BytecodeTerminator::Throw(ValueId(self.u32()?)),
            4 => BytecodeTerminator::Trap,
            _ => return Err(error("unknown bytecode terminator opcode")),
        })
    }
}
