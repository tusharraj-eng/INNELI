use inl_parser::Parser;
use inl_semantic::SemanticAnalyzer;

fn analyze(source: &str) -> inl_semantic::SemanticResult {
    let mut parser = Parser::new(source);
    let program = parser.parse().expect("test source should parse");
    SemanticAnalyzer::analyze_program(&program)
}

#[test]
fn reports_undefined_identifier() {
    let result = analyze("let value = missing_name");
    assert!(result.diagnostics.iter().any(|d| d.code == "INL-E1002"));
}

#[test]
fn resolves_function_parameters_inside_body() {
    let result = analyze("func add(value: Int) { return value }");
    assert!(!result.diagnostics.iter().any(|d| d.code == "INL-E1002"));
}

#[test]
fn supports_forward_function_references() {
    let result = analyze("func first() { second() }\nfunc second() { return }");
    assert!(!result.diagnostics.iter().any(|d| d.code == "INL-E1002"));
}

#[test]
fn detects_duplicate_parameters() {
    let result = analyze("func invalid(value: Int, value: Int) { return value }");
    assert!(result.diagnostics.iter().any(|d| d.code == "INL-E1001"));
}

#[test]
fn resolves_local_variables_in_nested_blocks() {
    let result = analyze("func run() { let value = 10; { let copy = value; copy } }");
    assert!(!result.diagnostics.iter().any(|d| d.code == "INL-E1002"));
}
