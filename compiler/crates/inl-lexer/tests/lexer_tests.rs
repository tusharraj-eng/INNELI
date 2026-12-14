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

#[test]
fn test_decimal_integer() {
    let source = "12345";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Integer);
    assert_eq!(tokens[0].lexeme, "12345");
}

#[test]
fn test_binary_integer() {
    let source = "0b1010";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Integer);
    assert_eq!(tokens[0].lexeme, "0b1010");
}

#[test]
fn test_octal_integer() {
    let source = "0o17";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Integer);
}

#[test]
fn test_hexadecimal_integer() {
    let source = "0xFF";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Integer);
}

#[test]
fn test_floating_point() {
    let source = "12.56";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Float);
}

#[test]
fn test_scientific_notation() {
    let source = "1.25e3";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Float);
}

#[test]
fn test_numeric_digit_separators() {
    let source = "1_000_000";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());
    assert_eq!(tokens[0].kind, TokenKind::Integer);
}

#[test]
fn test_invalid_binary_number() {
    let source = "0b102";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 1);
    assert_eq!(tokens[0].kind, TokenKind::Integer);
}

#[test]
fn test_invalid_hexadecimal_number() {
    let source = "0x";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 1);
}

#[test]
fn test_invalid_numeric_separators() {
    let source = "1__000";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 2);

    assert!(
        errors
            .iter()
            .all(|error| { error.message.contains("Invalid digit separator") })
    );
}

#[test]
fn test_invalid_trailing_decimal_point() {
    let source = "12.";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 1);
}

#[test]
fn test_invalid_scientific_exponent() {
    let source = "1e+";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 1);
}

#[test]
fn test_range_after_integer() {
    let source = "1..10";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    assert_eq!(tokens[0].kind, TokenKind::Integer);
    assert_eq!(tokens[1].kind, TokenKind::Range);
    assert_eq!(tokens[2].kind, TokenKind::Integer);
}

#[test]
fn test_invalid_hexadecimal_character() {
    let source = "0xG";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 1);
    assert_eq!(tokens[0].kind, TokenKind::Integer);
    assert_eq!(tokens[0].lexeme, "0xG");
}

#[test]
fn test_invalid_octal_digit() {
    let source = "0o89";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 2);

    assert_eq!(
        errors[0].message,
        "Digit '8' is not valid in a octal literal"
    );

    assert_eq!(
        errors[1].message,
        "Digit '9' is not valid in a octal literal"
    );

    assert_eq!(tokens[0].kind, TokenKind::Integer);
    assert_eq!(tokens[0].lexeme, "0o89");
}

#[test]
fn test_invalid_binary_digit_separators() {
    let source = "0b1__0";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 2);

    assert!(
        errors
            .iter()
            .all(|error| { error.message.contains("Invalid digit separator") })
    );

    assert_eq!(tokens[0].kind, TokenKind::Integer);
    assert_eq!(tokens[0].lexeme, "0b1__0");
}

#[test]
fn test_float_followed_by_range_operator() {
    let source = "1.2..3";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    assert_eq!(tokens[0].kind, TokenKind::Float);
    assert_eq!(tokens[0].lexeme, "1.2");

    assert_eq!(tokens[1].kind, TokenKind::Range);
    assert_eq!(tokens[1].lexeme, "..");

    assert_eq!(tokens[2].kind, TokenKind::Integer);
    assert_eq!(tokens[2].lexeme, "3");
}

#[test]
fn test_valid_float_with_digit_separators() {
    let source = "1_2.3_4e5_6";

    let (tokens, errors) = Lexer::new(source).tokenize();

    assert!(errors.is_empty());

    assert_eq!(tokens[0].kind, TokenKind::Float);
    assert_eq!(tokens[0].lexeme, "1_2.3_4e5_6");
}

#[test]
fn test_numeric_error_recovery() {
    let test_cases = [
        ("let x = 0xG; let y = 100;", "100", 1),
        ("let x = 0b102; let y = 200;", "200", 1),
        ("let x = 0o89; let y = 300;", "300", 2),
        ("let x = 0x; let y = 400;", "400", 1),
    ];

    for (source, expected_value, expected_errors) in test_cases {
        let (tokens, errors) = Lexer::new(source).tokenize();

        assert_eq!(
            errors.len(),
            expected_errors,
            "Unexpected error count for: {source}"
        );

        let let_count = tokens
            .iter()
            .filter(|token| token.kind == TokenKind::Let)
            .count();

        assert_eq!(let_count, 2, "Lexer failed to recover for: {source}");

        assert!(
            tokens.iter().any(|token| token.lexeme == expected_value),
            "Expected value {expected_value} was not tokenized"
        );

        assert_eq!(tokens.last().unwrap().kind, TokenKind::Eof);
    }
}

