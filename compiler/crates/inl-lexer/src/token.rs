use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,

    pub line: usize,
    pub column: usize,

    pub end_line: usize,
    pub end_column: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    // Special
    Eof,
    Newline,

    // Identifiers and literals
    Identifier,
    Integer,
    Float,
    String,
    Character,

    // Keywords
    Let,
    Mut,
    Const,
    Func,
    Return,

    If,
    Else,
    For,
    While,
    Break,
    Continue,
    Match,
    In,

    Struct,
    Class,
    Interface,
    Enum,

    Import,
    Export,
    As,

    Try,
    Catch,
    Finally,
    Throw,

    And,
    Or,
    Not,

    Async,
    Await,

    Pub,
    Private,

    True,
    False,
    Null,

    SelfValue,
    Super,

    Extends,
    Implements,
    Override,
    Abstract,
    Static,
    Final,

    // Arithmetic operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    // Assignment operators
    Equal,
    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
    PercentEqual,

    // Comparison operators
    EqualEqual,
    BangEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,

    // Logical and bitwise operators
    Bang,
    Ampersand,
    Pipe,
    Caret,
    Tilde,
    ShiftLeft,
    ShiftRight,

    // Range operators
    Range,
    RangeInclusive,

    // Other operators
    Arrow,
    FatArrow,
    Question,
    Dot,

    // Delimiters
    LeftParen,
    RightParen,

    LeftBrace,
    RightBrace,

    LeftBracket,
    RightBracket,

    Comma,
    Colon,
    Semicolon,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub lexeme: String,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, lexeme: String, span: Span) -> Self {
        Self { kind, lexeme, span }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    pub message: String,
    pub span: Span,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Lexical error at {}:{}: {}",
            self.span.line, self.span.column, self.message
        )
    }
}

impl std::error::Error for LexError {}
