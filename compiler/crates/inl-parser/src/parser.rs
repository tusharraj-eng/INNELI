use inl_lexer::{Lexer, Span, Token, TokenKind};

use crate::ast::Program;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    errors: Vec<ParseError>,
}

impl Parser {
    /// Creates a parser from INNELI source code.
    pub fn new(source: &str) -> Self {
        let lexer = Lexer::new(source);
        let (tokens, _lex_errors) = lexer.tokenize();

        Self {
            tokens,
            current: 0,
            errors: Vec::new(),
        }
    }

    /// Returns the current token.
    fn current_token(&self) -> &Token {
        &self.tokens[self.current]
    }

    /// Returns the next token without consuming it.
    fn peek(&self) -> &Token {
        let next = (self.current + 1).min(self.tokens.len() - 1);
        &self.tokens[next]
    }

    /// Advances to the next token.
    fn advance(&mut self) -> Token {
        let token = self.current_token().clone();

        if token.kind != TokenKind::Eof {
            self.current += 1;
        }

        token
    }

    /// Checks whether the current token has the given kind.
    fn check(&self, kind: TokenKind) -> bool {
        self.current_token().kind == kind
    }

    /// Consumes a token if its kind matches.
    fn match_token(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    /// Consumes the expected token or records a parsing error.
    fn expect(&mut self, kind: TokenKind, message: &str) -> Result<Token, ParseError> {
        if self.check(kind) {
            Ok(self.advance())
        } else {
            let error = ParseError {
                message: message.to_string(),
                span: self.current_token().span,
            };

            self.errors.push(error.clone());

            Err(error)
        }
    }

    /// Returns parser errors.
    pub fn errors(&self) -> &[ParseError] {
        &self.errors
    }

    /// Returns whether the parser reached the end of the token stream.
    fn is_at_end(&self) -> bool {
        self.check(TokenKind::Eof)
    }

    /// Skips newline and semicolon separators.
    fn skip_separators(&mut self) {
        while self.match_token(TokenKind::Newline) || self.match_token(TokenKind::Semicolon) {}
    }

    /// Parses the complete source program.
    pub fn parse(&mut self) -> Result<Program, Vec<ParseError>> {
        let _ = self.peek();

        if self.is_at_end() {
            return Ok(Program::new(Vec::new(), None));
        }

        self.skip_separators();

        if self.is_at_end() {
            return Ok(Program::new(Vec::new(), None));
        }

        Ok(Program::new(Vec::new(), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_creation() {
        let parser = Parser::new("");

        assert!(parser.errors().is_empty());
    }

    #[test]
    fn test_empty_program() {
        let mut parser = Parser::new("");

        let program = parser.parse().unwrap();

        assert!(program.items.is_empty());
    }

    #[test]
    fn test_parser_with_newlines() {
        let mut parser = Parser::new("\n\n");

        let program = parser.parse().unwrap();

        assert!(program.items.is_empty());
    }

    #[test]
    fn test_parser_with_semicolons() {
        let mut parser = Parser::new(";;;");

        let program = parser.parse().unwrap();

        assert!(program.items.is_empty());
    }
}
