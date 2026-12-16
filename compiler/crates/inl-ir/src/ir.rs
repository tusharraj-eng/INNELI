use inl_lexer::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockId(pub u32);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IrType {
    Unknown,
    Void,
    Bool,
    I64,
    F64,
    String,
    Char,
    Named(String),
    Array(Box<IrType>),
    Tuple(Vec<IrType>),
    Function {
        parameters: Vec<IrType>,
        return_type: Box<IrType>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Integer(String),
    Float(String),
    String(String),
    Character(String),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Positive,
    Negative,
    Not,
    BitwiseNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Equal,
    NotEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,
    And,
    Or,
    BitwiseAnd,
    BitwiseOr,
    BitwiseXor,
    ShiftLeft,
    ShiftRight,
    Range,
    RangeInclusive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

#[derive(Debug, Clone, PartialEq)]
pub enum InstructionKind {
    Constant(Constant),
    Load {
        name: String,
    },
    Store {
        name: String,
        value: ValueId,
    },
    Unary {
        op: UnaryOp,
        operand: ValueId,
    },
    Binary {
        op: BinaryOp,
        left: ValueId,
        right: ValueId,
    },
    Call {
        callee: ValueId,
        arguments: Vec<ValueId>,
    },
    Member {
        object: ValueId,
        name: String,
    },
    Index {
        object: ValueId,
        index: ValueId,
    },
    MakeArray(Vec<ValueId>),
    MakeTuple(Vec<ValueId>),
    MakeStruct {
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
        op: AssignOp,
        value: ValueId,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Instruction {
    pub result: Option<ValueId>,
    pub ty: IrType,
    pub kind: InstructionKind,
    pub span: Option<Span>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Terminator {
    Branch(BlockId),
    ConditionalBranch {
        condition: ValueId,
        then_block: BlockId,
        else_block: BlockId,
    },
    Return(Option<ValueId>),
    Throw(ValueId),
    Unreachable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BasicBlock {
    pub id: BlockId,
    pub name: String,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Terminator>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrParameter {
    pub name: String,
    pub ty: IrType,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrFunction {
    pub name: String,
    pub parameters: Vec<IrParameter>,
    pub return_type: IrType,
    pub blocks: Vec<BasicBlock>,
    pub entry: BlockId,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrGlobal {
    pub name: String,
    pub ty: IrType,
    pub mutable: bool,
    pub initializer: Option<Constant>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IrTypeDeclaration {
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct IrModule {
    pub name: String,
    pub globals: Vec<IrGlobal>,
    pub type_declarations: Vec<IrTypeDeclaration>,
    pub functions: Vec<IrFunction>,
}
