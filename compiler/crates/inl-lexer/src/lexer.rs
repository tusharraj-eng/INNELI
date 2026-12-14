use crate::token::{LexError, Span, Token, TokenKind};

pub struct Lexer<'a> {
    source: &'a str,
    cursor: usize,

    line: usize,
    column: usize,

    tokens: Vec<Token>,
    errors: Vec<LexError>,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            cursor: 0,

            line: 1,
            column: 1,

            tokens: Vec::new(),
            errors: Vec::new(),
        }
    }

    pub fn tokenize(mut self) -> (Vec<Token>, Vec<LexError>) {
        while !self.is_at_end() {
            self.scan_token();
        }

        let span = self.current_span(self.cursor, self.line, self.column);

        self.tokens
            .push(Token::new(TokenKind::Eof, String::new(), span));

        (self.tokens, self.errors)
    }

    fn scan_token(&mut self) {
        let Some(ch) = self.peek() else {
            return;
        };

        match ch {
            ' ' | '\t' => {
                self.advance();
            }

            '\n' | '\r' => {
                self.scan_newline();
            }

            '/' if self.peek_next() == Some('/') => {
                self.scan_line_comment();
            }

            '/' if self.peek_next() == Some('*') => {
                self.scan_block_comment();
            }

            '"' => {
                self.scan_string();
            }

            '\'' => {
                self.scan_character();
            }

            '0'..='9' => {
                self.scan_number();
            }

            'a'..='z' | 'A'..='Z' | '_' => {
                self.scan_identifier();
            }

            '+' => self.scan_operator(TokenKind::Plus, Some(('=', TokenKind::PlusEqual))),

            '-' => self.scan_multi_operator(
                TokenKind::Minus,
                [
                    (Some('='), TokenKind::MinusEqual),
                    (Some('>'), TokenKind::Arrow),
                ],
            ),

            '*' => self.scan_operator(TokenKind::Star, Some(('=', TokenKind::StarEqual))),

            '%' => self.scan_operator(TokenKind::Percent, Some(('=', TokenKind::PercentEqual))),

            '/' => self.scan_operator(TokenKind::Slash, Some(('=', TokenKind::SlashEqual))),

            '=' => {
                self.scan_multi_operator(
                    TokenKind::Equal,
                    [
                        (Some('='), TokenKind::EqualEqual),
                        (Some('>'), TokenKind::FatArrow),
                    ],
                );
            }

            '!' => self.scan_operator(TokenKind::Bang, Some(('=', TokenKind::BangEqual))),

            '<' => {
                self.scan_multi_operator(
                    TokenKind::Less,
                    [
                        (Some('='), TokenKind::LessEqual),
                        (Some('<'), TokenKind::ShiftLeft),
                    ],
                );
            }

            '>' => {
                self.scan_multi_operator(
                    TokenKind::Greater,
                    [
                        (Some('='), TokenKind::GreaterEqual),
                        (Some('>'), TokenKind::ShiftRight),
                    ],
                );
            }

            '.' => {
                let start = self.cursor;
                let line = self.line;
                let column = self.column;

                self.advance();

                let kind = if self.match_char('.') {
                    if self.match_char('=') {
                        TokenKind::RangeInclusive
                    } else {
                        TokenKind::Range
                    }
                } else {
                    TokenKind::Dot
                };

                self.emit(kind, start, line, column);
            }

            '&' => self.single(TokenKind::Ampersand),
            '|' => self.single(TokenKind::Pipe),
            '^' => self.single(TokenKind::Caret),
            '~' => self.single(TokenKind::Tilde),
            '?' => self.single(TokenKind::Question),

            '(' => self.single(TokenKind::LeftParen),
            ')' => self.single(TokenKind::RightParen),

            '{' => self.single(TokenKind::LeftBrace),
            '}' => self.single(TokenKind::RightBrace),

            '[' => self.single(TokenKind::LeftBracket),
            ']' => self.single(TokenKind::RightBracket),

            ',' => self.single(TokenKind::Comma),
            ':' => self.single(TokenKind::Colon),
            ';' => self.single(TokenKind::Semicolon),

            _ => {
                let start = self.cursor;
                let line = self.line;
                let column = self.column;

                self.advance();

                let span = self.current_span(start, line, column);

                self.errors.push(LexError {
                    message: format!("Unexpected character '{}'", ch),
                    span,
                });
            }
        }
    }

    fn scan_identifier(&mut self) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        while matches!(self.peek(), Some('a'..='z' | 'A'..='Z' | '0'..='9' | '_')) {
            self.advance();
        }

        let text = &self.source[start..self.cursor];

        let kind = match text {
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "const" => TokenKind::Const,
            "func" => TokenKind::Func,
            "return" => TokenKind::Return,

            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "for" => TokenKind::For,
            "while" => TokenKind::While,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "match" => TokenKind::Match,
            "in" => TokenKind::In,

            "struct" => TokenKind::Struct,
            "class" => TokenKind::Class,
            "interface" => TokenKind::Interface,
            "enum" => TokenKind::Enum,

            "import" => TokenKind::Import,
            "export" => TokenKind::Export,
            "as" => TokenKind::As,

            "try" => TokenKind::Try,
            "catch" => TokenKind::Catch,
            "finally" => TokenKind::Finally,
            "throw" => TokenKind::Throw,

            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,

            "async" => TokenKind::Async,
            "await" => TokenKind::Await,

            "pub" => TokenKind::Pub,
            "private" => TokenKind::Private,

            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "null" => TokenKind::Null,

            "self" => TokenKind::SelfValue,
            "super" => TokenKind::Super,

            "extends" => TokenKind::Extends,
            "implements" => TokenKind::Implements,
            "override" => TokenKind::Override,
            "abstract" => TokenKind::Abstract,
            "static" => TokenKind::Static,
            "final" => TokenKind::Final,

            _ => TokenKind::Identifier,
        };

        self.emit(kind, start, line, column);
    }

    fn scan_number(&mut self) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        let mut kind = TokenKind::Integer;

        // Binary, octal and hexadecimal integer literals.
        if self.peek() == Some('0') {
            let radix_info = match self.peek_next() {
                Some('b' | 'B') => Some((2, "binary")),
                Some('o' | 'O') => Some((8, "octal")),
                Some('x' | 'X') => Some((16, "hexadecimal")),
                _ => None,
            };

            if let Some((radix, description)) = radix_info {
                self.advance();
                self.advance();

                let digits_start = self.cursor;

                self.scan_radix_digits();

                let digits = &self.source[digits_start..self.cursor];

                let issues = validate_digit_sequence(digits, radix, description, digits_start);

                self.record_numeric_issues(issues, start, line, column);

                self.emit(TokenKind::Integer, start, line, column);
                return;
            }
        }

        // Decimal integer digits.
        self.scan_decimal_digits();

        let integer_end = self.cursor;
        let integer_digits = &self.source[start..integer_end];

        let issues = validate_digit_sequence(integer_digits, 10, "decimal", start);

        self.record_numeric_issues(issues, start, line, column);

        // Fractional part.
        if self.peek() == Some('.') && self.peek_next() != Some('.') {
            kind = TokenKind::Float;

            self.advance();

            let fraction_start = self.cursor;

            self.scan_decimal_digits();

            let fraction = &self.source[fraction_start..self.cursor];

            let issues = validate_digit_sequence(fraction, 10, "fractional", fraction_start);

            self.record_numeric_issues(issues, start, line, column);
        }

        // Scientific notation.
        if matches!(self.peek(), Some('e' | 'E')) {
            kind = TokenKind::Float;

            self.advance();

            if matches!(self.peek(), Some('+' | '-')) {
                self.advance();
            }

            let exponent_start = self.cursor;

            self.scan_decimal_digits();

            let exponent = &self.source[exponent_start..self.cursor];

            let issues = validate_digit_sequence(exponent, 10, "exponent", exponent_start);

            self.record_numeric_issues(issues, start, line, column);
        }

        self.emit(kind, start, line, column);
    }

    fn scan_decimal_digits(&mut self) {
        while matches!(self.peek(), Some('0'..='9' | '_')) {
            self.advance();
        }
    }

    fn scan_radix_digits(&mut self) {
        while matches!(self.peek(), Some('a'..='z' | 'A'..='Z' | '0'..='9' | '_')) {
            self.advance();
        }
    }

    fn record_numeric_issues(
        &mut self,
        issues: Vec<(String, usize, usize)>,
        token_start: usize,
        line: usize,
        column: usize,
    ) {
        for (message, start, end) in issues {
            let start_column = column + (start - token_start);
            let end_column = column + (end - token_start);

            self.errors.push(LexError {
                message,
                span: Span {
                    start,
                    end,
                    line,
                    column: start_column,
                    end_line: line,
                    end_column,
                },
            });
        }
    }

    fn scan_string(&mut self) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        self.advance();

        let mut terminated = false;

        while let Some(ch) = self.peek() {
            if ch == '"' {
                self.advance();
                terminated = true;
                break;
            }

            if ch == '\n' || ch == '\r' {
                break;
            }

            if ch == '\\' {
                self.advance();

                match self.peek() {
                    Some('n' | 't' | 'r' | '\\' | '"' | '0') => {
                        self.advance();
                    }

                    Some(_) => {
                        let error_start = self.cursor;
                        let error_line = self.line;
                        let error_column = self.column;

                        self.advance();

                        self.errors.push(LexError {
                            message: "Invalid string escape sequence".to_string(),
                            span: self.current_span(error_start, error_line, error_column),
                        });
                    }

                    None => break,
                }
            } else {
                self.advance();
            }
        }

        if terminated {
            self.emit(TokenKind::String, start, line, column);
        } else {
            self.errors.push(LexError {
                message: "Unterminated string literal".to_string(),
                span: self.current_span(start, line, column),
            });
        }
    }

    fn scan_character(&mut self) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        self.advance();

        let mut character_count = 0;
        let mut terminated = false;
        let mut valid = true;

        while let Some(ch) = self.peek() {
            if ch == '\'' {
                self.advance();
                terminated = true;
                break;
            }

            if ch == '\n' || ch == '\r' {
                break;
            }

            if ch == '\\' {
                self.advance();

                match self.peek() {
                    Some('n' | 't' | 'r' | '\\' | '\'' | '0') => {
                        self.advance();
                        character_count += 1;
                    }
                    Some(_) => {
                        let error_start = self.cursor;
                        let error_line = self.line;
                        let error_column = self.column;

                        self.advance();

                        self.errors.push(LexError {
                            message: "Invalid character escape sequence".to_string(),
                            span: self.current_span(error_start, error_line, error_column),
                        });

                        character_count += 1;
                        valid = false;
                    }
                    None => break,
                }
            } else {
                self.advance();
                character_count += 1;
            }
        }

        if !terminated {
            self.errors.push(LexError {
                message: "Unterminated character literal".to_string(),
                span: self.current_span(start, line, column),
            });

            return;
        }

        if character_count != 1 {
            self.errors.push(LexError {
                message: "Character literal must contain exactly one character".to_string(),
                span: self.current_span(start, line, column),
            });

            return;
        }

        if valid {
            self.emit(TokenKind::Character, start, line, column);
        }
    }

    fn scan_newline(&mut self) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        let ch = self.advance();

        if ch == Some('\r') && self.peek() == Some('\n') {
            self.advance();
        }

        self.tokens.push(Token::new(
            TokenKind::Newline,
            self.source[start..self.cursor].to_string(),
            self.current_span(start, line, column),
        ));
    }

    fn scan_line_comment(&mut self) {
        while !matches!(self.peek(), None | Some('\n' | '\r')) {
            self.advance();
        }
    }

    fn scan_block_comment(&mut self) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        self.advance();
        self.advance();

        while !self.is_at_end() {
            if self.peek() == Some('*') && self.peek_next() == Some('/') {
                self.advance();
                self.advance();
                return;
            }

            if matches!(self.peek(), Some('\n' | '\r')) {
                self.scan_newline();
            } else {
                self.advance();
            }
        }

        self.errors.push(LexError {
            message: "Unterminated block comment".to_string(),
            span: self.current_span(start, line, column),
        });
    }

    fn scan_operator(&mut self, normal: TokenKind, alternative: Option<(char, TokenKind)>) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        self.advance();

        let kind = match alternative {
            Some((ch, token)) if self.match_char(ch) => token,
            _ => normal,
        };

        self.emit(kind, start, line, column);
    }

    fn scan_multi_operator(
        &mut self,
        normal: TokenKind,
        alternatives: [(Option<char>, TokenKind); 2],
    ) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        self.advance();

        let mut kind = normal;

        for (character, token) in alternatives {
            if let Some(ch) = character {
                if self.peek() == Some(ch) {
                    self.advance();
                    kind = token;
                    break;
                }
            }
        }

        self.emit(kind, start, line, column);
    }

    fn single(&mut self, kind: TokenKind) {
        let start = self.cursor;
        let line = self.line;
        let column = self.column;

        self.advance();

        self.emit(kind, start, line, column);
    }

    fn emit(&mut self, kind: TokenKind, start: usize, line: usize, column: usize) {
        let lexeme = self.source[start..self.cursor].to_string();

        let span = self.current_span(start, line, column);

        self.tokens.push(Token::new(kind, lexeme, span));
    }

    fn current_span(&self, start: usize, line: usize, column: usize) -> Span {
        Span {
            start,
            end: self.cursor,
            line,
            column,
            end_line: self.line,
            end_column: self.column,
        }
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;

        self.cursor += ch.len_utf8();

        match ch {
            '\r' => {
                self.line += 1;
                self.column = 1;
            }
            '\n' => {
                let previous_was_cr = self.source[..self.cursor].ends_with("\r\n");

                if !previous_was_cr {
                    self.line += 1;
                    self.column = 1;
                }
            }
            _ => {
                self.column += 1;
            }
        }

        Some(ch)
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.peek() == Some(expected) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn peek(&self) -> Option<char> {
        self.source.get(self.cursor..)?.chars().next()
    }

    fn peek_next(&self) -> Option<char> {
        let mut chars = self.source.get(self.cursor..)?.chars();

        chars.next()?;
        chars.next()
    }

    fn is_at_end(&self) -> bool {
        self.cursor >= self.source.len()
    }
}

fn validate_digit_sequence(
    value: &str,
    radix: u32,
    description: &str,
    absolute_start: usize,
) -> Vec<(String, usize, usize)> {
    let mut issues = Vec::new();

    if value.is_empty() {
        issues.push((
            format!("Missing digits in {description} literal"),
            absolute_start,
            absolute_start,
        ));

        return issues;
    }

    let chars: Vec<(usize, char)> = value.char_indices().collect();

    for (index, (byte_offset, ch)) in chars.iter().enumerate() {
        if *ch == '_' {
            let previous_is_digit = index > 0 && chars[index - 1].1.to_digit(radix).is_some();

            let next_is_digit =
                index + 1 < chars.len() && chars[index + 1].1.to_digit(radix).is_some();

            if !previous_is_digit || !next_is_digit {
                issues.push((
                    "Invalid digit separator: underscores must appear between digits".to_string(),
                    absolute_start + byte_offset,
                    absolute_start + byte_offset + 1,
                ));
            }
        } else if ch.to_digit(radix).is_none() {
            issues.push((
                format!("Digit '{}' is not valid in a {} literal", ch, description),
                absolute_start + byte_offset,
                absolute_start + byte_offset + ch.len_utf8(),
            ));
        }
    }

    issues
}
