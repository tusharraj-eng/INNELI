use inl_lexer::Span;
use inl_parser::{Mutability, TypeExpression};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SymbolKind {
    Variable,
    Constant,
    Function,
    Parameter,
    Struct,
    Enum,
    Class,
    Interface,
    Property,
    Method,
    LoopVariable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub declaration_span: Span,
    pub declared_type: Option<TypeExpression>,
    pub mutability: Option<Mutability>,
}

impl Symbol {
    pub fn new(
        name: impl Into<String>,
        kind: SymbolKind,
        declaration_span: Span,
        declared_type: Option<TypeExpression>,
        mutability: Option<Mutability>,
    ) -> Self {
        Self {
            name: name.into(),
            kind,
            declaration_span,
            declared_type,
            mutability,
        }
    }
}
