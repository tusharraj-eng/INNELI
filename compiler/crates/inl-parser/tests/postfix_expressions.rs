use inl_parser::{Declaration, ExpressionKind, Parser, TopLevelItem};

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
fn test_function_call() {
    let expression = parse_initializer("let result = calculate(10, 20)");

    assert!(matches!(
        expression,
        ExpressionKind::Call {
            arguments,
            ..
        } if arguments.len() == 2
    ));
}

#[test]
fn test_function_call_without_arguments() {
    let expression = parse_initializer("let result = calculate()");

    assert!(matches!(
        expression,
        ExpressionKind::Call {
            arguments,
            ..
        } if arguments.is_empty()
    ));
}

#[test]
fn test_member_access() {
    let expression = parse_initializer("let name = student.name");

    assert!(matches!(
        expression,
        ExpressionKind::MemberAccess {
            member,
            ..
        } if member == "name"
    ));
}

#[test]
fn test_array_literal() {
    let expression = parse_initializer("let numbers = [10, 20, 30]");

    assert!(matches!(
        expression,
        ExpressionKind::Array(elements)
        if elements.len() == 3
    ));
}

#[test]
fn test_empty_array() {
    let expression = parse_initializer("let numbers = []");

    assert!(matches!(
        expression,
        ExpressionKind::Array(elements)
        if elements.is_empty()
    ));
}

#[test]
fn test_array_indexing() {
    let expression = parse_initializer("let first = numbers[0]");

    assert!(matches!(expression, ExpressionKind::Index { .. }));
}

#[test]
fn test_chained_member_and_index_access() {
    let expression = parse_initializer("let username = users[0].name");

    assert!(matches!(
        expression,
        ExpressionKind::MemberAccess {
            member,
            object,
        } if member == "name"
            && matches!(
                object.kind,
                ExpressionKind::Index { .. }
            )
    ));
}

#[test]
fn test_chained_function_and_member_access() {
    let expression = parse_initializer("let result = calculator.add(10, 20)");

    assert!(matches!(
        expression,
        ExpressionKind::Call {
            callee,
            arguments,
        } if arguments.len() == 2
            && matches!(
                callee.kind,
                ExpressionKind::MemberAccess { .. }
            )
    ));
}

#[test]
fn test_array_index_with_expression() {
    let expression = parse_initializer("let result = numbers[1 + 2]");

    assert!(matches!(
        expression,
        ExpressionKind::Index { index, .. }
            if matches!(
                index.kind,
                ExpressionKind::Binary { .. }
            )
    ));
}

#[test]
fn test_chained_function_calls() {
    let expression = parse_initializer("let result = get_calculator().add(10)");

    assert!(matches!(
        expression,
        ExpressionKind::Call {
            callee,
            arguments,
        } if arguments.len() == 1
            && matches!(
                callee.kind,
                ExpressionKind::MemberAccess { .. }
            )
    ));
}

#[test]
fn test_array_trailing_comma() {
    let expression = parse_initializer("let numbers = [10, 20, 30,]");

    assert!(matches!(
        expression,
        ExpressionKind::Array(elements)
        if elements.len() == 3
    ));
}
