use std::collections::HashMap;

use inl_lexer::Span;

use crate::symbol::Symbol;

pub type ScopeId = usize;

#[derive(Debug, Clone)]
pub struct Scope {
    pub id: ScopeId,
    pub parent: Option<ScopeId>,
    pub symbols: HashMap<String, Symbol>,
    pub span: Option<Span>,
}

impl Scope {
    pub fn new(id: ScopeId, parent: Option<ScopeId>, span: Option<Span>) -> Self {
        Self {
            id,
            parent,
            symbols: HashMap::new(),
            span,
        }
    }

    pub fn get_local(&self, name: &str) -> Option<&Symbol> {
        self.symbols.get(name)
    }
}
