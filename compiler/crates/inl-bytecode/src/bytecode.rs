use inl_ir::{BlockId, Constant, IrGlobal, IrParameter, IrType, IrTypeDeclaration, ValueId};

#[derive(Debug, Clone, PartialEq)]
pub struct BytecodeModule {
    pub name: String,
    pub version: u16,
    pub globals: Vec<IrGlobal>,
    pub type_declarations: Vec<IrTypeDeclaration>,
    pub functions: Vec<BytecodeFunction>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BytecodeFunction {
    pub name: String,
    pub parameters: Vec<IrParameter>,
    pub return_type: IrType,
    pub blocks: Vec<BytecodeBlock>,
    pub entry: BlockId,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BytecodeBlock {
    pub id: BlockId,
    pub name: String,
    pub instructions: Vec<BytecodeInstruction>,
    pub terminator: BytecodeTerminator,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BytecodeInstruction {
    pub destination: Option<ValueId>,
    pub ty: IrType,
    pub operation: BytecodeOp,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BytecodeOp {
    LoadConstant(Constant),
    LoadName(String),
    StoreName {
        name: String,
        value: ValueId,
    },
    Unary {
        op: inl_ir::UnaryOp,
        operand: ValueId,
    },
    Binary {
        op: inl_ir::BinaryOp,
        left: ValueId,
        right: ValueId,
    },
    Call {
        callee: ValueId,
        arguments: Vec<ValueId>,
    },
    GetMember {
        object: ValueId,
        name: String,
    },
    GetIndex {
        object: ValueId,
        index: ValueId,
    },
    BuildArray(Vec<ValueId>),
    BuildTuple(Vec<ValueId>),
    BuildStruct {
        name: String,
        fields: Vec<(String, ValueId)>,
    },
    Cast {
        value: ValueId,
        target: IrType,
    },
    Propagate(ValueId),
    Assign {
        name: String,
        op: inl_ir::AssignOp,
        value: ValueId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BytecodeTerminator {
    Jump(BlockId),
    JumpIf {
        condition: ValueId,
        then_block: BlockId,
        else_block: BlockId,
    },
    Return(Option<ValueId>),
    Throw(ValueId),
    Trap,
}
