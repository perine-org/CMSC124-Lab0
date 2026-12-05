use std::fmt;

// all token types recognized by the scanner and used by the parser
#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Plus,
    Minus,
    Divide,
    Multiply,
    Modulo,
    Comma,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Assign,
    Equal,
    NotEqual,
    And,
    Or,
    Not,

    Number,
    Identifier,
    Str,

    Make,
    Give,
    If,
    Else,
    While,
    Rep,
    Say,

    True,
    False,
    Nil,

    Newline
    Eof,
}

// represents the literal value a token carries, if any.
#[derive(Debug, Clone)]
pub enum Literal {
    Number(f64),
    Str(String),
    Bool(bool),
    None, // keywords, punctuation, operators carry no literal
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Literal::Number(n) => {
                if n.fract() == 0.0 && n.is_finite() {
                    write!(f, "{:.1}", n)
                } else {
                    write!(f, "{}", n)
                }
            }
            Literal::Str(s) => write!(f, "{}", s),
            Literal::Bool(b) => write!(f, "{}", b),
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
        TokenType::Plus => "PLUS",
        TokenType::Minus => "MINUS",
        TokenType::Divide => "DIVIDE",
        TokenType::Multiply => "MULTIPLY",
        TokenType::Modulo => "MODULO",
        TokenType::Comma => "COMMA",
        TokenType::Less => "LESS",
        TokenType::LessEqual => "LESS_EQUAL",
        TokenType::Greater => "GREATER",
        TokenType::GreaterEqual => "GREATER_EQUAL",
        TokenType::Assign => "ASSIGN",
        TokenType::Equal => "EQUAL",
        TokenType::NotEqual => "NOT_EQUAL",
        TokenType::And => "AND",
        TokenType::Or => "OR",
        TokenType::Not => "NOT",
        TokenType::Number => "NUMBER",
        TokenType::Identifier => "IDENTIFIER",
        TokenType::Str => "STRING",
        TokenType::Make => "MAKE",
        TokenType::Give => "GIVE",
        TokenType::If => "IF",
        TokenType::Else => "ELSE",
        TokenType::While => "WHILE",
        TokenType::Rep => "REP",
        TokenType::Say => "SAY",
        TokenType::True => "TRUE",
        TokenType::False => "FALSE",
        TokenType::Nil => "NIL",
        TokenType::Eof => "EOF",
    }
}
