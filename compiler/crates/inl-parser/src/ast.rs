use inl_lexer::Span;

use crate::declaration::Declaration;
use crate::statement::Statement;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub items: Vec<TopLevelItem>,
    pub span: Option<Span>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TopLevelItem {
    Declaration(Declaration),
    Statement(Box<Statement>),
}

impl Program {
    pub fn new(items: Vec<TopLevelItem>, span: Option<Span>) -> Self {
        Self { items, span }
    }
}
