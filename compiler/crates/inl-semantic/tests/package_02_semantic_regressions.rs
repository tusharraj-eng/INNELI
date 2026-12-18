use inl_parser::Parser;
use inl_semantic::SemanticAnalyzer;

fn analyze(source: &str) -> inl_semantic::SemanticResult {
    let mut parser = Parser::new(source);
    let program = parser.parse().expect("test source should parse");
    SemanticAnalyzer::analyze_program(&program)
}

#[test]
fn type_checker_is_part_of_the_semantic_analyzer_pipeline() {
    let result =
        analyze("func add(a: Int, b: Int) -> Int { return a + b }\nlet answer: String = add(1, 2)");

    assert!(
        result.diagnostics.iter().any(|d| d.code == "INL-E2000"),
        "expected variable initializer type mismatch, got: {:#?}",
        result.diagnostics
    );
}

#[test]
fn reports_function_argument_type_mismatch() {
    let result = analyze(
        "func greet(name: String) { return }\nlet output = greet(42)"
    );

    assert!(
        result.diagnostics.iter().any(|d| d.code == "INL-E2000"),
        "expected argument type mismatch, got: {:#?}",
        result.diagnostics
    );
}

#[test]
fn reports_function_argument_count_mismatch() {
    let result = analyze("func add(a: Int, b: Int) -> Int { return a + b }\nlet value = add(1)");

    assert!(
        result.diagnostics.iter().any(|d| d.code == "INL-E2005"),
        "expected argument count diagnostic, got: {:#?}",
        result.diagnostics
    );
}

#[test]
fn reports_missing_return_on_a_typed_function_path() {
    let result = analyze("func compute() -> Int { let value = 10 }");

    assert!(
        result.diagnostics.iter().any(|d| d.code == "INL-E2008"),
        "expected missing return diagnostic, got: {:#?}",
        result.diagnostics
    );
}
