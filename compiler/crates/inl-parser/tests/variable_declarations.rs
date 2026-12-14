use inl_parser::{
    Declaration, ExpressionKind, Literal, Mutability, Parser, TopLevelItem, TypeKind,
};

#[test]
fn test_immutable_variable() {
    let source = r#"let name = "INNELI""#;

    let mut parser = Parser::new(source);
    let program = parser.parse().unwrap();

    assert_eq!(program.items.len(), 1);

    let TopLevelItem::Declaration(Declaration::Variable(variable)) = &program.items[0] else {
        panic!("Expected variable declaration");
    };

    assert_eq!(variable.name, "name");
    assert_eq!(variable.mutability, Mutability::Immutable);

    assert!(matches!(
        variable.initializer.as_ref().unwrap().kind,
        ExpressionKind::Literal(Literal::String(_))
    ));
}

#[test]
fn test_mutable_variable() {
    let source = "mut score = 95";

    let mut parser = Parser::new(source);
    let program = parser.parse().unwrap();

    let TopLevelItem::Declaration(Declaration::Variable(variable)) = &program.items[0] else {
        panic!("Expected variable declaration");
    };

    assert_eq!(variable.name, "score");
    assert_eq!(variable.mutability, Mutability::Mutable);
}

#[test]
fn test_constant_with_type_annotation() {
    let source = "const PI: Float64 = 3.14159";

    let mut parser = Parser::new(source);
    let program = parser.parse().unwrap();

    let TopLevelItem::Declaration(Declaration::Variable(variable)) = &program.items[0] else {
        panic!("Expected variable declaration");
    };

    assert_eq!(variable.name, "PI");
    assert_eq!(variable.mutability, Mutability::Constant);

    assert!(matches!(
        variable.type_annotation.as_ref().unwrap().kind,
        TypeKind::Named(ref name) if name == "Float64"
    ));

    assert!(matches!(
        variable.initializer.as_ref().unwrap().kind,
        ExpressionKind::Literal(Literal::Float(_))
    ));
}

#[test]
fn test_multiple_variable_declarations() {
    let source = r#"
let name = "INNELI"
let age = 21
mut score = 95
const PI: Float64 = 3.14159
"#;

    let mut parser = Parser::new(source);
    let program = parser.parse().unwrap();

    assert_eq!(program.items.len(), 4);
}

#[test]
fn test_constant_requires_initializer() {
    let source = "const PI: Float64";

    let mut parser = Parser::new(source);

    assert!(parser.parse().is_err());
}

#[test]
fn test_variable_requires_type_or_initializer() {
    let source = "let age";

    let mut parser = Parser::new(source);

    assert!(parser.parse().is_err());
}
