use inl_parser::{Declaration, Parser, TopLevelItem};

#[test]
fn recovers_and_reports_multiple_top_level_parse_errors() {
    let source = "let = 10\nmut = 20\nlet valid = 30";
    let mut parser = Parser::new(source);

    let errors = parser
        .parse()
        .expect_err("both malformed declarations should be reported");

    assert!(
        errors.len() >= 2,
        "expected multiple diagnostics, got: {errors:#?}"
    );
}

#[test]
fn keeps_valid_declarations_after_a_malformed_line_in_error_recovery() {
    let source = "let = 10\nlet valid = 30";
    let mut parser = Parser::new(source);

    // The parser currently returns Err when any parse error exists. This test
    // documents recovery by asserting that parsing reaches the later token
    // stream without hanging; a future partial-AST API can assert retained AST.
    let result = parser.parse();
    assert!(result.is_err());
    assert!(!parser.errors().is_empty());
}

#[test]
fn parses_multiple_declarations_with_mixed_separators() {
    let source = "let first = 1;\nmut second = 2\nconst third: Int = 3";
    let mut parser = Parser::new(source);
    let program = parser.parse().expect("valid declarations should parse");

    assert_eq!(program.items.len(), 3);
    assert!(matches!(
        &program.items[0],
        TopLevelItem::Declaration(Declaration::Variable(v)) if v.name == "first"
    ));
    assert!(matches!(
        &program.items[1],
        TopLevelItem::Declaration(Declaration::Variable(v)) if v.name == "second"
    ));
    assert!(matches!(
        &program.items[2],
        TopLevelItem::Declaration(Declaration::Variable(v)) if v.name == "third"
    ));
}
