use inl_lexer::Span;

use crate::{
    scope::{Scope, ScopeId},
    symbol::Symbol,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolTableError {
    DuplicateDeclaration { name: String, previous_span: Span },
    CannotExitGlobalScope,
}

#[derive(Debug, Clone)]
pub struct SymbolTable {
    scopes: Vec<Scope>,
    current_scope: ScopeId,
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}

impl SymbolTable {
    pub fn new() -> Self {
        let global = Scope::new(0, None, None);
        Self {
            scopes: vec![global],
            current_scope: 0,
        }
    }

    pub fn current_scope_id(&self) -> ScopeId {
        self.current_scope
    }

    pub fn current_scope(&self) -> &Scope {
        &self.scopes[self.current_scope]
    }

    pub fn scopes(&self) -> &[Scope] {
        &self.scopes
    }

    pub fn enter_scope(&mut self, span: Option<Span>) -> ScopeId {
        let id = self.scopes.len();
        self.scopes
            .push(Scope::new(id, Some(self.current_scope), span));
        self.current_scope = id;
        id
    }

    pub fn exit_scope(&mut self) -> Result<ScopeId, SymbolTableError> {
        let parent = self.scopes[self.current_scope]
            .parent
            .ok_or(SymbolTableError::CannotExitGlobalScope)?;
        let exited = self.current_scope;
        self.current_scope = parent;
        Ok(exited)
    }

    pub fn declare(&mut self, symbol: Symbol) -> Result<(), SymbolTableError> {
        let scope = &mut self.scopes[self.current_scope];

        if let Some(previous) = scope.symbols.get(&symbol.name) {
            return Err(SymbolTableError::DuplicateDeclaration {
                name: symbol.name.clone(),
                previous_span: previous.declaration_span,
            });
        }

        scope.symbols.insert(symbol.name.clone(), symbol);
        Ok(())
    }

    pub fn resolve(&self, name: &str) -> Option<&Symbol> {
        let mut scope_id = Some(self.current_scope);

        while let Some(id) = scope_id {
            let scope = &self.scopes[id];
            if let Some(symbol) = scope.get_local(name) {
                return Some(symbol);
            }
            scope_id = scope.parent;
        }

        None
    }

    pub fn resolve_in_current_scope(&self, name: &str) -> Option<&Symbol> {
        self.current_scope().get_local(name)
    }

    pub fn global_scope(&self) -> &Scope {
        &self.scopes[0]
    }
}
