use inl_parser::{
    AssignmentOperator, BinaryOperator, ClassMember, Declaration, Expression, ExpressionKind,
    FunctionDeclaration, Literal, Mutability, Program, Statement, StatementKind, TopLevelItem,
    TypeExpression, TypeKind, UnaryOperator,
};

use crate::ir::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowerError {
    pub message: String,
}

impl std::fmt::Display for LowerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for LowerError {}

pub fn lower_program(
    program: &Program,
    module_name: impl Into<String>,
) -> Result<IrModule, LowerError> {
    Lowerer::new(module_name).lower(program)
}

pub struct Lowerer {
    module: IrModule,
}

impl Lowerer {
    pub fn new(module_name: impl Into<String>) -> Self {
        Self {
            module: IrModule {
                name: module_name.into(),
                ..IrModule::default()
            },
        }
    }

    pub fn lower(mut self, program: &Program) -> Result<IrModule, LowerError> {
        let mut top_level = Vec::new();
        for item in &program.items {
            match item {
                TopLevelItem::Declaration(Declaration::Function(function)) => {
                    let lowered = self.lower_function(function)?;
                    self.module.functions.push(lowered);
                }
                TopLevelItem::Declaration(Declaration::Variable(variable)) => {
                    let initializer = variable
                        .initializer
                        .as_ref()
                        .and_then(constant_from_expression);
                    self.module.globals.push(IrGlobal {
                        name: variable.name.clone(),
                        ty: variable
                            .type_annotation
                            .as_ref()
                            .map(lower_type)
                            .unwrap_or(IrType::Unknown),
                        mutable: variable.mutability == Mutability::Mutable,
                        initializer,
                    });
                }
                TopLevelItem::Declaration(Declaration::Struct(value)) => {
                    self.module.type_declarations.push(IrTypeDeclaration {
                        name: value.name.clone(),
                        kind: "struct".into(),
                    })
                }
                TopLevelItem::Declaration(Declaration::Enum(value)) => {
                    self.module.type_declarations.push(IrTypeDeclaration {
                        name: value.name.clone(),
                        kind: "enum".into(),
                    })
                }
                TopLevelItem::Declaration(Declaration::Class(value)) => {
                    self.module.type_declarations.push(IrTypeDeclaration {
                        name: value.name.clone(),
                        kind: "class".into(),
                    });
                    for member in &value.members {
                        if let ClassMember::Method(method) = member {
                            let lowered = self.lower_function(&method.function)?;
                            self.module.functions.push(lowered);
                        }
                    }
                }
                TopLevelItem::Declaration(Declaration::Interface(value)) => {
                    self.module.type_declarations.push(IrTypeDeclaration {
                        name: value.name.clone(),
                        kind: "interface".into(),
                    })
                }
                TopLevelItem::Statement(statement) => top_level.push((**statement).clone()),
            }
        }
        if !top_level.is_empty() {
            let synthetic = FunctionDeclaration {
                name: "__module_init".into(),
                parameters: Vec::new(),
                return_type: None,
                body: Statement {
                    kind: StatementKind::Block {
                        statements: top_level,
                    },
                    span: program.span.unwrap_or_else(default_span),
                },
                span: program.span.unwrap_or_else(default_span),
            };
            self.module.functions.push(self.lower_function(&synthetic)?);
        }
        Ok(self.module)
    }

    fn lower_function(&self, function: &FunctionDeclaration) -> Result<IrFunction, LowerError> {
        let params = function
            .parameters
            .iter()
            .map(|p| IrParameter {
                name: p.name.clone(),
                ty: lower_type(&p.parameter_type),
            })
            .collect();
        let return_type = function
            .return_type
            .as_ref()
            .map(lower_type)
            .unwrap_or(IrType::Void);
        let mut builder = FunctionBuilder::new(function.name.clone(), params, return_type);
        builder.lower_statement(&function.body)?;
        builder.finish();
        Ok(builder.function)
    }
}

fn default_span() -> inl_lexer::Span {
    inl_lexer::Span {
        start: 0,
        end: 0,
        line: 1,
        column: 1,
        end_line: 1,
        end_column: 1,
    }
}

