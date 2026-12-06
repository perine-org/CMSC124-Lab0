use crate::token::{Literal, Token};
use std::fmt;

// root of the tree: one node that owns every top-level statement
#[derive(Debug, Clone)]
pub struct Program {
    pub statements: Vec<Stmt>,
}

// each variant represents a different kind of expression the parser can build
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Expr {
    Literal(Literal),

    Bool(bool),

    Nil,

    // reads the value bound to a name, such as x or a built-in like box
    Variable {
        name: Token,
    },

    Grouping {
        expression: Box<Expr>,
    },

    // keeps both sides and the operator so the interpreter can evaluate the expression later
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },

    // "and" / "or": kept apart from Binary because they short-circuit
    // and return an operand instead of always evaluating both sides
    Logical {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },

    // unary prefix operators ("not x" and "-x")
    Unary {
        operator: Token,
        right: Box<Expr>,
    },

    // a call such as box(9, 4); paren is the closing ")" and gives the line for runtime errors
    Call {
        callee: Box<Expr>,
        paren: Token,
        arguments: Vec<Expr>,
    },
}

// statements do things (declare, branch, loop, draw); expressions produce values
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Stmt {
    // evaluates an expression for its side effects, e.g. a drawing call like box(9, 4)
    Expression(Expr),

    // make x = expr
    Make {
        name: Token,
        initializer: Expr,
    },

    // make f(a, b) { ... }
    Function {
        name: Token,
        params: Vec<Token>,
        body: Vec<Stmt>,
    },

    // x = expr (the left side must be a plain name)
    Assign {
        name: Token,
        value: Expr,
    },

    If {
        condition: Expr,
        then_branch: Vec<Stmt>,
        else_branch: Option<Vec<Stmt>>,
    },

    While {
        condition: Expr,
        body: Vec<Stmt>,
    },

    // rep n { ... }: n is evaluated once
    Rep {
        count: Expr,
        body: Vec<Stmt>,
    },

    // a bare { ... } block with its own scope
    Block(Vec<Stmt>),

    // give [expr]: keyword token is kept for runtime line numbers
    Give {
        keyword: Token,
        value: Option<Expr>,
    },

    Say(Expr),

    Pen(Expr),

    Gap,
}

// one statement per line, so parse output stays readable
impl fmt::Display for Program {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, s) in self.statements.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{}", s)?;
        }
        Ok(())
    }
}

// keeps AST output in a readable form for parse mode and debugging
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // whole numbers print without a decimal point: 1 -> 1
            Expr::Literal(lit) => write!(f, "{}", lit),
            Expr::Bool(b) => write!(f, "{}", b),
            Expr::Nil => write!(f, "nil"),
            Expr::Variable { name } => write!(f, "{}", name.lexeme),
            Expr::Grouping { expression } => write!(f, "(group {})", expression),
            Expr::Binary { left, operator, right } => {
                write!(f, "({} {} {})", operator.lexeme, left, right)
            }
            Expr::Logical { left, operator, right } => {
                write!(f, "({} {} {})", operator.lexeme, left, right)
            }
            Expr::Unary { operator, right } => {
                write!(f, "({} {})", operator.lexeme, right)
            }
            Expr::Call { callee, arguments, .. } => {
                write!(f, "(call {}", callee)?;
                for arg in arguments {
                    write!(f, " {}", arg)?;
                }
                write!(f, ")")
            }
        }
    }
}

// prints "(block s1 s2 ...)"
fn write_block(f: &mut fmt::Formatter<'_>, statements: &[Stmt]) -> fmt::Result {
    write!(f, "(block")?;
    for stmt in statements {
        write!(f, " {}", stmt)?;
    }
    write!(f, ")")
}

// keeps statement AST nodes printable; a bare expression prints as itself
impl fmt::Display for Stmt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stmt::Expression(expr) => write!(f, "{}", expr),
            Stmt::Make { name, initializer } => write!(f, "(make {} {})", name.lexeme, initializer),
            Stmt::Function { name, params, body } => {
                let names: Vec<&str> = params.iter().map(|p| p.lexeme.as_str()).collect();
                write!(f, "(fun {} ({}) ", name.lexeme, names.join(" "))?;
                write_block(f, body)?;
                write!(f, ")")
            }
            Stmt::Assign { name, value } => write!(f, "(= {} {})", name.lexeme, value),
            Stmt::If { condition, then_branch, else_branch } => {
                write!(f, "(if {} ", condition)?;
                write_block(f, then_branch)?;
                if let Some(else_branch) = else_branch {
                    write!(f, " ")?;
                    write_block(f, else_branch)?;
                }
                write!(f, ")")
            }
            Stmt::While { condition, body } => {
                write!(f, "(while {} ", condition)?;
                write_block(f, body)?;
                write!(f, ")")
            }
            Stmt::Rep { count, body } => {
                write!(f, "(rep {} ", count)?;
                write_block(f, body)?;
                write!(f, ")")
            }
            Stmt::Block(statements) => write_block(f, statements),
            Stmt::Give { value, .. } => match value {
                Some(expr) => write!(f, "(give {})", expr),
                None => write!(f, "(give)"),
            },
            Stmt::Say(expr) => write!(f, "(say {})", expr),
            Stmt::Pen(expr) => write!(f, "(pen {})", expr),
            Stmt::Gap => write!(f, "(gap)"),
        }
    }
}