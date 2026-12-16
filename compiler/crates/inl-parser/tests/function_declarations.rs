use inl_parser::{Declaration, Parser, StatementKind, TopLevelItem};

fn parse_source(source: &str) -> Result<inl_parser::Program, Vec<inl_parser::ParseError>> {
    let mut parser = Parser::new(source);
    parser.parse()
}

fn first_function(source: &str) -> inl_parser::declaration::FunctionDeclaration {
    let program = parse_source(source).expect("source should parse successfully");
    match &program.items[0] {
        TopLevelItem::Declaration(Declaration::Function(function)) => function.as_ref().clone(),
        other => panic!("expected function declaration, got {other:?}"),
    }
}

#[test]
fn parses_function_without_parameters_or_return_type() {
    let function = first_function("func start() {\n    return\n}");
    assert_eq!(function.name, "start");
    assert!(function.parameters.is_empty());
    assert!(function.return_type.is_none());
}

#[test]
fn parses_typed_function_parameters_and_return_type() {
    let function = first_function("func add(a: Int, b: Int) -> Int {\n    return a + b\n}");
    assert_eq!(function.name, "add");
    assert_eq!(function.parameters.len(), 2);
    assert!(function.return_type.is_some());
    assert!(matches!(function.body.kind, StatementKind::Block { .. }));
}

#[test]
fn parses_public_function_syntax() {
    let function = first_function("pub func greet(name: String) {\n    return\n}");
    assert_eq!(function.name, "greet");
}

#[test]
fn parses_local_variable_and_return_statements() {
    let function =
        first_function("func calculate() -> Int {\n    let value: Int = 42\n    return value\n}");
    let StatementKind::Block { statements } = function.body.kind else {
        panic!("expected function body block");
    };
    assert_eq!(statements.len(), 2);
    assert!(matches!(statements[0].kind, StatementKind::Variable(_)));
    assert!(matches!(statements[1].kind, StatementKind::Return(Some(_))));
}

#[test]
fn parses_if_else_inside_function() {
    let function = first_function(
        "func classify(value: Int) -> Int {\n        if value > 0 {\n            return 1\n        } else {\n            return 0\n        }\n    }",
    );
    let StatementKind::Block { statements } = function.body.kind else {
        panic!("expected function body block");
    };
    assert!(matches!(statements[0].kind, StatementKind::If { .. }));
}

#[test]
fn parses_while_loop_inside_function() {
    let function = first_function("func repeat() {\n    while true {\n        break\n    }\n}");
    let StatementKind::Block { statements } = function.body.kind else {
        panic!("expected function body block");
    };
    assert!(matches!(statements[0].kind, StatementKind::While { .. }));
}

#[test]
fn parses_for_loop_inside_function() {
    let function =
        first_function("func iterate() {\n    for item in 1..10 {\n        continue\n    }\n}");
    let StatementKind::Block { statements } = function.body.kind else {
        panic!("expected function body block");
    };
    assert!(matches!(statements[0].kind, StatementKind::For { .. }));
}

#[test]
fn rejects_function_parameter_without_type() {
    assert!(parse_source("func broken(value) {\n    return\n}").is_err());
}

#[test]
fn rejects_function_without_body() {
    assert!(parse_source("func broken() -> Int").is_err());
}
