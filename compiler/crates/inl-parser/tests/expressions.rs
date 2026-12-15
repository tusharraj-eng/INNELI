use inl_parser::{
    BinaryOperator, Declaration, ExpressionKind, Literal, Parser, TopLevelItem, UnaryOperator,
};

fn parse_initializer(source: &str) -> ExpressionKind {
    let mut parser = Parser::new(source);

    let program = parser.parse().expect("Source should parse successfully");

    let TopLevelItem::Declaration(Declaration::Variable(variable)) = &program.items[0] else {
        panic!("Expected variable declaration");
    };

    variable
        .initializer
        .as_ref()
        .expect("Expected initializer")
        .kind
        .clone()
}

#[test]
fn test_addition_expression() {
    let expression = parse_initializer("let result = 10 + 20");

    assert!(matches!(
        expression,
        ExpressionKind::Binary {
            operator: BinaryOperator::Add,
            ..
        }
    ));
}

#[test]
fn test_multiplication_expression() {
    let expression = parse_initializer("let result = 10 * 20");

    assert!(matches!(
        expression,
        ExpressionKind::Binary {
            operator: BinaryOperator::Multiply,
            ..
        }
    ));
}

#[test]
fn test_operator_precedence() {
    let expression = parse_initializer("let result = 10 + 20 * 5");

    let ExpressionKind::Binary {
        operator, right, ..
    } = expression
    else {
        panic!("Expected binary expression");
    };

    assert_eq!(operator, BinaryOperator::Add);

    assert!(matches!(
        right.kind,
        ExpressionKind::Binary {
            operator: BinaryOperator::Multiply,
            ..
        }
    ));
}

#[test]
fn test_parenthesized_expression() {
    let expression = parse_initializer("let result = (10 + 20) * 5");

    let ExpressionKind::Binary { operator, left, .. } = expression else {
        panic!("Expected binary expression");
    };

    assert_eq!(operator, BinaryOperator::Multiply);

    assert!(matches!(
        left.kind,
        ExpressionKind::Binary {
            operator: BinaryOperator::Add,
            ..
        }
    ));
}

#[test]
fn test_unary_negative() {
    let expression = parse_initializer("let result = -25");

    assert!(matches!(
        expression,
        ExpressionKind::Unary {
            operator: UnaryOperator::Negative,
            ..
        }
    ));
}

#[test]
fn test_comparison_expression() {
    let expression = parse_initializer("let valid = 10 >= 5");

    assert!(matches!(
        expression,
        ExpressionKind::Binary {
            operator: BinaryOperator::GreaterEqual,
            ..
        }
    ));
}

#[test]
fn test_logical_expression() {
    let expression = parse_initializer("let valid = true and false");

    assert!(matches!(
        expression,
        ExpressionKind::Binary {
            operator: BinaryOperator::And,
            ..
        }
    ));
}

#[test]
fn test_literal_expression() {
    let expression = parse_initializer("let age = 21");

    assert!(matches!(
        expression,
        ExpressionKind::Literal(Literal::Integer(value))
        if value == "21"
    ));
}

#[test]
fn test_nested_parenthesized_expression() {
    let expression = parse_initializer("let result = ((10 + 20) * 5)");

    let ExpressionKind::Binary { operator, .. } = expression else {
        panic!("Expected binary expression");
    };

    assert_eq!(operator, BinaryOperator::Multiply);
}