pub fn lower_type(ty: &TypeExpression) -> IrType {
    match &ty.kind {
        TypeKind::Named(name) => match name.as_str() {
            "Void" => IrType::Void,
            "Bool" => IrType::Bool,
            "Int" | "Int8" | "Int16" | "Int32" | "Int64" | "UInt" | "UInt8" | "UInt16"
            | "UInt32" | "UInt64" => IrType::I64,
            "Float" | "Float32" | "Float64" => IrType::F64,
            "String" => IrType::String,
            "Char" => IrType::Char,
            _ => IrType::Named(name.clone()),
        },
        TypeKind::Generic { name, .. } => IrType::Named(name.clone()),
        TypeKind::Array(element) => IrType::Array(Box::new(lower_type(element))),
        TypeKind::Tuple(items) => IrType::Tuple(items.iter().map(lower_type).collect()),
        TypeKind::Function {
            parameters,
            return_type,
        } => IrType::Function {
            parameters: parameters.iter().map(lower_type).collect(),
            return_type: Box::new(lower_type(return_type)),
        },
    }
}

fn constant_from_expression(expression: &Expression) -> Option<Constant> {
    match &expression.kind {
        ExpressionKind::Literal(Literal::Integer(v)) => Some(Constant::Integer(v.clone())),
        ExpressionKind::Literal(Literal::Float(v)) => Some(Constant::Float(v.clone())),
        ExpressionKind::Literal(Literal::String(v)) => Some(Constant::String(v.clone())),
        ExpressionKind::Literal(Literal::Character(v)) => Some(Constant::Character(v.clone())),
        ExpressionKind::Literal(Literal::Boolean(v)) => Some(Constant::Boolean(*v)),
        ExpressionKind::Literal(Literal::Null) => Some(Constant::Null),
        _ => None,
    }
}