#[test]
fn test_numeric_diagnostic_messages() {
    let test_cases: &[(&str, &[&str])] = &[
        ("0b102", &["Digit '2' is not valid in a binary literal"]),
        (
            "0o89",
            &[
                "Digit '8' is not valid in a octal literal",
                "Digit '9' is not valid in a octal literal",
            ],
        ),
        ("0xG", &["Digit 'G' is not valid in a hexadecimal literal"]),
        ("0x", &["Missing digits in hexadecimal literal"]),
        (
            "0b1__0",
            &[
                "Invalid digit separator: underscores must appear between digits",
                "Invalid digit separator: underscores must appear between digits",
            ],
        ),
        ("12.", &["Missing digits in fractional literal"]),
        ("1e+", &["Missing digits in exponent literal"]),
    ];

    for (source, expected_messages) in test_cases {
        let (_tokens, errors) = Lexer::new(source).tokenize();

        assert_eq!(
            errors.len(),
            expected_messages.len(),
            "Unexpected error count for: {source}"
        );

        for (error, expected_message) in errors.iter().zip(expected_messages.iter()) {
            assert_eq!(
                error.message, *expected_message,
                "Unexpected diagnostic for: {source}"
            );
        }
    }
}

#[test]
fn test_multiple_numeric_diagnostics() {
    let source = "1_.2_";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 2, "Expected two numeric diagnostics");

    assert!(
        errors
            .iter()
            .all(|error| { error.message.contains("Invalid digit separator") })
    );
}

#[test]
fn test_numeric_diagnostics_have_exact_spans() {
    let source = "1_.2_";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 2);

    // First invalid underscore.
    assert_eq!(errors[0].span.start, 1);
    assert_eq!(errors[0].span.end, 2);
    assert_eq!(errors[0].span.line, 1);
    assert_eq!(errors[0].span.column, 2);
    assert_eq!(errors[0].span.end_column, 3);

    // Second invalid underscore.
    assert_eq!(errors[1].span.start, 4);
    assert_eq!(errors[1].span.end, 5);
    assert_eq!(errors[1].span.line, 1);
    assert_eq!(errors[1].span.column, 5);
    assert_eq!(errors[1].span.end_column, 6);
}

#[test]
fn test_missing_radix_digits_have_zero_width_span() {
    let source = "0x";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 1);

    assert_eq!(errors[0].span.start, 2);
    assert_eq!(errors[0].span.end, 2);
    assert_eq!(errors[0].span.line, 1);
    assert_eq!(errors[0].span.column, 3);
}

#[test]
fn test_numeric_diagnostic_spans_after_newline() {
    let source = "let first = 10;\nlet second = 1_.2_";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 2);

    // First invalid underscore.
    assert_eq!(errors[0].span.line, 2);
    assert_eq!(errors[0].span.column, 15);
    assert_eq!(errors[0].span.start, 30);
    assert_eq!(errors[0].span.end, 31);

    // Second invalid underscore.
    assert_eq!(errors[1].span.line, 2);
    assert_eq!(errors[1].span.column, 18);
    assert_eq!(errors[1].span.start, 33);
    assert_eq!(errors[1].span.end, 34);
}

#[test]
fn test_numeric_diagnostic_spans_after_unicode() {
    let source = "let label = \"é\"; let value = 1_.2_";

    let (_tokens, errors) = Lexer::new(source).tokenize();

    assert_eq!(errors.len(), 2);

    // First invalid underscore.
    assert_eq!(errors[0].span.line, 1);
    assert_eq!(errors[0].span.column, 31);
    assert_eq!(errors[0].span.start, 31);
    assert_eq!(errors[0].span.end, 32);

    // Second invalid underscore.
    assert_eq!(errors[1].span.line, 1);
    assert_eq!(errors[1].span.column, 34);
    assert_eq!(errors[1].span.start, 34);
    assert_eq!(errors[1].span.end, 35);
}
