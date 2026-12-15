use inl_lexer::Span;

use crate::types::TypeExpression;

#[derive(Debug, Clone, PartialEq)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Integer(String),
    Float(String),
    String(String),
    Character(String),
    Boolean(bool),
    Null,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOperator {
    Positive,
    Negative,
    Not,
    BitwiseNot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperator {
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
pub enum AssignmentOperator {
    Assign,
    AddAssign,
    SubtractAssign,
    MultiplyAssign,
    DivideAssign,
    RemainderAssign,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExpressionKind {
    Literal(Literal),

    Identifier(String),

    Unary {
        operator: UnaryOperator,
        operand: Box<Expression>,
    },

    Binary {
        left: Box<Expression>,
        operator: BinaryOperator,
        right: Box<Expression>,
    },

    Assignment {
        target: Box<Expression>,
        operator: AssignmentOperator,
        value: Box<Expression>,
    },

    // Function calls: calculate(10, 20)
    Call {
        callee: Box<Expression>,
        arguments: Vec<Expression>,
    },

    // Member access: student.name
    MemberAccess {
        object: Box<Expression>,
        member: String,
    },

    // Array indexing: numbers[0]
    Index {
        object: Box<Expression>,
        index: Box<Expression>,
    },

    // Array literals: [10, 20, 30]
    Array(Vec<Expression>),

    // Tuple expressions: (10, "INNELI")
    Tuple(Vec<Expression>),

    Propagation(Box<Expression>),

    StructInitializer {
        name: String,
        fields: Vec<(String, Expression)>,
    },

    TypeCast {
        expression: Box<Expression>,
        target_type: TypeExpression,
    },
}