struct FunctionBuilder {
    function: IrFunction,
    next_value: u32,
    next_block: u32,
    current: usize,
}
impl FunctionBuilder {
    fn new(name: String, parameters: Vec<IrParameter>, return_type: IrType) -> Self {
        let entry = BasicBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: Vec::new(),
            terminator: None,
        };
        Self {
            function: IrFunction {
                name,
                parameters,
                return_type,
                blocks: vec![entry],
                entry: BlockId(0),
            },
            next_value: 0,
            next_block: 1,
            current: 0,
        }
    }
    fn block(&mut self, name: &str) -> BlockId {
        let id = BlockId(self.next_block);
        self.next_block += 1;
        self.function.blocks.push(BasicBlock {
            id,
            name: name.into(),
            instructions: Vec::new(),
            terminator: None,
        });
        id
    }
    fn switch(&mut self, id: BlockId) {
        if let Some(index) = self.function.blocks.iter().position(|b| b.id == id) {
            self.current = index;
        }
    }
    fn terminated(&self) -> bool {
        self.function.blocks[self.current].terminator.is_some()
    }
    fn terminate(&mut self, term: Terminator) {
        if !self.terminated() {
            self.function.blocks[self.current].terminator = Some(term);
        }
    }
    fn emit(
        &mut self,
        kind: InstructionKind,
        ty: IrType,
        span: Option<inl_lexer::Span>,
    ) -> ValueId {
        let id = ValueId(self.next_value);
        self.next_value += 1;
        self.function.blocks[self.current]
            .instructions
            .push(Instruction {
                result: Some(id),
                ty,
                kind,
                span,
            });
        id
    }
    fn emit_void(&mut self, kind: InstructionKind, span: Option<inl_lexer::Span>) {
        self.function.blocks[self.current]
            .instructions
            .push(Instruction {
                result: None,
                ty: IrType::Void,
                kind,
                span,
            });
    }
    fn lower_statement(&mut self, statement: &Statement) -> Result<(), LowerError> {
        if self.terminated() {
            return Ok(());
        }
        match &statement.kind {
            StatementKind::Variable(v) => { if let Some(init) = &v.initializer { let value = self.lower_expression(init)?; self.emit_void(InstructionKind::Store { name: v.name.clone(), value }, Some(v.span)); } }
            StatementKind::Expression(e) => { self.lower_expression(e)?; }
            StatementKind::Block { statements } => for s in statements { self.lower_statement(s)?; },
            StatementKind::Return(value) => { let value = value.as_ref().map(|e| self.lower_expression(e)).transpose()?; self.terminate(Terminator::Return(value)); }
            StatementKind::Throw(e) => { let value = self.lower_expression(e)?; self.terminate(Terminator::Throw(value)); }
            StatementKind::Break | StatementKind::Continue => return Err(LowerError { message: "break/continue lowering requires loop-target stack; this construct is not yet supported by IR lowering".into() }),
            StatementKind::If { condition, then_branch, else_branch } => {
                let cond = self.lower_expression(condition)?;
                let then_id = self.block("if.then"); let else_id = self.block("if.else"); let merge_id = self.block("if.merge");
                self.terminate(Terminator::ConditionalBranch { condition: cond, then_block: then_id, else_block: else_id });
                self.switch(then_id);
                self.lower_statement(then_branch)?;
                if !self.terminated() {
                    self.terminate(Terminator::Branch(merge_id));
                }

                self.switch(else_id);
                if let Some(other) = else_branch {
                    self.lower_statement(other)?;
                }
                if !self.terminated() {
                    self.terminate(Terminator::Branch(merge_id));
                }
                self.switch(merge_id);
            }
            StatementKind::While { condition, body } => {
                let cond_id = self.block("while.cond"); let body_id = self.block("while.body"); let exit_id = self.block("while.exit");
                self.terminate(Terminator::Branch(cond_id)); self.switch(cond_id); let cond = self.lower_expression(condition)?;
                self.terminate(Terminator::ConditionalBranch { condition: cond, then_block: body_id, else_block: exit_id });
                self.switch(body_id); self.lower_statement(body)?; if !self.terminated() { self.terminate(Terminator::Branch(cond_id)); } self.switch(exit_id);
            }
            StatementKind::For { variable, iterable, body: _ } => {
                let collection = self.lower_expression(iterable)?;
                self.emit_void(InstructionKind::Store { name: format!("{variable}.__iterable"), value: collection }, Some(statement.span));
                return Err(LowerError { message: "for-loop iteration protocol is not defined yet; parser AST has no iterator operation".into() });
            }
        }
        Ok(())
    }
    fn lower_expression(&mut self, expression: &Expression) -> Result<ValueId, LowerError> {
        let span = Some(expression.span);
        let value = match &expression.kind {
            ExpressionKind::Literal(literal) => self.emit(
                InstructionKind::Constant(match literal {
                    Literal::Integer(v) => Constant::Integer(v.clone()),
                    Literal::Float(v) => Constant::Float(v.clone()),
                    Literal::String(v) => Constant::String(v.clone()),
                    Literal::Character(v) => Constant::Character(v.clone()),
                    Literal::Boolean(v) => Constant::Boolean(*v),
                    Literal::Null => Constant::Null,
                }),
                literal_type(literal),
                span,
            ),
            ExpressionKind::Identifier(name) => self.emit(
                InstructionKind::Load { name: name.clone() },
                IrType::Unknown,
                span,
            ),
            ExpressionKind::Unary { operator, operand } => {
                let operand = self.lower_expression(operand)?;
                self.emit(
                    InstructionKind::Unary {
                        op: lower_unary(*operator),
                        operand,
                    },
                    IrType::Unknown,
                    span,
                )
            }
            ExpressionKind::Binary {
                left,
                operator,
                right,
            } => {
                let left = self.lower_expression(left)?;
                let right = self.lower_expression(right)?;
                self.emit(
                    InstructionKind::Binary {
                        op: lower_binary(*operator),
                        left,
                        right,
                    },
                    IrType::Unknown,
                    span,
                )
            }
            ExpressionKind::Assignment {
                target,
                operator,
                value,
            } => {
                let rhs = self.lower_expression(value)?;
                match &target.kind { ExpressionKind::Identifier(name) => self.emit(InstructionKind::Assign { name: name.clone(), op: lower_assign(*operator), value: rhs }, IrType::Unknown, span), _ => return Err(LowerError { message: "only identifier assignment targets are currently supported by IR lowering".into() }) }
            }
            ExpressionKind::Call { callee, arguments } => {
                let callee = self.lower_expression(callee)?;
                let args = arguments
                    .iter()
                    .map(|a| self.lower_expression(a))
                    .collect::<Result<Vec<_>, _>>()?;
                self.emit(
                    InstructionKind::Call {
                        callee,
                        arguments: args,
                    },
                    IrType::Unknown,
                    span,
                )
            }
            ExpressionKind::MemberAccess { object, member } => {
                let object = self.lower_expression(object)?;
                self.emit(
                    InstructionKind::Member {
                        object,
                        name: member.clone(),
                    },
                    IrType::Unknown,
                    span,
                )
            }
            ExpressionKind::Index { object, index } => {
                let object = self.lower_expression(object)?;
                let index = self.lower_expression(index)?;
                self.emit(
                    InstructionKind::Index { object, index },
                    IrType::Unknown,
                    span,
                )
            }
            ExpressionKind::Array(items) => {
                let values = items
                    .iter()
                    .map(|e| self.lower_expression(e))
                    .collect::<Result<Vec<_>, _>>()?;
                self.emit(InstructionKind::MakeArray(values), IrType::Unknown, span)
            }
            ExpressionKind::Tuple(items) => {
                let values = items
                    .iter()
                    .map(|e| self.lower_expression(e))
                    .collect::<Result<Vec<_>, _>>()?;
                self.emit(InstructionKind::MakeTuple(values), IrType::Unknown, span)
            }
            ExpressionKind::Propagation(inner) => {
                let value = self.lower_expression(inner)?;
                self.emit(InstructionKind::Propagate(value), IrType::Unknown, span)
            }
            ExpressionKind::StructInitializer { name, fields } => {
                let fields = fields
                    .iter()
                    .map(|(n, e)| Ok((n.clone(), self.lower_expression(e)?)))
                    .collect::<Result<Vec<_>, LowerError>>()?;
                self.emit(
                    InstructionKind::MakeStruct {
                        name: name.clone(),
                        fields,
                    },
                    IrType::Named(name.clone()),
                    span,
                )
            }
            ExpressionKind::TypeCast {
                expression,
                target_type,
            } => {
                let value = self.lower_expression(expression)?;
                self.emit(
                    InstructionKind::Cast {
                        value,
                        target: lower_type(target_type),
                    },
                    lower_type(target_type),
                    span,
                )
            }
        };
        Ok(value)
    }
    fn finish(&mut self) {
        for block in &mut self.function.blocks {
            if block.terminator.is_none() {
                block.terminator = Some(Terminator::Return(None));
            }
        }
    }
}

