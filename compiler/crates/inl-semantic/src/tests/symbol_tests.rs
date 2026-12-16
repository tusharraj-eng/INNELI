use inl_lexer::Span;
use inl_semantic::{Symbol, SymbolKind, SymbolTable};

fn span(start: usize) -> Span {
    Span {
        start,
        end: start + 1,
        line: 1,
        column: start + 1,
        end_line: 1,
        end_column: start + 2,
    }
}

#[test]
fn declares_and_resolves_symbol_in_global_scope() {
    let mut table = SymbolTable::new();
    table
        .declare(Symbol::new("count", SymbolKind::Variable, span(0), None, None))
        .expect("first declaration should succeed");

    assert_eq!(table.resolve("count").map(|symbol| symbol.kind), Some(SymbolKind::Variable));
}

#[test]
fn resolves_symbols_from_parent_scope() {
    let mut table = SymbolTable::new();
    table
        .declare(Symbol::new("value", SymbolKind::Variable, span(0), None, None))
        .unwrap();

    table.enter_scope(None);
    assert!(table.resolve("value").is_some());
}

#[test]
fn inner_scope_can_shadow_parent_symbol() {
    let mut table = SymbolTable::new();
    table
        .declare(Symbol::new("value", SymbolKind::Variable, span(0), None, None))
        .unwrap();

    table.enter_scope(None);
    table
        .declare(Symbol::new("value", SymbolKind::Variable, span(2), None, None))
        .unwrap();

    assert_eq!(table.resolve("value").unwrap().declaration_span.start, 2);
}

#[test]
fn duplicate_declaration_in_same_scope_is_rejected() {
    let mut table = SymbolTable::new();
    table
        .declare(Symbol::new("value", SymbolKind::Variable, span(0), None, None))
        .unwrap();

    assert!(table
        .declare(Symbol::new("value", SymbolKind::Variable, span(2), None, None))
        .is_err());
}

#[test]
fn cannot_exit_global_scope() {
    let mut table = SymbolTable::new();
    assert!(table.exit_scope().is_err());
}
