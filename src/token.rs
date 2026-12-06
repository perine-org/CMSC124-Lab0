use std::fmt;

// all token types recognized by the scanner and used by the parser
#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // expression symbols
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    EqualEqual,
    BangEqual,

    // literals and names
    Number,
    Name,
    Str, // "c" (used by pen and say)

    // command keywords
    Pen,
    Color,
    Line,
    Box,
    Fill,
    Tri,
    Disc,
    Say,
    Gap,
    Pad,
    Let,
    Rep,
    Row,
    Make,
    If,
    Else,
    Frame,
    Delay,

    True,
    False,

    // layout
    Newline,

    Eof,
}

// represents the literal value a token carries, if any.
#[derive(Debug, Clone)]
pub enum Literal {
    Int(i64), // whole numbers only
    Str(String),
    None, // keywords, punctuation, operators carry no literal
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Literal::Int(n) => write!(f, "{}", n),
            Literal::Str(s) => write!(f, "{}", s),
            Literal::None => write!(f, "null"),
        }
    }
}

// one token produced by the scanner, including its source location
#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,   // actual text
    pub literal: Literal, // actual value (numbers/strings)
    pub line: usize,
}

// constructor
impl Token {
    pub fn new(token_type: TokenType, lexeme: String, literal: Literal, line: usize) -> Self {
        Token {
            token_type,
            lexeme,
            literal,
            line,
        }
    }
}

// display formatting for tokens
impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Token(type={}, lexeme={}, literal={}, line={})",
            format_type(&self.token_type),
            self.lexeme,
            self.literal,
            self.line
        )
    }
}

// keeps token names consistent when tokens are printed
fn format_type(t: &TokenType) -> &'static str {
    match t {
        TokenType::LeftParen => "LEFT_PAREN",
        TokenType::RightParen => "RIGHT_PAREN",
        TokenType::LeftBrace => "LEFT_BRACE",
        TokenType::RightBrace => "RIGHT_BRACE",
        TokenType::Comma => "COMMA",
        TokenType::Plus => "PLUS",
        TokenType::Minus => "MINUS",
        TokenType::Star => "STAR",
        TokenType::Slash => "SLASH",
        TokenType::Percent => "PERCENT",
        TokenType::Less => "LESS",
        TokenType::LessEqual => "LESS_EQUAL",
        TokenType::Greater => "GREATER",
        TokenType::GreaterEqual => "GREATER_EQUAL",
        TokenType::EqualEqual => "EQUAL_EQUAL",
        TokenType::BangEqual => "BANG_EQUAL",

        TokenType::Number => "NUMBER",
        TokenType::Name => "NAME",
        TokenType::Str => "STRING",

        TokenType::Pen => "PEN",
        TokenType::Color => "COLOR",
        TokenType::Line => "LINE",
        TokenType::Box => "BOX",
        TokenType::Fill => "FILL",
        TokenType::Tri => "TRI",
        TokenType::Disc => "DISC",
        TokenType::Say => "SAY",
        TokenType::Gap => "GAP",
        TokenType::Pad => "PAD",
        TokenType::Let => "LET",
        TokenType::Rep => "REP",
        TokenType::Row => "ROW",
        TokenType::Make => "MAKE",
        TokenType::If => "IF",
        TokenType::Else => "ELSE",
        TokenType::Frame => "FRAME",
        TokenType::Delay => "DELAY",
        
        TokenType::True => "TRUE",
        TokenType::False => "FALSE",
        TokenType::Newline => "NEWLINE",
        TokenType::Eof => "EOF",
    }
}