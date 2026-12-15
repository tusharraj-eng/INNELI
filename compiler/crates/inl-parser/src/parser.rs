use inl_lexer::{Lexer, Span, Token, TokenKind};

use crate::ast::{Program, TopLevelItem};
use crate::declaration::{Declaration, Mutability, VariableDeclaration};
use crate::expression::{Expression, ExpressionKind, Literal};
use crate::types::{TypeExpression, TypeKind};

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
    pub fn new(source: &str) -> Self {
        let lexer = Lexer::new(source);
        let (tokens, lex_errors) = lexer.tokenize();

        let errors = lex_errors
            .into_iter()
            .map(|error| ParseError {
                message: error.message,
                span: error.span,
            })
            .collect();

        Self {
            tokens,
            current: 0,
            errors,
        }
    }

    fn current_token(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn check(&self, kind: TokenKind) -> bool {
        self.current_token().kind == kind
    }

    fn advance(&mut self) -> Token {
        let token = self.current_token().clone();

        if !self.is_at_end() {
            self.current += 1;
        }

        token
    }

    fn is_at_end(&self) -> bool {
        self.check(TokenKind::Eof)
    }

    fn match_token(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: TokenKind, message: &str) -> Result<Token, ParseError> {
        if self.check(kind) {
            return Ok(self.advance());
        }

        let error = ParseError {
            message: message.to_string(),
            span: self.current_token().span,
        };

        self.errors.push(error.clone());

        Err(error)
    }

    fn skip_newlines(&mut self) {
        while self.match_token(TokenKind::Newline) {}
    }

    fn skip_separators(&mut self) {
        while self.match_token(TokenKind::Newline) || self.match_token(TokenKind::Semicolon) {}
    }

    fn combine_spans(start: Span, end: Span) -> Span {
        Span {
            start: start.start,
            end: end.end,
            line: start.line,
            column: start.column,
            end_line: end.end_line,
            end_column: end.end_column,
        }
    }

    pub fn errors(&self) -> &[ParseError] {
        &self.errors
    }

    fn binary_operator(kind: TokenKind) -> Option<(u8, crate::expression::BinaryOperator)> {
        use crate::expression::BinaryOperator::*;

        let result = match kind {
            // Multiplication, division, remainder
            TokenKind::Star => (10, Multiply),
            TokenKind::Slash => (10, Divide),
            TokenKind::Percent => (10, Remainder),

            // Addition and subtraction
            TokenKind::Plus => (9, Add),
            TokenKind::Minus => (9, Subtract),

            // Bitwise operators
            TokenKind::ShiftLeft => (8, ShiftLeft),
            TokenKind::ShiftRight => (8, ShiftRight),

            TokenKind::Less => (7, Less),
            TokenKind::Greater => (7, Greater),
            TokenKind::LessEqual => (7, LessEqual),
            TokenKind::GreaterEqual => (7, GreaterEqual),

            TokenKind::EqualEqual => (6, Equal),
            TokenKind::BangEqual => (6, NotEqual),

            TokenKind::Ampersand => (5, BitwiseAnd),
            TokenKind::Caret => (4, BitwiseXor),
            TokenKind::Pipe => (3, BitwiseOr),

            TokenKind::And => (2, And),
            TokenKind::Or => (1, Or),

            _ => return None,
        };

        Some(result)
    }

    fn parse_unary_expression(&mut self) -> Result<Expression, ParseError> {
        use crate::expression::UnaryOperator;

        let operator = match self.current_token().kind {
            TokenKind::Plus => Some(UnaryOperator::Positive),
            TokenKind::Minus => Some(UnaryOperator::Negative),
            TokenKind::Bang | TokenKind::Not => Some(UnaryOperator::Not),
            TokenKind::Tilde => Some(UnaryOperator::BitwiseNot),
            _ => None,
        };

        if let Some(operator) = operator {
            let token = self.advance();

            let operand = self.parse_unary_expression()?;

            let span = Self::combine_spans(token.span, operand.span);

            return Ok(Expression {
                kind: ExpressionKind::Unary {
                    operator,
                    operand: Box::new(operand),
                },
                span,
            });
        }

        self.parse_primary_expression()
    }

    // --------------------------------------------------
    // PROGRAM PARSER
    // --------------------------------------------------

    pub fn parse(&mut self) -> Result<Program, Vec<ParseError>> {
        let start_span = self.current_token().span;
        let mut items = Vec::new();

        self.skip_separators();

        while !self.is_at_end() {
            let previous_position = self.current;

            match self.parse_variable_declaration() {
                Ok(declaration) => {
                    items.push(TopLevelItem::Declaration(Declaration::Variable(
                        declaration,
                    )));
                }

                Err(_) => {
                    // Recover from invalid input.
                    while !self.is_at_end()
                        && !self.check(TokenKind::Newline)
                        && !self.check(TokenKind::Semicolon)
                    {
                        self.advance();
                    }
                }
            }

            self.skip_separators();

            // Guarantee forward progress.
            if self.current == previous_position && !self.is_at_end() {
                self.advance();
            }
        }

        if !self.errors.is_empty() {
            return Err(self.errors.clone());
        }

        let end_span = self.current_token().span;

        Ok(Program::new(
            items,
            Some(Self::combine_spans(start_span, end_span)),
        ))
    }

    // --------------------------------------------------
    // VARIABLE DECLARATION PARSER
    // --------------------------------------------------

    fn parse_variable_declaration(&mut self) -> Result<VariableDeclaration, ParseError> {
        let start_token = self.current_token().clone();

        let mutability = match start_token.kind {
            TokenKind::Let => {
                self.advance();
                Mutability::Immutable
            }

            TokenKind::Mut => {
                self.advance();
                Mutability::Mutable
            }

            TokenKind::Const => {
                self.advance();
                Mutability::Constant
            }

            _ => {
                return self.report_error("Expected 'let', 'mut', or 'const'");
            }
        };

        let name_token = self.expect(
            TokenKind::Identifier,
            "Expected a variable name after declaration keyword",
        )?;

        let name = name_token.lexeme.clone();

        self.skip_newlines();

        let type_annotation = if self.match_token(TokenKind::Colon) {
            self.skip_newlines();
            Some(self.parse_type_expression()?)
        } else {
            None
        };

        self.skip_newlines();

        let initializer = if self.match_token(TokenKind::Equal) {
            self.skip_newlines();
            Some(self.parse_expression()?)
        } else {
            None
        };

        if mutability == Mutability::Constant && initializer.is_none() {
            return self.report_error("A constant declaration requires an initializer");
        }

        if initializer.is_none() && type_annotation.is_none() {
            return self.report_error("A variable requires an initializer or a type annotation");
        }

        let end_span = initializer
            .as_ref()
            .map(|expression| expression.span)
            .or_else(|| type_annotation.as_ref().map(|ty| ty.span))
            .unwrap_or(name_token.span);

        Ok(VariableDeclaration {
            name,
            mutability,
            type_annotation,
            initializer,
            span: Self::combine_spans(start_token.span, end_span),
        })
    }

    // --------------------------------------------------
    // TYPE EXPRESSION PARSER
    // --------------------------------------------------

    fn parse_type_expression(&mut self) -> Result<TypeExpression, ParseError> {
        let name_token = self.expect(TokenKind::Identifier, "Expected a type name")?;

        let name = name_token.lexeme.clone();

        if self.match_token(TokenKind::Less) {
            let mut arguments = Vec::new();

            loop {
                arguments.push(self.parse_type_expression()?);

                if !self.match_token(TokenKind::Comma) {
                    break;
                }
            }

            let closing = self.expect(
                TokenKind::Greater,
                "Expected '>' after generic type arguments",
            )?;

            Ok(TypeExpression {
                kind: TypeKind::Generic { name, arguments },
                span: Self::combine_spans(name_token.span, closing.span),
            })
        } else {
            Ok(TypeExpression {
                kind: TypeKind::Named(name),
                span: name_token.span,
            })
        }
    }

    // --------------------------------------------------
    // EXPRESSION PARSER
    // --------------------------------------------------

    // --------------------------------------------------
    // EXPRESSION PARSER
    // --------------------------------------------------

    fn parse_expression(&mut self) -> Result<Expression, ParseError> {
        self.parse_precedence(1)
    }

    fn parse_precedence(&mut self, min_precedence: u8) -> Result<Expression, ParseError> {
        let mut left = self.parse_unary_expression()?;

        loop {
            let Some((precedence, operator)) = Self::binary_operator(self.current_token().kind)
            else {
                break;
            };

            if precedence < min_precedence {
                break;
            }

            self.advance();

            // Newline after a binary operator is a continuation.
            self.skip_newlines();

            let right = self.parse_precedence(precedence + 1)?;

            let span = Self::combine_spans(left.span, right.span);

            left = Expression {
                kind: ExpressionKind::Binary {
                    left: Box::new(left),
                    operator,
                    right: Box::new(right),
                },
                span,
            };
        }

        Ok(left)
    }

    fn parse_primary_expression(&mut self) -> Result<Expression, ParseError> {
        let token = self.current_token().clone();

        let kind = match token.kind {
            TokenKind::Integer => {
                self.advance();
                ExpressionKind::Literal(Literal::Integer(token.lexeme))
            }

            TokenKind::Float => {
                self.advance();
                ExpressionKind::Literal(Literal::Float(token.lexeme))
            }

            TokenKind::String => {
                self.advance();
                ExpressionKind::Literal(Literal::String(token.lexeme))
            }

            TokenKind::Character => {
                self.advance();
                ExpressionKind::Literal(Literal::Character(token.lexeme))
            }

            TokenKind::True => {
                self.advance();
                ExpressionKind::Literal(Literal::Boolean(true))
            }

            TokenKind::False => {
                self.advance();
                ExpressionKind::Literal(Literal::Boolean(false))
            }

            TokenKind::Null => {
                self.advance();
                ExpressionKind::Literal(Literal::Null)
            }

            TokenKind::Identifier => {
                self.advance();
                ExpressionKind::Identifier(token.lexeme)
            }

            // Parenthesized expression
            TokenKind::LeftParen => {
                let opening = self.advance();

                self.skip_newlines();

                let mut expression = self.parse_expression()?;

                self.skip_newlines();

                let closing =
                    self.expect(TokenKind::RightParen, "Expected ')' after expression")?;

                expression.span = Self::combine_spans(opening.span, closing.span);

                return Ok(expression);
            }

            _ => {
                return self.report_error("Expected an expression");
            }
        };

        Ok(Expression {
            kind,
            span: token.span,
        })
    }

    // --------------------------------------------------
    // ERROR HANDLING
    // --------------------------------------------------

    fn report_error<T>(&mut self, message: &str) -> Result<T, ParseError> {
        let error = ParseError {
            message: message.to_string(),
            span: self.current_token().span,
        };

        self.errors.push(error.clone());

        Err(error)
    }
}
