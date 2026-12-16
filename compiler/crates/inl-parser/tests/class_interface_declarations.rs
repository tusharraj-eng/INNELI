use inl_parser::Parser;

fn parse_source(source: &str) -> Result<inl_parser::Program, Vec<inl_parser::ParseError>> {
    let mut parser = Parser::new(source);
    parser.parse()
}

#[test]
fn parses_class_with_typed_properties() {
    assert!(parse_source("class Student { name: String\n age: Int\n }").is_ok());
}

#[test]
fn parses_class_with_method() {
    assert!(parse_source("class Student { func greet() { return } }").is_ok());
}

#[test]
fn parses_class_with_public_private_and_static_members() {
    assert!(parse_source("class Counter { pub value: Int\n private static count: Int\n pub static func create() { return } }").is_ok());
}

#[test]
fn parses_class_inheritance() {
    assert!(parse_source("class Dog extends Animal { func bark() { return } }").is_ok());
}

#[test]
fn parses_class_implementing_multiple_interfaces() {
    assert!(
        parse_source(
            "class Document implements Printable, Serializable { func print() { return } }"
        )
        .is_ok()
    );
}

#[test]
fn parses_abstract_and_final_class_modifiers() {
    assert!(parse_source("abstract class Shape { abstract func area() -> Float64\n }").is_ok());
    assert!(parse_source("final class Token { value: Int }").is_ok());
}

#[test]
fn parses_interface_method_signatures() {
    assert!(parse_source("interface Printable { func print()\n func name() -> String\n }").is_ok());
}

#[test]
fn parses_interface_inheritance() {
    assert!(parse_source("interface Advanced extends Basic, Serializable { func run() }").is_ok());
}

#[test]
fn rejects_duplicate_class_member_names() {
    assert!(parse_source("class Broken { value: Int\n value: String\n }").is_err());
}

#[test]
fn rejects_duplicate_interface_method_names() {
    assert!(parse_source("interface Broken { func run()\n func run()\n }").is_err());
}
