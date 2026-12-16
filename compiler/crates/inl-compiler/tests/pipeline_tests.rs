use inl_compiler::{compile_source, run_source};

#[test]
fn compiles_and_runs_hello_world() {
    let source = r#"
func main() {
    println("Hello, World!");
}
"#;
    let result = run_source(source, "hello").expect("program should compile and run");
    assert_eq!(result.output, vec!["Hello, World!"]);
}

#[test]
fn compiles_arithmetic_program() {
    let source = r#"
func main() {
    let answer = 20 + 22;
    println(answer);
}
"#;
    let result = run_source(source, "arithmetic").expect("program should compile and run");
    assert_eq!(result.output, vec!["42"]);
}

#[test]
fn rejects_undefined_identifiers() {
    let source = "func main() { println(missing_name); }";
    let error = compile_source(source, "invalid").expect_err("undefined name must be rejected");
    assert!(error.to_string().contains("Undefined identifier"));
}