fn literal_type(value: &Literal) -> IrType {
    match value {
        Literal::Integer(_) => IrType::I64,
        Literal::Float(_) => IrType::F64,
        Literal::String(_) => IrType::String,
        Literal::Character(_) => IrType::Char,
        Literal::Boolean(_) => IrType::Bool,
        Literal::Null => IrType::Unknown,
    }
}
fn lower_unary(v: UnaryOperator) -> UnaryOp {
    match v {
        UnaryOperator::Positive => UnaryOp::Positive,
        UnaryOperator::Negative => UnaryOp::Negative,
        UnaryOperator::Not => UnaryOp::Not,
        UnaryOperator::BitwiseNot => UnaryOp::BitwiseNot,
    }
}
fn lower_binary(v: BinaryOperator) -> BinaryOp {
    match v {
        BinaryOperator::Add => BinaryOp::Add,
        BinaryOperator::Subtract => BinaryOp::Subtract,
        BinaryOperator::Multiply => BinaryOp::Multiply,
        BinaryOperator::Divide => BinaryOp::Divide,
        BinaryOperator::Remainder => BinaryOp::Remainder,
        BinaryOperator::Equal => BinaryOp::Equal,
        BinaryOperator::NotEqual => BinaryOp::NotEqual,
        BinaryOperator::Less => BinaryOp::Less,
        BinaryOperator::Greater => BinaryOp::Greater,
        BinaryOperator::LessEqual => BinaryOp::LessEqual,
        BinaryOperator::GreaterEqual => BinaryOp::GreaterEqual,
        BinaryOperator::And => BinaryOp::And,
        BinaryOperator::Or => BinaryOp::Or,
        BinaryOperator::BitwiseAnd => BinaryOp::BitwiseAnd,
        BinaryOperator::BitwiseOr => BinaryOp::BitwiseOr,
        BinaryOperator::BitwiseXor => BinaryOp::BitwiseXor,
        BinaryOperator::ShiftLeft => BinaryOp::ShiftLeft,
        BinaryOperator::ShiftRight => BinaryOp::ShiftRight,
        BinaryOperator::Range => BinaryOp::Range,
        BinaryOperator::RangeInclusive => BinaryOp::RangeInclusive,
    }
}
fn lower_assign(v: AssignmentOperator) -> AssignOp {
    match v {
        AssignmentOperator::Assign => AssignOp::Assign,
        AssignmentOperator::AddAssign => AssignOp::Add,
        AssignmentOperator::SubtractAssign => AssignOp::Subtract,
        AssignmentOperator::MultiplyAssign => AssignOp::Multiply,
        AssignmentOperator::DivideAssign => AssignOp::Divide,
        AssignmentOperator::RemainderAssign => AssignOp::Remainder,
    }
}
