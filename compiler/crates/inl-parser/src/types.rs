use inl_lexer::Span;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeExpression {
    pub kind: TypeKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeKind {
    Named(String),

    Generic {
        name: String,
        arguments: Vec<TypeExpression>,
    },

    Array(Box<TypeExpression>),

    Tuple(Vec<TypeExpression>),

    Function {
        parameters: Vec<TypeExpression>,
        return_type: Box<TypeExpression>,
    },
}
