use inl_lexer::{Lexer, Span, Token, TokenKind};

use crate::ast::{Program, TopLevelItem};

use crate::declaration::{
    ClassDeclaration, ClassMember, ClassMethod, ClassProperty, Declaration, EnumDeclaration,
    EnumVariant, FunctionDeclaration, FunctionParameter, InterfaceDeclaration, InterfaceMethod,
    Mutability, StructDeclaration, StructField, VariableDeclaration, Visibility,
};
use crate::statement::{Statement, StatementKind};

use crate::expression::{
    AssignmentOperator, BinaryOperator, Expression, ExpressionKind, Literal, UnaryOperator,
};

use crate::types::{TypeExpression, TypeKind};

// ============================================================
// PARSER ERROR
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

// ============================================================
// PARSER
// ============================================================

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    errors: Vec<ParseError>,
}

impl Parser {
    // ========================================================
    // INITIALIZATION
    // ========================================================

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

    // ========================================================
    // TOKEN NAVIGATION
    // ========================================================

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
            Ok(self.advance())
        } else {
            self.report_error(message)
        }
    }

    // ========================================================
    // SEPARATOR HANDLING
    // ========================================================

    fn skip_newlines(&mut self) {
        while self.match_token(TokenKind::Newline) {}
    }

    fn skip_separators(&mut self) {
        while self.match_token(TokenKind::Newline) || self.match_token(TokenKind::Semicolon) {}
    }

    // ========================================================
    // SOURCE SPANS
    // ========================================================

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

    // ========================================================
    // ERROR HANDLING
    // ========================================================

    pub fn errors(&self) -> &[ParseError] {
        &self.errors
    }

    fn report_error<T>(&mut self, message: &str) -> Result<T, ParseError> {
        let error = ParseError {
            message: message.to_string(),
            span: self.current_token().span,
        };

        self.errors.push(error.clone());

        Err(error)
    }

    // ========================================================
    // PROGRAM PARSER
    // ========================================================

    pub fn parse(&mut self) -> Result<Program, Vec<ParseError>> {
        let start_span = self.current_token().span;

        let mut items = Vec::new();

        self.skip_separators();

        while !self.is_at_end() {
            let previous_position = self.current;

            let parsed_item = if self.check(TokenKind::Class)
                || self.check(TokenKind::Abstract)
                || self.check(TokenKind::Final)
            {
                self.parse_class_declaration()
                    .map(|item| TopLevelItem::Declaration(Declaration::Class(Box::new(item))))
            } else if self.check(TokenKind::Interface) {
                self.parse_interface_declaration()
                    .map(|item| TopLevelItem::Declaration(Declaration::Interface(Box::new(item))))
            } else if self.check(TokenKind::Func) || self.check(TokenKind::Pub) {
                self.parse_function_declaration().map(|function| {
                    TopLevelItem::Declaration(Declaration::Function(Box::new(function)))
                })
            } else if self.check(TokenKind::Struct) {
                self.parse_struct_declaration()
                    .map(|item| TopLevelItem::Declaration(Declaration::Struct(Box::new(item))))
            } else if self.check(TokenKind::Enum) {
                self.parse_enum_declaration()
                    .map(|item| TopLevelItem::Declaration(Declaration::Enum(Box::new(item))))
            } else {
                self.parse_variable_declaration().map(|variable| {
                    TopLevelItem::Declaration(Declaration::Variable(Box::new(variable)))
                })
            };

            match parsed_item {
                Ok(item) => items.push(item),
                Err(_) => {
                    while !self.is_at_end()
                        && !self.check(TokenKind::Newline)
                        && !self.check(TokenKind::Semicolon)
                    {
                        self.advance();
                    }
                }
            }

            self.skip_separators();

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

    // ========================================================
    // VARIABLE DECLARATION PARSER
    // ========================================================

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

    // ========================================================
    // FUNCTION DECLARATIONS
    // ========================================================

    fn parse_function_declaration(&mut self) -> Result<FunctionDeclaration, ParseError> {
        // `pub` is accepted syntactically. Visibility metadata will be added
        // to the AST in a later language-design batch.
        let start = if self.match_token(TokenKind::Pub) {
            self.tokens[self.current - 1].span
        } else {
            self.current_token().span
        };

        self.expect(TokenKind::Func, "Expected 'func' after visibility modifier")?;
        let name = self.expect(TokenKind::Identifier, "Expected a function name")?;
        self.expect(TokenKind::LeftParen, "Expected '(' after function name")?;
        self.skip_newlines();

        let mut parameters = Vec::new();
        if !self.check(TokenKind::RightParen) {
            loop {
                let parameter_name =
                    self.expect(TokenKind::Identifier, "Expected a parameter name")?;
                self.expect(TokenKind::Colon, "Expected ':' after parameter name")?;
                self.skip_newlines();
                let parameter_type = self.parse_type_expression()?;
                let span = Self::combine_spans(parameter_name.span, parameter_type.span);
                parameters.push(FunctionParameter {
                    name: parameter_name.lexeme,
                    parameter_type,
                    span,
                });
                self.skip_newlines();
                if !self.match_token(TokenKind::Comma) {
                    break;
                }
                self.skip_newlines();
                if self.check(TokenKind::RightParen) {
                    break;
                }
            }
        }

        self.expect(
            TokenKind::RightParen,
            "Expected ')' after function parameters",
        )?;
        self.skip_newlines();

        let return_type = if self.match_token(TokenKind::Arrow) {
            self.skip_newlines();
            Some(self.parse_type_expression()?)
        } else {
            None
        };

        self.skip_newlines();
        let body = self.parse_block_statement()?;
        let span = Self::combine_spans(start, body.span);

        Ok(FunctionDeclaration {
            name: name.lexeme,
            parameters,
            return_type,
            body,
            span,
        })
    }

    // ========================================================
    // STATEMENTS AND BLOCKS
    // ========================================================

    fn parse_block_statement(&mut self) -> Result<Statement, ParseError> {
        let opening = self.expect(TokenKind::LeftBrace, "Expected '{' to start block")?;
        let mut statements = Vec::new();
        self.skip_separators();

        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            let previous = self.current;
            match self.parse_statement() {
                Ok(statement) => statements.push(statement),
                Err(_) => {
                    while !self.is_at_end()
                        && !self.check(TokenKind::Newline)
                        && !self.check(TokenKind::Semicolon)
                        && !self.check(TokenKind::RightBrace)
                    {
                        self.advance();
                    }
                }
            }
            self.skip_separators();
            if self.current == previous && !self.is_at_end() {
                self.advance();
            }
        }

        let closing = self.expect(TokenKind::RightBrace, "Expected '}' to close block")?;
        Ok(Statement {
            kind: StatementKind::Block { statements },
            span: Self::combine_spans(opening.span, closing.span),
        })
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        match self.current_token().kind {
            TokenKind::LeftBrace => self.parse_block_statement(),
            TokenKind::Let | TokenKind::Mut | TokenKind::Const => {
                let variable = self.parse_variable_declaration()?;
                let span = variable.span;
                Ok(Statement {
                    kind: StatementKind::Variable(variable),
                    span,
                })
            }
            TokenKind::Return => {
                let start = self.advance();
                let value = if self.check(TokenKind::Newline)
                    || self.check(TokenKind::Semicolon)
                    || self.check(TokenKind::RightBrace)
                    || self.is_at_end()
                {
                    None
                } else {
                    Some(self.parse_expression()?)
                };
                let end = value.as_ref().map(|expr| expr.span).unwrap_or(start.span);
                Ok(Statement {
                    kind: StatementKind::Return(value),
                    span: Self::combine_spans(start.span, end),
                })
            }
            TokenKind::If => self.parse_if_statement(),
            TokenKind::While => self.parse_while_statement(),
            TokenKind::For => self.parse_for_statement(),
            TokenKind::Break => {
                let token = self.advance();
                Ok(Statement {
                    kind: StatementKind::Break,
                    span: token.span,
                })
            }
            TokenKind::Continue => {
                let token = self.advance();
                Ok(Statement {
                    kind: StatementKind::Continue,
                    span: token.span,
                })
            }
            TokenKind::Throw => {
                let start = self.advance();
                self.skip_newlines();
                let expression = self.parse_expression()?;
                Ok(Statement {
                    span: Self::combine_spans(start.span, expression.span),
                    kind: StatementKind::Throw(expression),
                })
            }
            _ => {
                let expression = self.parse_expression()?;
                let span = expression.span;
                Ok(Statement {
                    kind: StatementKind::Expression(expression),
                    span,
                })
            }
        }
    }

    fn parse_if_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.advance();
        self.skip_newlines();
        let condition = self.parse_expression()?;
        self.skip_newlines();
        let then_branch = Box::new(self.parse_block_statement()?);
        self.skip_newlines();
        let else_branch = if self.match_token(TokenKind::Else) {
            self.skip_newlines();
            if self.check(TokenKind::If) {
                Some(Box::new(self.parse_if_statement()?))
            } else {
                Some(Box::new(self.parse_block_statement()?))
            }
        } else {
            None
        };
        let end = else_branch
            .as_ref()
            .map(|s| s.span)
            .unwrap_or(then_branch.span);
        Ok(Statement {
            kind: StatementKind::If {
                condition,
                then_branch,
                else_branch,
            },
            span: Self::combine_spans(start.span, end),
        })
    }

    fn parse_while_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.advance();
        self.skip_newlines();
        let condition = self.parse_expression()?;
        self.skip_newlines();
        let body = Box::new(self.parse_block_statement()?);
        Ok(Statement {
            span: Self::combine_spans(start.span, body.span),
            kind: StatementKind::While { condition, body },
        })
    }

    fn parse_for_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.advance();
        self.skip_newlines();
        let variable = self.expect(TokenKind::Identifier, "Expected loop variable after 'for'")?;
        self.expect(TokenKind::In, "Expected 'in' after loop variable")?;
        self.skip_newlines();
        let iterable = self.parse_expression()?;
        self.skip_newlines();
        let body = Box::new(self.parse_block_statement()?);
        Ok(Statement {
            span: Self::combine_spans(start.span, body.span),
            kind: StatementKind::For {
                variable: variable.lexeme,
                iterable,
                body,
            },
        })
    }

    // ========================================================
    // CLASS AND INTERFACE DECLARATIONS
    // ========================================================

    fn parse_name_list(&mut self, context: &str) -> Result<Vec<String>, ParseError> {
        let mut names = Vec::new();
        loop {
            let name = self.expect(TokenKind::Identifier, context)?;
            if names.iter().any(|existing| existing == &name.lexeme) {
                return self.report_error("Duplicate type name in inheritance list");
            }
            names.push(name.lexeme);
            if !self.match_token(TokenKind::Comma) {
                break;
            }
            self.skip_newlines();
        }
        Ok(names)
    }

    fn parse_parameter_list(&mut self) -> Result<Vec<FunctionParameter>, ParseError> {
        self.expect(TokenKind::LeftParen, "Expected '(' before parameters")?;
        self.skip_newlines();
        let mut parameters = Vec::new();
        let mut names = std::collections::HashSet::new();
        if !self.check(TokenKind::RightParen) {
            loop {
                let name = self.expect(TokenKind::Identifier, "Expected a parameter name")?;
                if !names.insert(name.lexeme.clone()) {
                    return self.report_error("Duplicate function parameter name");
                }
                self.expect(TokenKind::Colon, "Expected ':' after parameter name")?;
                self.skip_newlines();
                let ty = self.parse_type_expression()?;
                let span = Self::combine_spans(name.span, ty.span);
                parameters.push(FunctionParameter {
                    name: name.lexeme,
                    parameter_type: ty,
                    span,
                });
                self.skip_newlines();
                if !self.match_token(TokenKind::Comma) {
                    break;
                }
                self.skip_newlines();
                if self.check(TokenKind::RightParen) {
                    break;
                }
            }
        }
        self.expect(TokenKind::RightParen, "Expected ')' after parameters")?;
        Ok(parameters)
    }

    fn parse_optional_return_type(&mut self) -> Result<Option<TypeExpression>, ParseError> {
        self.skip_newlines();
        if self.match_token(TokenKind::Arrow) {
            self.skip_newlines();
            Ok(Some(self.parse_type_expression()?))
        } else {
            Ok(None)
        }
    }

    fn parse_class_declaration(&mut self) -> Result<ClassDeclaration, ParseError> {
        let declaration_start = self.current_token().span;
        let mut class_abstract = self.match_token(TokenKind::Abstract);
        let class_final = self.match_token(TokenKind::Final);
        self.expect(TokenKind::Class, "Expected 'class' after class modifier")?;
        let name = self.expect(TokenKind::Identifier, "Expected a class name")?;
        self.skip_newlines();
        let superclass = if self.match_token(TokenKind::Extends) {
            self.skip_newlines();
            Some(
                self.expect(TokenKind::Identifier, "Expected a superclass name")?
                    .lexeme,
            )
        } else {
            None
        };
        self.skip_newlines();
        let interfaces = if self.match_token(TokenKind::Implements) {
            self.skip_newlines();
            self.parse_name_list("Expected an interface name after 'implements'")?
        } else {
            Vec::new()
        };
        self.skip_newlines();
        self.expect(TokenKind::LeftBrace, "Expected '{' after class header")?;
        self.skip_separators();
        let mut members = Vec::new();
        let mut member_names = std::collections::HashSet::new();
        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            let member_start = self.current_token().span;
            let mut visibility = Visibility::Internal;
            let mut is_static = false;
            let mut is_final = false;
            let mut is_abstract = false;
            let mut is_override = false;
            loop {
                if self.match_token(TokenKind::Pub) {
                    visibility = Visibility::Public;
                } else if self.match_token(TokenKind::Private) {
                    visibility = Visibility::Private;
                } else if self.match_token(TokenKind::Static) {
                    is_static = true;
                } else if self.match_token(TokenKind::Final) {
                    is_final = true;
                } else if self.match_token(TokenKind::Abstract) {
                    is_abstract = true;
                    class_abstract = true;
                } else if self.match_token(TokenKind::Override) {
                    is_override = true;
                } else {
                    break;
                }
            }
            if self.match_token(TokenKind::Func) {
                let method_name = self.expect(TokenKind::Identifier, "Expected a method name")?;
                if !member_names.insert(method_name.lexeme.clone()) {
                    return self.report_error("Duplicate class member name");
                }
                let parameters = self.parse_parameter_list()?;
                let return_type = self.parse_optional_return_type()?;
                self.skip_newlines();
                let body = if is_abstract {
                    if self.match_token(TokenKind::Semicolon)
                        || self.check(TokenKind::RightBrace)
                        || self.check(TokenKind::Func)
                        || self.check(TokenKind::Pub)
                        || self.check(TokenKind::Private)
                        || self.check(TokenKind::Static)
                        || self.check(TokenKind::Final)
                        || self.check(TokenKind::Abstract)
                        || self.check(TokenKind::Override)
                        || self.check(TokenKind::Identifier)
                    {
                        None
                    } else {
                        return self.report_error("Abstract methods cannot have a body");
                    }
                } else {
                    Some(self.parse_block_statement()?)
                };
                if !is_abstract && body.is_none() {
                    return self.report_error("Concrete methods require a body");
                }
                let end_span = body.as_ref().map(|b| b.span).unwrap_or(method_name.span);
                let function = FunctionDeclaration {
                    name: method_name.lexeme,
                    parameters,
                    return_type,
                    body: body.unwrap_or_else(|| Statement {
                        kind: StatementKind::Block {
                            statements: Vec::new(),
                        },
                        span: method_name.span,
                    }),
                    span: Self::combine_spans(member_start, end_span),
                };
                members.push(ClassMember::Method(Box::new(ClassMethod {
                    span: function.span,
                    function,
                    visibility,
                    is_static,
                    is_abstract,
                    is_override,
                })));
            } else {
                if is_abstract || is_override {
                    return self.report_error("'abstract' and 'override' can only modify methods");
                }
                let property = self.expect(
                    TokenKind::Identifier,
                    "Expected a property or method declaration",
                )?;
                if !member_names.insert(property.lexeme.clone()) {
                    return self.report_error("Duplicate class member name");
                }
                self.expect(TokenKind::Colon, "Expected ':' after property name")?;
                self.skip_newlines();
                let property_type = self.parse_type_expression()?;
                self.skip_newlines();
                let initializer = if self.match_token(TokenKind::Equal) {
                    self.skip_newlines();
                    Some(self.parse_expression()?)
                } else {
                    None
                };
                let end_span = initializer
                    .as_ref()
                    .map(|e| e.span)
                    .unwrap_or(property_type.span);
                members.push(ClassMember::Property(Box::new(ClassProperty {
                    name: property.lexeme,
                    property_type,
                    initializer,
                    visibility,
                    is_static,
                    is_final,
                    span: Self::combine_spans(member_start, end_span),
                })));
            }
            self.skip_separators();
        }
        let closing = self.expect(TokenKind::RightBrace, "Expected '}' after class body")?;
        Ok(ClassDeclaration {
            name: name.lexeme,
            superclass,
            interfaces,
            members,
            is_abstract: class_abstract,
            is_final: class_final,
            span: Self::combine_spans(declaration_start, closing.span),
        })
    }

    fn parse_interface_declaration(&mut self) -> Result<InterfaceDeclaration, ParseError> {
        let start = self.expect(TokenKind::Interface, "Expected 'interface'")?;
        let name = self.expect(TokenKind::Identifier, "Expected an interface name")?;
        self.skip_newlines();
        let parents = if self.match_token(TokenKind::Extends) {
            self.skip_newlines();
            self.parse_name_list("Expected a parent interface name")?
        } else {
            Vec::new()
        };
        self.skip_newlines();
        self.expect(TokenKind::LeftBrace, "Expected '{' after interface header")?;
        self.skip_separators();
        let mut methods = Vec::new();
        let mut method_names = std::collections::HashSet::new();
        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            let method_start = self.current_token().span;
            self.match_token(TokenKind::Pub);
            self.expect(
                TokenKind::Func,
                "Interface bodies may contain function signatures",
            )?;
            let method_name =
                self.expect(TokenKind::Identifier, "Expected an interface method name")?;
            if !method_names.insert(method_name.lexeme.clone()) {
                return self.report_error("Duplicate interface method name");
            }
            let parameters = self.parse_parameter_list()?;
            let return_type = self.parse_optional_return_type()?;

            // Consume newline and semicolon separators between interface methods.
            self.skip_separators();

            if !self.check(TokenKind::Func)
                && !self.check(TokenKind::Pub)
                && !self.check(TokenKind::RightBrace)
            {
                return self.report_error(
                    "Interface methods declare signatures and cannot contain bodies",
                );
            }
            let end_span = return_type
                .as_ref()
                .map(|t| t.span)
                .or_else(|| parameters.last().map(|p| p.span))
                .unwrap_or(method_name.span);
            methods.push(InterfaceMethod {
                name: method_name.lexeme,
                parameters,
                return_type,
                span: Self::combine_spans(method_start, end_span),
            });
            self.skip_separators();
        }
        let closing = self.expect(TokenKind::RightBrace, "Expected '}' after interface body")?;
        Ok(InterfaceDeclaration {
            name: name.lexeme,
            parents,
            methods,
            span: Self::combine_spans(start.span, closing.span),
        })
    }

    // ========================================================
    // STRUCT AND ENUM DECLARATIONS
    // ========================================================

    fn parse_struct_declaration(&mut self) -> Result<StructDeclaration, ParseError> {
        let start = self.expect(TokenKind::Struct, "Expected 'struct'")?;
        let name = self.expect(TokenKind::Identifier, "Expected a struct name")?;
        self.skip_newlines();
        self.expect(TokenKind::LeftBrace, "Expected '{' after struct name")?;
        self.skip_separators();

        let mut fields = Vec::new();
        let mut names = std::collections::HashSet::new();
        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            let field_name = self.expect(TokenKind::Identifier, "Expected a struct field name")?;
            if !names.insert(field_name.lexeme.clone()) {
                return self.report_error("Duplicate struct field name");
            }
            self.expect(TokenKind::Colon, "Expected ':' after struct field name")?;
            self.skip_newlines();
            let field_type = self.parse_type_expression()?;
            let span = Self::combine_spans(field_name.span, field_type.span);
            fields.push(StructField {
                name: field_name.lexeme,
                field_type,
                span,
            });

            if self.match_token(TokenKind::Comma)
                || self.check(TokenKind::Newline)
                || self.check(TokenKind::Semicolon)
            {
                self.skip_separators();
            } else if !self.check(TokenKind::RightBrace) {
                return self.report_error("Expected ',', newline, or '}' after struct field");
            }
        }
        let closing = self.expect(TokenKind::RightBrace, "Expected '}' after struct fields")?;
        Ok(StructDeclaration {
            name: name.lexeme,
            fields,
            span: Self::combine_spans(start.span, closing.span),
        })
    }

    fn parse_enum_declaration(&mut self) -> Result<EnumDeclaration, ParseError> {
        let start = self.expect(TokenKind::Enum, "Expected 'enum'")?;
        let name = self.expect(TokenKind::Identifier, "Expected an enum name")?;
        self.skip_newlines();
        self.expect(TokenKind::LeftBrace, "Expected '{' after enum name")?;
        self.skip_separators();

        let mut variants = Vec::new();
        let mut names = std::collections::HashSet::new();
        while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
            let variant_name =
                self.expect(TokenKind::Identifier, "Expected an enum variant name")?;
            if !names.insert(variant_name.lexeme.clone()) {
                return self.report_error("Duplicate enum variant name");
            }
            let mut associated_types = Vec::new();
            let mut end_span = variant_name.span;
            if self.match_token(TokenKind::LeftParen) {
                self.skip_newlines();
                if !self.check(TokenKind::RightParen) {
                    loop {
                        associated_types.push(self.parse_type_expression()?);
                        self.skip_newlines();
                        if !self.match_token(TokenKind::Comma) {
                            break;
                        }
                        self.skip_newlines();
                    }
                }
                let closing = self.expect(
                    TokenKind::RightParen,
                    "Expected ')' after enum variant types",
                )?;
                end_span = closing.span;
            }
            variants.push(EnumVariant {
                name: variant_name.lexeme,
                associated_types,
                span: Self::combine_spans(variant_name.span, end_span),
            });
            if self.match_token(TokenKind::Comma)
                || self.check(TokenKind::Newline)
                || self.check(TokenKind::Semicolon)
            {
                self.skip_separators();
            } else if !self.check(TokenKind::RightBrace) {
                return self.report_error("Expected ',', newline, or '}' after enum variant");
            }
        }
        let closing = self.expect(TokenKind::RightBrace, "Expected '}' after enum variants")?;
        Ok(EnumDeclaration {
            name: name.lexeme,
            variants,
            span: Self::combine_spans(start.span, closing.span),
        })
    }

    // ========================================================
    // TYPE EXPRESSION PARSER
    // ========================================================

    fn parse_type_expression(&mut self) -> Result<TypeExpression, ParseError> {
        let name_token = self.expect(TokenKind::Identifier, "Expected a type name")?;

        let name = name_token.lexeme.clone();

        if self.match_token(TokenKind::Less) {
            let mut arguments = Vec::new();

            loop {
                self.skip_newlines();

                arguments.push(self.parse_type_expression()?);

                self.skip_newlines();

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

    // ========================================================
    // EXPRESSION ENTRY POINT
    // ========================================================

    fn parse_expression(&mut self) -> Result<Expression, ParseError> {
        self.parse_assignment()
    }

    // ========================================================
    // ASSIGNMENT EXPRESSION
    // ========================================================

    fn parse_assignment(&mut self) -> Result<Expression, ParseError> {
        let target = self.parse_precedence(1)?;

        let operator = match self.current_token().kind {
            TokenKind::Equal => Some(AssignmentOperator::Assign),
            TokenKind::PlusEqual => Some(AssignmentOperator::AddAssign),
            TokenKind::MinusEqual => Some(AssignmentOperator::SubtractAssign),
            TokenKind::StarEqual => Some(AssignmentOperator::MultiplyAssign),
            TokenKind::SlashEqual => Some(AssignmentOperator::DivideAssign),
            TokenKind::PercentEqual => Some(AssignmentOperator::RemainderAssign),
            _ => None,
        };

        let Some(operator) = operator else {
            return Ok(target);
        };

        if !Self::is_assignable(&target) {
            return self.report_error("Invalid assignment target");
        }

        self.advance();
        self.skip_newlines();

        let value = self.parse_assignment()?;

        let span = Self::combine_spans(target.span, value.span);

        Ok(Expression {
            kind: ExpressionKind::Assignment {
                target: Box::new(target),
                operator,
                value: Box::new(value),
            },
            span,
        })
    }

    fn is_assignable(expression: &Expression) -> bool {
        matches!(
            &expression.kind,
            ExpressionKind::Identifier(_)
                | ExpressionKind::MemberAccess { .. }
                | ExpressionKind::Index { .. }
        )
    }

    // ========================================================
    // BINARY EXPRESSION PARSER
    // ========================================================

    fn parse_precedence(&mut self, min_precedence: u8) -> Result<Expression, ParseError> {
        let mut left = self.parse_unary_expression()?;
        let mut last_non_associative_precedence: Option<u8> = None;

        while let Some((precedence, operator)) = Self::binary_operator(self.current_token().kind) {
            if precedence < min_precedence {
                break;
            }

            if Self::is_non_associative_operator(self.current_token().kind) {
                if last_non_associative_precedence == Some(precedence) {
                    return self.report_error(
                        "Range, comparison, and equality operators cannot be chained",
                    );
                }
                last_non_associative_precedence = Some(precedence);
            } else {
                last_non_associative_precedence = None;
            }

            self.advance();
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

    fn is_non_associative_operator(kind: TokenKind) -> bool {
        matches!(
            kind,
            TokenKind::Range
                | TokenKind::RangeInclusive
                | TokenKind::Less
                | TokenKind::Greater
                | TokenKind::LessEqual
                | TokenKind::GreaterEqual
                | TokenKind::EqualEqual
                | TokenKind::BangEqual
        )
    }

    // BINARY OPERATOR PRECEDENCE
    // ========================================================

    fn binary_operator(kind: TokenKind) -> Option<(u8, BinaryOperator)> {
        use BinaryOperator::*;
        let result = match kind {
            TokenKind::Star => (10, Multiply),
            TokenKind::Slash => (10, Divide),
            TokenKind::Percent => (10, Remainder),
            TokenKind::Plus => (9, Add),
            TokenKind::Minus => (9, Subtract),
            TokenKind::Range => (8, Range),
            TokenKind::RangeInclusive => (8, RangeInclusive),
            TokenKind::ShiftLeft => (7, ShiftLeft),
            TokenKind::ShiftRight => (7, ShiftRight),
            TokenKind::Less => (6, Less),
            TokenKind::Greater => (6, Greater),
            TokenKind::LessEqual => (6, LessEqual),
            TokenKind::GreaterEqual => (6, GreaterEqual),
            TokenKind::EqualEqual => (5, Equal),
            TokenKind::BangEqual => (5, NotEqual),
            TokenKind::Ampersand => (4, BitwiseAnd),
            TokenKind::Caret => (3, BitwiseXor),
            TokenKind::Pipe => (2, BitwiseOr),
            TokenKind::And => (1, And),
            TokenKind::Or => (0, Or),
            _ => return None,
        };
        Some(result)
    }

    // UNARY EXPRESSION
    // ========================================================

    fn parse_unary_expression(&mut self) -> Result<Expression, ParseError> {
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

        self.parse_postfix_expression()
    }

    // ========================================================
    // POSTFIX EXPRESSION PARSER
    // ========================================================

    fn parse_postfix_expression(&mut self) -> Result<Expression, ParseError> {
        let mut expression = self.parse_primary_expression()?;

        loop {
            match self.current_token().kind {
                // Function call: calculate(10, 20)
                TokenKind::LeftParen => {
                    self.advance();

                    self.skip_newlines();

                    let mut arguments = Vec::new();

                    if !self.check(TokenKind::RightParen) {
                        loop {
                            arguments.push(self.parse_expression()?);

                            self.skip_newlines();

                            if !self.match_token(TokenKind::Comma) {
                                break;
                            }

                            self.skip_newlines();

                            // Allow a trailing comma.
                            if self.check(TokenKind::RightParen) {
                                break;
                            }
                        }
                    }

                    let closing = self.expect(
                        TokenKind::RightParen,
                        "Expected ')' after function arguments",
                    )?;

                    let span = Self::combine_spans(expression.span, closing.span);

                    expression = Expression {
                        kind: ExpressionKind::Call {
                            callee: Box::new(expression),
                            arguments,
                        },
                        span,
                    };
                }

                // Member access: student.name
                TokenKind::Dot => {
                    self.advance();

                    let member =
                        self.expect(TokenKind::Identifier, "Expected a member name after '.'")?;

                    let span = Self::combine_spans(expression.span, member.span);

                    expression = Expression {
                        kind: ExpressionKind::MemberAccess {
                            object: Box::new(expression),
                            member: member.lexeme,
                        },
                        span,
                    };
                }

                // Indexing: numbers[0]
                TokenKind::LeftBracket => {
                    self.advance();

                    self.skip_newlines();

                    let index = self.parse_expression()?;

                    self.skip_newlines();

                    let closing = self.expect(
                        TokenKind::RightBracket,
                        "Expected ']' after index expression",
                    )?;

                    let span = Self::combine_spans(expression.span, closing.span);

                    expression = Expression {
                        kind: ExpressionKind::Index {
                            object: Box::new(expression),
                            index: Box::new(index),
                        },
                        span,
                    };
                }

                // Error propagation: result?
                TokenKind::Question => {
                    let question = self.advance();
                    let span = Self::combine_spans(expression.span, question.span);
                    expression = Expression {
                        kind: ExpressionKind::Propagation(Box::new(expression)),
                        span,
                    };
                }

                // Struct initialization: Student { name: "...", age: 20 }
                TokenKind::LeftBrace
                    if matches!(&expression.kind, ExpressionKind::Identifier(_)) =>
                {
                    let opening = self.advance();
                    self.skip_separators();
                    let struct_name = match &expression.kind {
                        ExpressionKind::Identifier(name) => name.clone(),
                        _ => unreachable!(),
                    };
                    let mut fields = Vec::new();
                    let mut field_names = std::collections::HashSet::new();
                    while !self.check(TokenKind::RightBrace) && !self.is_at_end() {
                        let field = self.expect(
                            TokenKind::Identifier,
                            "Expected a field name in struct initializer",
                        )?;
                        if !field_names.insert(field.lexeme.clone()) {
                            return self.report_error("Duplicate field in struct initializer");
                        }
                        self.expect(
                            TokenKind::Colon,
                            "Expected ':' after struct initializer field",
                        )?;
                        self.skip_newlines();
                        let value = self.parse_expression()?;
                        fields.push((field.lexeme, value));
                        if self.match_token(TokenKind::Comma)
                            || self.check(TokenKind::Newline)
                            || self.check(TokenKind::Semicolon)
                        {
                            self.skip_separators();
                        } else if !self.check(TokenKind::RightBrace) {
                            return self.report_error(
                                "Expected ',', newline, or '}' after struct initializer field",
                            );
                        }
                    }
                    let closing = self.expect(
                        TokenKind::RightBrace,
                        "Expected '}' after struct initializer",
                    )?;
                    expression = Expression {
                        kind: ExpressionKind::StructInitializer {
                            name: struct_name,
                            fields,
                        },
                        span: Self::combine_spans(expression.span, closing.span),
                    };
                    let _ = opening;
                }

                _ => break,
            }
        }

        Ok(expression)
    }

    // Decode the source spelling of a quoted string into its runtime value.
    // The lexer intentionally preserves the original lexeme for diagnostics.
    fn decode_quoted_literal(lexeme: &str) -> String {
        let body = lexeme
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .unwrap_or(lexeme);
        let mut output = String::with_capacity(body.len());
        let mut chars = body.chars();
        while let Some(ch) = chars.next() {
            if ch != '\\' {
                output.push(ch);
                continue;
            }
            match chars.next() {
                Some('n') => output.push('\n'),
                Some('r') => output.push('\r'),
                Some('t') => output.push('\t'),
                Some('0') => output.push('\0'),
                Some('\\') => output.push('\\'),
                Some('"') => output.push('"'),
                Some('\'') => output.push('\''),
                Some(other) => {
                    output.push('\\');
                    output.push(other);
                }
                None => output.push('\\'),
            }
        }
        output
    }

    // ========================================================
    // PRIMARY EXPRESSION
    // ========================================================

    fn parse_primary_expression(&mut self) -> Result<Expression, ParseError> {
        let token = self.current_token().clone();

        match token.kind {
            TokenKind::Integer => {
                self.advance();

                Ok(Expression {
                    kind: ExpressionKind::Literal(Literal::Integer(token.lexeme)),
                    span: token.span,
                })
            }

            TokenKind::Float => {
                self.advance();

                Ok(Expression {
                    kind: ExpressionKind::Literal(Literal::Float(token.lexeme)),
                    span: token.span,
                })
            }

            TokenKind::String => {
                self.advance();

                Ok(Expression {
                    kind: ExpressionKind::Literal(Literal::String(Self::decode_quoted_literal(
                        &token.lexeme,
                    ))),
                    span: token.span,
                })
            }

            TokenKind::Character => {
                self.advance();

                Ok(Expression {
                    kind: ExpressionKind::Literal(Literal::Character(token.lexeme)),
                    span: token.span,
                })
            }

            TokenKind::True => {
                self.advance();

                Ok(Expression {
                    kind: ExpressionKind::Literal(Literal::Boolean(true)),
                    span: token.span,
                })
            }

            TokenKind::False => {
                self.advance();

                Ok(Expression {
                    kind: ExpressionKind::Literal(Literal::Boolean(false)),
                    span: token.span,
                })
            }

            TokenKind::Null => {
                self.advance();

                Ok(Expression {
                    kind: ExpressionKind::Literal(Literal::Null),
                    span: token.span,
                })
            }

            TokenKind::Identifier => {
                self.advance();

                Ok(Expression {
                    kind: ExpressionKind::Identifier(token.lexeme),
                    span: token.span,
                })
            }

            // Grouped expressions and tuple literals.
            TokenKind::LeftParen => {
                let opening = self.advance();
                self.skip_newlines();

                if self.check(TokenKind::RightParen) {
                    let closing = self.advance();
                    return Ok(Expression {
                        kind: ExpressionKind::Tuple(Vec::new()),
                        span: Self::combine_spans(opening.span, closing.span),
                    });
                }

                let first = self.parse_expression()?;
                self.skip_newlines();
                if self.match_token(TokenKind::Comma) {
                    let mut elements = vec![first];
                    self.skip_newlines();
                    while !self.check(TokenKind::RightParen) {
                        elements.push(self.parse_expression()?);
                        self.skip_newlines();
                        if !self.match_token(TokenKind::Comma) {
                            break;
                        }
                        self.skip_newlines();
                    }
                    let closing =
                        self.expect(TokenKind::RightParen, "Expected ')' after tuple elements")?;
                    return Ok(Expression {
                        kind: ExpressionKind::Tuple(elements),
                        span: Self::combine_spans(opening.span, closing.span),
                    });
                }

                let closing =
                    self.expect(TokenKind::RightParen, "Expected ')' after expression")?;
                let mut expression = first;
                expression.span = Self::combine_spans(opening.span, closing.span);
                Ok(expression)
            }

            // Array literals.
            TokenKind::LeftBracket => {
                let opening = self.advance();

                self.skip_newlines();

                let mut elements = Vec::new();

                if !self.check(TokenKind::RightBracket) {
                    loop {
                        elements.push(self.parse_expression()?);

                        self.skip_newlines();

                        if !self.match_token(TokenKind::Comma) {
                            break;
                        }

                        self.skip_newlines();

                        // Allow a trailing comma.
                        if self.check(TokenKind::RightBracket) {
                            break;
                        }
                    }
                }

                let closing =
                    self.expect(TokenKind::RightBracket, "Expected ']' after array elements")?;

                Ok(Expression {
                    kind: ExpressionKind::Array(elements),
                    span: Self::combine_spans(opening.span, closing.span),
                })
            }

            _ => self.report_error("Expected an expression"),
        }
    }
}
