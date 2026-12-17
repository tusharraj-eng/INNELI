//! Source formatter for INNELI.
use inl_lexer::{Lexer, Token, TokenKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}
impl std::fmt::Display for FormatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}: {}", self.line, self.column, self.message)
    }
}
impl std::error::Error for FormatError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormatConfig {
    pub indent_width: usize,
    pub max_blank_lines: usize,
}
impl Default for FormatConfig {
    fn default() -> Self {
        Self {
            indent_width: 4,
            max_blank_lines: 1,
        }
    }
}

pub fn format_source(source: &str) -> Result<String, FormatError> {
    format_with_config(source, FormatConfig::default())
}

pub fn format_with_config(source: &str, config: FormatConfig) -> Result<String, FormatError> {
    let (tokens, errors) = Lexer::new(source).tokenize();
    if let Some(error) = errors.first() {
        return Err(FormatError {
            message: error.message.clone(),
            line: error.span.line,
            column: error.span.column,
        });
    }
    format_tokens(&tokens, config)
}

fn format_tokens(tokens: &[Token], config: FormatConfig) -> Result<String, FormatError> {
    let mut out = String::new();
    let mut indent = 0usize;
    let mut line_start = true;
    let mut previous: Option<TokenKind> = None;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;
    let indent_text = " ".repeat(config.indent_width);
    for token in tokens.iter().filter(|t| t.kind != TokenKind::Eof) {
        let kind = token.kind;
        if kind == TokenKind::Newline {
            if !line_start && !out.ends_with('\n') {
                out.push('\n');
                line_start = true;
            }
            previous = Some(kind);
            continue;
        }
        if kind == TokenKind::RightBrace {
            trim_spaces(&mut out);
            if !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            indent = indent.saturating_sub(1);
            write_indent(&mut out, indent, &indent_text, &mut line_start);
        } else {
            let needs_space = match kind {
                TokenKind::Comma
                | TokenKind::Semicolon
                | TokenKind::RightParen
                | TokenKind::RightBracket
                | TokenKind::Dot => false,
                TokenKind::LeftParen | TokenKind::LeftBracket => matches!(
                    previous,
                    Some(TokenKind::If | TokenKind::While | TokenKind::For | TokenKind::Match)
                ),
                TokenKind::Colon => false,
                TokenKind::LeftBrace => previous.is_some(),
                _ => matches!(
                    previous,
                    Some(
                        TokenKind::Identifier
                            | TokenKind::Integer
                            | TokenKind::Float
                            | TokenKind::String
                            | TokenKind::Character
                            | TokenKind::True
                            | TokenKind::False
                            | TokenKind::Null
                            | TokenKind::RightParen
                            | TokenKind::RightBracket
                            | TokenKind::RightBrace
                            | TokenKind::Plus
                            | TokenKind::Minus
                            | TokenKind::Star
                            | TokenKind::Slash
                            | TokenKind::Equal
                            | TokenKind::EqualEqual
                            | TokenKind::BangEqual
                            | TokenKind::Less
                            | TokenKind::Greater
                            | TokenKind::LessEqual
                            | TokenKind::GreaterEqual
                            | TokenKind::And
                            | TokenKind::Or
                            | TokenKind::FatArrow
                            | TokenKind::Arrow
                            | TokenKind::Comma
                            | TokenKind::Colon
                            | TokenKind::Let
                            | TokenKind::Mut
                            | TokenKind::Const
                            | TokenKind::Return
                            | TokenKind::Func
                            | TokenKind::Struct
                            | TokenKind::Class
                            | TokenKind::Interface
                            | TokenKind::Enum
                    )
                ),
            };
            if needs_space && !line_start && !out.ends_with(' ') && !out.ends_with('\n') {
                out.push(' ');
            }
            write_indent(&mut out, indent, &indent_text, &mut line_start);
        }
        out.push_str(&token.lexeme);
        line_start = false;
        match kind {
            TokenKind::LeftParen => paren_depth += 1,
            TokenKind::RightParen => paren_depth = paren_depth.saturating_sub(1),
            TokenKind::LeftBracket => bracket_depth += 1,
            TokenKind::RightBracket => bracket_depth = bracket_depth.saturating_sub(1),
            TokenKind::LeftBrace => {
                indent += 1;
                out.push('\n');
                line_start = true;
            }
            TokenKind::RightBrace => {
                if previous != Some(TokenKind::LeftBrace) {
                    out.push('\n');
                    line_start = true;
                }
            }
            TokenKind::Comma => out.push(' '),
            TokenKind::Semicolon => {
                out.push('\n');
                line_start = true;
            }
            _ => {}
        }
        if paren_depth == 0 && bracket_depth == 0 && matches!(kind, TokenKind::RightBrace) {
            // Keep a following else/catch/finally on the same logical line.
        }
        previous = Some(kind);
    }
    trim_spaces(&mut out);
    while out.ends_with('\n') {
        out.pop();
    }
    if !out.is_empty() {
        out.push('\n');
    }
    Ok(out)
}
fn write_indent(out: &mut String, indent: usize, text: &str, line_start: &mut bool) {
    if *line_start {
        for _ in 0..indent {
            out.push_str(text);
        }
        *line_start = false;
    }
}
fn trim_spaces(out: &mut String) {
    while out.ends_with(' ') || out.ends_with('\t') {
        out.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_blocks_and_spacing() {
        let formatted = format_source("func main(){let x=1;println(x);}").unwrap();
        assert_eq!(
            formatted,
            "func main() {\n    let x = 1;\n    println(x);\n}\n"
        );
    }
    #[test]
    fn formatting_is_idempotent() {
        let once = format_source("func main(){return 1+2;}").unwrap();
        assert_eq!(format_source(&once).unwrap(), once);
    }
    #[test]
    fn rejects_lexical_errors() {
        // This input is lexically invalid because its string literal is unterminated.
        assert!(format_source("func main() { let message = \"unterminated; }").is_err());
    }
}
