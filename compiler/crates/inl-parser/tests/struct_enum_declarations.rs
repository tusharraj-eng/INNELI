use inl_parser::{Declaration, ExpressionKind, Parser, TopLevelItem};

fn parse(source: &str) -> inl_parser::Program {
    let mut parser = Parser::new(source);
    parser
        .parse()
        .unwrap_or_else(|errors| panic!("parse failed: {errors:#?}"))
}

#[test]
fn parses_struct_with_multiple_fields() {
    let program = parse("struct Student { name: String, age: Int, }\n");
    let TopLevelItem::Declaration(Declaration::Struct(student)) = &program.items[0] else {
        panic!("expected struct")
    };
    assert_eq!(student.name, "Student");
    assert_eq!(student.fields.len(), 2);
}

#[test]
fn parses_struct_fields_on_separate_lines() {
    let program = parse("struct Point {\n x: Float64\n y: Float64\n}\n");
    let TopLevelItem::Declaration(Declaration::Struct(point)) = &program.items[0] else {
        panic!("expected struct")
    };
    assert_eq!(point.fields.len(), 2);
}

#[test]
fn parses_empty_struct() {
    let program = parse("struct Empty {}\n");
    let TopLevelItem::Declaration(Declaration::Struct(item)) = &program.items[0] else {
        panic!("expected struct")
    };
    assert!(item.fields.is_empty());
}

#[test]
fn rejects_duplicate_struct_fields() {
    let mut parser = Parser::new("struct Bad { value: Int, value: String }\n");
    assert!(parser.parse().is_err());
}

#[test]
fn parses_enum_variants() {
    let program = parse("enum Status { Active, Inactive, Pending }\n");
    let TopLevelItem::Declaration(Declaration::Enum(status)) = &program.items[0] else {
        panic!("expected enum")
    };
    assert_eq!(status.variants.len(), 3);
}

#[test]
fn parses_enum_associated_types() {
    let program = parse("enum Result { Success(Int), Failure(String) }\n");
    let TopLevelItem::Declaration(Declaration::Enum(result)) = &program.items[0] else {
        panic!("expected enum")
    };
    assert_eq!(result.variants[0].associated_types.len(), 1);
    assert_eq!(result.variants[1].associated_types.len(), 1);
}

#[test]
fn rejects_duplicate_enum_variants() {
    let mut parser = Parser::new("enum Bad { Ready, Ready }\n");
    assert!(parser.parse().is_err());
}

#[test]
fn parses_struct_initializer() {
    let program = parse("let point = Point { x: 10, y: 20 }\n");
    let TopLevelItem::Declaration(Declaration::Variable(variable)) = &program.items[0] else {
        panic!("expected variable")
    };
    assert!(matches!(
        variable.initializer.as_ref().unwrap().kind,
        ExpressionKind::StructInitializer { .. }
    ));
}
