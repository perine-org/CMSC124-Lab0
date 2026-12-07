use crate::ast::{Expr, Program, Stmt};
use crate::token::{Token, TokenType};
use crate::value::Value;

// this is when the code is valid, but the value causes a problem at runtime
// keeping the token to show where the error happened
#[derive(Debug)]
pub struct RuntimeError {
    pub token: Token,
    pub message: String,
}

impl RuntimeError {
    pub fn new(token: &Token, message: &str) -> Self {
        RuntimeError {token: token.clone(), message: message.to_string() }
    }

    // sending errors to stderr so normal output stays clean
    pub fn report(&self) {
        eprintln!("[line {}] Runtime error: {}", self.token.line, self.message);
    }
}

// holds the evaluator's state
#[derive(Default)]
pub struct Interpreter;

impl Interpreter {
    pub fn new() -> Self {
        Interpreter
    }

    // walks the whole program
    // echo = true: bare expressions print their value (--eval and REPL)
    // echo = false: only `say` prints (plain ./run <file>)
    pub fn run(&mut self, program: &Program, echo: bool) -> Result<(), RuntimeError> {
        for stmt in &program.statements {
            match stmt {
                Stmt::Expression(e) if echo => println!("{}", self.eval(e)?),
                other => self.execute(other)?,
            }
        }
        Ok(())
    }

    // runs one statement for its effect
    pub fn execute(&mut self, stmt: &Stmt) -> Result<(), RuntimeError> {
        match stmt {
            Stmt::Expression(e) => {
                self.eval(e)?;
                Ok(())
            }
            Stmt::Say(e) => {
                let v = self.eval(e)?;
                println!("{}", v);
                Ok(())
            }
            Stmt::Gap => {
                println!();
                Ok(())
            }
            // remaining statements are implemented in Labs 4 and 5
            _ => Ok(()),
        }
    }

    // evaluation of the expression from the inside out
    // if something fails, return the error instead of printing it here
    pub fn eval(&mut self, expr: &Expr) -> Result<Value, RuntimeError> {
        match expr {
            // the scanner already gave the value, so just convert it
            Expr::Literal(literal) => Ok(Value::from_literal(literal)),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Nil => Ok(Value::Nil),

            // the parser already handled the parentheses, so just evaluate what is inside
            Expr::Grouping { expression } => self.eval(expression),

            // TODO: implement unary evaluation (- and not)
            Expr::Unary { operator, .. } => Err(RuntimeError::new(
                operator,
                "Unary operator is not implemented yet.",
            )),

            Expr::Binary { left, operator, right } => {
                // evaluate left first so its error is reported first
                let left = self.eval(left)?;
                let right = self.eval(right)?;
                binary(operator, left, right)
            }

            // short-circuit logical operators return one of their operands
            Expr::Logical { left, operator, right } => {
                let left = self.eval(left)?;
                match operator.token_type {
                    TokenType::Or => {
                        if left.is_truthy() {
                            return Ok(left);
                        }
                    }
                    TokenType::And => {
                        if !left.is_truthy() {
                            return Ok(left);
                        }
                    }
                    _ => return Err(RuntimeError::new(operator, "Unknown logical operator.")),
                }
                self.eval(right)
            }

            // variables and function calls are implemented in Labs 4 and 5
            Expr::Variable { name } => Err(RuntimeError::new(
                name,
                &format!("Undefined variable '{}'.", name.lexeme),
            )),
            Expr::Call { paren, .. } => Err(RuntimeError::new(
                paren,
                "Function calls are not supported yet.",
            )),
        }
    }
}

// keeps binary operator handling in one place so type checking stays consistent
fn binary(operator: &Token, left: Value, right: Value) -> Result<Value, RuntimeError> {
    match operator.token_type {
        TokenType::Plus => match (&left, &right) {
            (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
            (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
            // reject mixed types instead of converting them automatically
            _ => Err(RuntimeError::new(
                operator,
                "Operands must be two numbers or two strings.",
            )),
        },
        TokenType::Minus => {
            let (a, b) = nums(operator, &left, &right)?;
            Ok(Value::Number(a - b))
        }
        TokenType::Star => {
            let (a, b) = nums(operator, &left, &right)?;
            Ok(Value::Number(a * b))
        }
        TokenType::Slash => {
            let (a, b) = nums(operator, &left, &right)?;
            // check zero first so it can return its own error
            if b == 0.0 {
                return Err(RuntimeError::new(operator, "Division by zero."));
            }
            Ok(Value::Number(a / b))
        }
        TokenType::Percent => {
            let (a, b) = nums(operator, &left, &right)?;
            // check zero first so `%` gives a runtime error instead of `NaN`
            if b == 0.0 {
                return Err(RuntimeError::new(operator, "Modulo by zero."));
            }
            // keep the left operand's sign for the remainder
            Ok(Value::Number(a % b))
        }

        // equality works on any pair of types; different types are simply not equal
        // (1 == "1" is false, not an error), so there is no type check here
        TokenType::EqualEqual => Ok(Value::Bool(left.is_equal(&right))),
        TokenType::BangEqual => Ok(Value::Bool(!left.is_equal(&right))),

        // ordering only makes sense for numbers, so non-number operands are errors
        TokenType::Less => {
            let (a, b) = nums(operator, &left, &right)?;
            Ok(Value::Bool(a < b))
        }
        TokenType::LessEqual => {
            let (a, b) = nums(operator, &left, &right)?;
            Ok(Value::Bool(a <= b))
        }
        TokenType::Greater => {
            let (a, b) = nums(operator, &left, &right)?;
            Ok(Value::Bool(a > b))
        }
        TokenType::GreaterEqual => {
            let (a, b) = nums(operator, &left, &right)?;
            Ok(Value::Bool(a >= b))
        }
        // return an error here because these operators are not ready yet
        _ => Err(RuntimeError::new(
            operator,
            &format!("Operator '{}' is not supported yet.", operator.lexeme),
        )),
    }
}

// shared type checks for operators that only accept numbers
fn nums(operator: &Token, left: &Value, right: &Value) -> Result<(f64, f64), RuntimeError> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => Ok((*a, *b)),
        _ => Err(RuntimeError::new(operator, "Operands must be numbers.")),
    }
}
