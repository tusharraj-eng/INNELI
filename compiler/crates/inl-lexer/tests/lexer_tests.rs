use inl_lexer::{Lexer, TokenKind};

#[test]
fn test_variable_declaration() {
    let source = "let age = 21";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    assert_eq!(tokens[0].kind, TokenKind::Let);
    assert_eq!(tokens[1].kind, TokenKind::Identifier);
    assert_eq!(tokens[2].kind, TokenKind::Equal);
    assert_eq!(tokens[3].kind, TokenKind::Integer);
    assert_eq!(tokens[4].kind, TokenKind::Eof);
}

#[test]
fn test_keywords() {
    let source = "func main() { return true }";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    assert_eq!(tokens[0].kind, TokenKind::Func);
    assert_eq!(tokens[1].kind, TokenKind::Identifier);
    assert_eq!(tokens[2].kind, TokenKind::LeftParen);
    assert_eq!(tokens[3].kind, TokenKind::RightParen);
    assert_eq!(tokens[4].kind, TokenKind::LeftBrace);
    assert_eq!(tokens[5].kind, TokenKind::Return);
    assert_eq!(tokens[6].kind, TokenKind::True);
}

#[test]
fn test_arithmetic_operators() {
    let source = "10 + 20 * 30";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    assert_eq!(tokens[0].kind, TokenKind::Integer);
    assert_eq!(tokens[1].kind, TokenKind::Plus);
    assert_eq!(tokens[2].kind, TokenKind::Integer);
    assert_eq!(tokens[3].kind, TokenKind::Star);
}

#[test]
fn test_range_operators() {
    let source = "1..10 1..=10";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    assert_eq!(tokens[1].kind, TokenKind::Range);
    assert_eq!(tokens[4].kind, TokenKind::RangeInclusive);
}

#[test]
fn test_string_literal() {
    let source = r#""Hello INNELI""#;

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    assert_eq!(tokens[0].kind, TokenKind::String);
    assert_eq!(tokens[0].lexeme, r#""Hello INNELI""#);
}

#[test]
fn test_unterminated_string() {
    let source = r#""Hello"#;

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 1);
}

#[test]
fn test_arrow_operator() {
    let source = "->";
    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Arrow);
    assert_eq!(tokens[1].kind, TokenKind::Eof);
}

#[test]
fn test_windows_crlf_line_tracking() {
    let source = "let age = 20\r\nlet name = \"INNELI\"";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    let name_token = tokens
        .iter()
        .find(|token| token.lexeme == "name")
        .expect("Expected name identifier");

    assert_eq!(name_token.span.line, 2);
    assert_eq!(name_token.span.column, 5);
}

#[test]
fn test_unix_lf_line_tracking() {
    let source = "let age = 20\nlet name = \"INNELI\"";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    let name_token = tokens
        .iter()
        .find(|token| token.lexeme == "name")
        .expect("Expected name identifier");

    assert_eq!(name_token.span.line, 2);
    assert_eq!(name_token.span.column, 5);
}

#[test]
fn test_character_literal() {
    let source = "'A'";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Character);
    assert_eq!(tokens[0].lexeme, "'A'");
}

#[test]
fn test_escaped_character() {
    let source = r"'\n'";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Character);
}

#[test]
fn test_unicode_character() {
    let source = "'é'";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Character);
}

#[test]
fn test_invalid_multi_character_literal() {
    let source = "'AB'";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].message,
        "Character literal must contain exactly one character"
    );
}
