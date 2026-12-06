use crate::token::{Literal, Token};
use std::fmt;

// each variant represents a different kind of expression the parser can build
#[derive(Debug, Clone)]
pub enum Expr {
    Literal(Literal),

    Bool(bool),

    Nil,

    Grouping {
        expression: Box<Expr>,
    },

    // keeps both sides and the operator so the interpreter can evaluate the expression later
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },

    // unary prefix operators ("not x" and "-x")
    Unary {
        operator: Token,
        right: Box<Expr>,
    },
}

// keeps AST output in a readable form for parse mode and debugging
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // whole numbers print without a decimal point: 1 -> 1
            Expr::Literal(lit) => write!(f, "{}", lit),
            Expr::Bool(b) => write!(f, "{}", b),
            Expr::Nil => write!(f, "nil"),
            Expr::Grouping { expression } => write!(f, "(group {})", expression),
            Expr::Binary { left, operator, right } => {
                write!(f, "({} {} {})", operator.lexeme, left, right)
            }
            Expr::Unary { operator, right } => {
                write!(f, "({} {})", operator.lexeme, right)
            }
        }
    }
}
