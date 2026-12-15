use inl_parser::Parser;

fn parse_source(source: &str) -> Result<inl_parser::Program, Vec<inl_parser::ParseError>> {
    let mut parser = Parser::new(source);
    parser.parse()
}

#[test]
fn parses_two_element_tuple() {
    assert!(parse_source("let pair = (10, 20)").is_ok());
}

#[test]
fn parses_single_element_tuple() {
    assert!(parse_source("let item = (10,)").is_ok());
}

#[test]
fn parses_empty_tuple() {
    assert!(parse_source("let empty = ()").is_ok());
}

#[test]
fn parses_nested_tuple() {
    assert!(parse_source("let nested = (10, (20, 30))").is_ok());
}

#[test]
fn keeps_parenthesized_expression_as_grouping() {
    assert!(parse_source("let total = (10 + 20) * 2").is_ok());
}

#[test]
fn parses_exclusive_range() {
    assert!(parse_source("let values = 1..10").is_ok());
}

#[test]
fn parses_inclusive_range() {
    assert!(parse_source("let values = 1..=10").is_ok());
}

#[test]
fn parses_range_with_arithmetic_bounds() {
    assert!(parse_source("let values = 1 + 2..10 * 3").is_ok());
}

#[test]
fn parses_propagation_operator() {
    assert!(parse_source("let user = get_user()?").is_ok());
}

#[test]
fn parses_chained_propagation_and_member_access() {
    assert!(parse_source("let name = get_user()?.profile.get_name()?").is_ok());
}

#[test]
fn rejects_chained_comparison_operators() {
    let result = parse_source("let invalid = a < b < c");
    assert!(result.is_err());
}

#[test]
fn rejects_chained_equality_operators() {
    let result = parse_source("let invalid = a == b != c");
    assert!(result.is_err());
}

#[test]
fn rejects_chained_range_operators() {
    let result = parse_source("let invalid = 1..10..20");
    assert!(result.is_err());
}
