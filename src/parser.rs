use crate::ast::Expr;
use crate::token::{Token, TokenType};

#[derive(Debug)]
// empty error type so functions can use '?' to
// instantly exit and pass errors up the chain on failure
pub struct ParseError;

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    // tracks if any error occurred so the program can still exit with code 65 even if it recovered
    pub had_error: bool,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            current: 0,
            had_error: false,
        }
    }

    // *GRAMMAR RULE: <program> ::= ( <expression> NEWLINE )* EOF
    // parses a whole file or REPL line into expressions, one per line.
    // on an error, synchronize to the next NEWLINE and continue, so one bad
    // line doesn't lose the rest of the file.
    pub fn parse_program(&mut self) -> (Vec<Expr>, bool) {
        let mut exprs = Vec::new();
        while !self.is_at_end() {
            // skip any extra newline tokens between expressions
            if self.match_types(&[TokenType::Newline]) {
                continue;
            }

            match self.expression_line() {
                Ok(expr) => exprs.push(expr),
                Err(_) => self.synchronize(),
            }
        }
        (exprs, self.had_error)
    }

    // parses one expression followed by a NEWLINE or EOF
    fn expression_line(&mut self) -> Result<Expr, ParseError> {
        let expr = self.parse_expression()?;
        if !self.is_at_end() {
            self.consume(TokenType::Newline, "Expect newline after expression.")?;
        }
        Ok(expr)
    }

    // *GRAMMAR RULE: <expression> ::= <equality>
    // (logical <or> and <and> sit above <equality> once TokenType::Or and TokenType::And are added)
    pub fn parse_expression(&mut self) -> Result<Expr, ParseError> {
        self.equality()
    }

    // *GRAMMAR RULE: <equality> ::= <comparison> { ( "==" | "!=" ) <comparison> }
    fn equality(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.comparison()?;
        while self.match_types(&[TokenType::EqualEqual, TokenType::BangEqual]) {
            let operator = self.previous();
            let right = self.comparison()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    // *GRAMMAR RULE: <comparison> ::= <term> { ( "<" | "<=" | ">" | ">=" ) <term> }
    fn comparison(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.term()?;
        while self.match_types(&[
            TokenType::Greater,
            TokenType::GreaterEqual,
            TokenType::Less,
            TokenType::LessEqual,
        ]) {
            let operator = self.previous();
            let right = self.term()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    // *GRAMMAR RULE: <term> ::= <factor> { ( "+" | "-" ) <factor> }
    fn term(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.factor()?;
        while self.match_types(&[TokenType::Plus, TokenType::Minus]) {
            let operator = self.previous();
            let right = self.factor()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    // *GRAMMAR RULE: <factor> ::= <unary> { ( "*" | "/" | "%" ) <unary> }
    fn factor(&mut self) -> Result<Expr, ParseError> {
        // calls unary() to evaluate prefix signs (e.g. -5) before multiplying or dividing
        let mut expr = self.unary()?;

        while self.match_types(&[TokenType::Slash, TokenType::Star, TokenType::Percent]) {
            let operator = self.previous();
            let right = self.unary()?;
            expr = Expr::Binary {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }

        Ok(expr)
    }

    // *GRAMMAR RULE: <unary> ::= ( "not" | "-" ) <unary> | <primary>
    // TODO: implement unary prefix operators ("not" and "-")
    fn unary(&mut self) -> Result<Expr, ParseError> {
        self.primary()
    }

    // *GRAMMAR RULE: <primary> ::= NUMBER | STRING | "true" | "false" | "nil" | "(" <expression> ")"
    // TODO: implement NUMBER, STRING, "true", "false", "nil", and grouping "(" <expression> ")"
    fn primary(&mut self) -> Result<Expr, ParseError> {
        let peek_token = self.peek().clone();
        Err(self.error(peek_token, "Expect expression."))
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    fn is_at_end(&self) -> bool {
        self.peek().token_type == TokenType::Eof
    }

    fn advance(&mut self) -> Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn previous(&self) -> Token {
        self.tokens[self.current - 1].clone()
    }

    fn check(&self, token_type: &TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }
        &self.peek().token_type == token_type
    }

    fn match_types(&mut self, types: &[TokenType]) -> bool {
        for t in types {
            if self.check(t) {
                self.advance();
                return true;
            }
        }
        false
    }

    fn consume(&mut self, token_type: TokenType, message: &str) -> Result<Token, ParseError> {
        if self.check(&token_type) {
            return Ok(self.advance());
        }
        let error_token = self.peek().clone();
        Err(self.error(error_token, message))
    }

    // prints error details to stderr and returns ParseError to let caller code unwind safely instead of crashing
    fn error(&mut self, token: Token, message: &str) -> ParseError {
        self.had_error = true;
        if token.token_type == TokenType::Eof {
            eprintln!("line {}: error at end: {}", token.line, message);
        } else if token.token_type == TokenType::Newline {
            eprintln!("line {}: error at end of line: {}", token.line, message);
        } else {
            eprintln!("line {}: error at '{}': {}", token.line, token.lexeme, message);
        }
        ParseError
    }

    // TODO: implement error recovery (synchronize to next NEWLINE or EOF)
    fn synchronize(&mut self) {
        self.advance();
    }
}
