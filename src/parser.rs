use crate::ast::{Expr, Program, Stmt};
use crate::token::{Token, TokenType};

#[derive(Debug)]
// empty error type so functions can use '?' to
// instantly exit and pass errors up the chain on failure
pub struct ParseError;

// built-in names are reserved and cannot be declared with make
const BUILTINS: &[&str] = &[
    "line", "box", "fill", "tri", "disc", "pad", "stack", "row", "paint", "color", "str", "clock",
    "frame", "delay",
];

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    // tracks if any error occurred so the program can still exit with code 65 even if it recovered
    pub had_error: bool,
    // how many function bodies we are inside (give is only allowed when > 0)
    function_depth: usize,
    // how many { } blocks we are inside (used by error recovery)
    block_depth: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            current: 0,
            had_error: false,
            function_depth: 0,
            block_depth: 0,
        }
    }

    // *GRAMMAR RULE: <program> ::= ( <statement> )* EOF
    // parses a whole file or REPL line into statements, one per line.
    // on an error, synchronize to the next NEWLINE and continue, so one bad
    // line doesn't lose the rest of the file.
    pub fn parse_program(&mut self) -> (Program, bool) {
        let mut statements = Vec::new();
        while !self.is_at_end() {
            // skip any extra newline tokens between statements
            if self.match_types(&[TokenType::Newline]) {
                continue;
            }

            match self.statement() {
                Ok(stmt) => statements.push(stmt),
                Err(_) => self.synchronize(),
            }
        }
        (Program { statements }, self.had_error)
    }

    // *GRAMMAR RULE: <statement> ::= <make> | <if> | <while> | <rep> | <block>
    //                              | <give> | <say> | <pen> | <gap> | <expression_line>
    fn statement(&mut self) -> Result<Stmt, ParseError> {
        if self.match_types(&[TokenType::Make]) {
            return self.make_statement();
        }
        if self.match_types(&[TokenType::If]) {
            return self.if_statement();
        }
        if self.match_types(&[TokenType::While]) {
            return self.while_statement();
        }
        if self.match_types(&[TokenType::Rep]) {
            return self.rep_statement();
        }
        if self.match_types(&[TokenType::Give]) {
            return self.give_statement();
        }
        if self.match_types(&[TokenType::Say]) {
            let value = self.parse_expression()?;
            self.end_of_line("Expect newline after say.")?;
            return Ok(Stmt::Say(value));
        }
        if self.match_types(&[TokenType::Pen]) {
            let value = self.parse_expression()?;
            self.end_of_line("Expect newline after pen.")?;
            return Ok(Stmt::Pen(value));
        }
        if self.match_types(&[TokenType::Gap]) {
            self.end_of_line("Expect newline after gap.")?;
            return Ok(Stmt::Gap);
        }
        // a bare '{' starts a nested block scope
        if self.check(&TokenType::LeftBrace) {
            let body = self.block()?;
            self.end_of_line("Expect newline after block.")?;
            return Ok(Stmt::Block(body));
        }
        self.expression_line()
    }

    // *GRAMMAR RULE: <make> ::= "make" NAME ( "=" <expression> | "(" [ <params> ] ")" <block> ) NEWLINE
    // *GRAMMAR RULE: <params> ::= NAME { "," NAME }
    fn make_statement(&mut self) -> Result<Stmt, ParseError> {
        let name = self.consume(TokenType::Name, "Expect name after 'make'.")?;

        // built-in names are reserved; reported but not fatal so later errors are still found
        if BUILTINS.contains(&name.lexeme.as_str()) {
            self.error(name.clone(), "Can't declare a built-in name.");
        }

        if self.match_types(&[TokenType::Equal]) {
            let initializer = self.parse_expression()?;
            self.end_of_line("Expect newline after variable declaration.")?;
            return Ok(Stmt::Make { name, initializer });
        }

        if self.match_types(&[TokenType::LeftParen]) {
            let mut params = Vec::new();
            if !self.check(&TokenType::RightParen) {
                loop {
                    params.push(self.consume(TokenType::Name, "Expect parameter name.")?);
                    if !self.match_types(&[TokenType::Comma]) {
                        break;
                    }
                }
            }
            self.consume(TokenType::RightParen, "Expect ')' after parameters.")?;

            self.function_depth += 1;
            let body = self.block();
            self.function_depth -= 1;
            let body = body?;

            self.end_of_line("Expect newline after function body.")?;
            return Ok(Stmt::Function { name, params, body });
        }

        let token = self.peek().clone();
        Err(self.error(token, "Expect '=' or '(' after name."))
    }

    // *GRAMMAR RULE: <if> ::= "if" <expression> <block> [ "else" <block> ] NEWLINE
    fn if_statement(&mut self) -> Result<Stmt, ParseError> {
        let condition = self.parse_expression()?;
        let then_branch = self.block()?;
        // else must follow the closing brace on the same line: } else {
        let else_branch = if self.match_types(&[TokenType::Else]) {
            Some(self.block()?)
        } else {
            None
        };
        self.end_of_line("Expect newline after if statement.")?;
        Ok(Stmt::If {
            condition,
            then_branch,
            else_branch,
        })
    }

    // *GRAMMAR RULE: <while> ::= "while" <expression> <block> NEWLINE
    fn while_statement(&mut self) -> Result<Stmt, ParseError> {
        let condition = self.parse_expression()?;
        let body = self.block()?;
        self.end_of_line("Expect newline after while loop.")?;
        Ok(Stmt::While { condition, body })
    }

    // *GRAMMAR RULE: <rep> ::= "rep" <expression> <block> NEWLINE
    fn rep_statement(&mut self) -> Result<Stmt, ParseError> {
        let count = self.parse_expression()?;
        let body = self.block()?;
        self.end_of_line("Expect newline after rep loop.")?;
        Ok(Stmt::Rep { count, body })
    }

    // *GRAMMAR RULE: <give> ::= "give" [ <expression> ] NEWLINE
    fn give_statement(&mut self) -> Result<Stmt, ParseError> {
        let keyword = self.previous();
        // give outside a function is a static error; reported but not fatal
        if self.function_depth == 0 {
            self.error(keyword.clone(), "Can't give outside a function.");
        }
        let value = if self.is_at_end() || self.peek().token_type == TokenType::Newline {
            None
        } else {
            Some(self.parse_expression()?)
        };
        self.end_of_line("Expect newline after give.")?;
        Ok(Stmt::Give { keyword, value })
    }

    // *GRAMMAR RULE: <block> ::= "{" NEWLINE { <statement> } "}"
    // the caller handles the NEWLINE after the closing brace (or an "else")
    fn block(&mut self) -> Result<Vec<Stmt>, ParseError> {
        self.consume(TokenType::LeftBrace, "Expect '{' before block.")?;
        self.consume(TokenType::Newline, "Expect newline after '{'.")?;

        self.block_depth += 1;
        let mut statements = Vec::new();
        while !self.check(&TokenType::RightBrace) && !self.is_at_end() {
            if self.match_types(&[TokenType::Newline]) {
                continue;
            }
            match self.statement() {
                Ok(stmt) => statements.push(stmt),
                Err(_) => self.synchronize(),
            }
        }
        self.block_depth -= 1;

        self.consume(TokenType::RightBrace, "Expect '}' after block.")?;
        Ok(statements)
    }

    // *GRAMMAR RULE: <expression_line> ::= <expression> [ "=" <expression> ] NEWLINE
    // (the left side of "=" must be a plain name)
    // parses one expression or assignment followed by a NEWLINE or EOF
    fn expression_line(&mut self) -> Result<Stmt, ParseError> {
        let expr = self.parse_expression()?;

        if self.match_types(&[TokenType::Equal]) {
            let equals = self.previous();
            let value = self.parse_expression()?;
            return match expr {
                Expr::Variable { name } => {
                    self.end_of_line("Expect newline after assignment.")?;
                    Ok(Stmt::Assign { name, value })
                }
                _ => Err(self.error(equals, "Invalid assignment target.")),
            };
        }

        self.end_of_line("Expect newline after expression.")?;
        Ok(Stmt::Expression(expr))
    }

    // a statement must end at a NEWLINE or EOF
    fn end_of_line(&mut self, message: &str) -> Result<(), ParseError> {
        if !self.is_at_end() {
            self.consume(TokenType::Newline, message)?;
        }
        Ok(())
    }

    // *GRAMMAR RULE: <expression> ::= <or>
    pub fn parse_expression(&mut self) -> Result<Expr, ParseError> {
        self.or()
    }

    // *GRAMMAR RULE: <or> ::= <and> { "or" <and> }
    fn or(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.and()?;
        while self.match_types(&[TokenType::Or]) {
            let operator = self.previous();
            let right = self.and()?;
            expr = Expr::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
    }

    // *GRAMMAR RULE: <and> ::= <equality> { "and" <equality> }
    fn and(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.equality()?;
        while self.match_types(&[TokenType::And]) {
            let operator = self.previous();
            let right = self.equality()?;
            expr = Expr::Logical {
                left: Box::new(expr),
                operator,
                right: Box::new(right),
            };
        }
        Ok(expr)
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

    // *GRAMMAR RULE: <unary> ::= ( "not" | "-" ) <unary> | <call>
    fn unary(&mut self) -> Result<Expr, ParseError> {
        if self.match_types(&[TokenType::Not, TokenType::Minus]) {
            let operator = self.previous();
            let right = self.unary()?;
            return Ok(Expr::Unary {
                operator,
                right: Box::new(right),
            });
        }
        self.call()
    }

    // *GRAMMAR RULE: <call> ::= <primary> { "(" [ <args> ] ")" }
    fn call(&mut self) -> Result<Expr, ParseError> {
        let mut expr = self.primary()?;
        while self.match_types(&[TokenType::LeftParen]) {
            expr = self.finish_call(expr)?;
        }
        Ok(expr)
    }

    // *GRAMMAR RULE: <args> ::= <expression> { "," <expression> }
    fn finish_call(&mut self, callee: Expr) -> Result<Expr, ParseError> {
        let mut arguments = Vec::new();
        if !self.check(&TokenType::RightParen) {
            loop {
                arguments.push(self.parse_expression()?);
                if !self.match_types(&[TokenType::Comma]) {
                    break;
                }
            }
        }
        let paren = self.consume(TokenType::RightParen, "Expect ')' after arguments.")?;
        Ok(Expr::Call {
            callee: Box::new(callee),
            paren,
            arguments,
        })
    }

    // *GRAMMAR RULE: <primary> ::= NUMBER | STRING | "true" | "false" | "nil" | NAME | "(" <expression> ")"
    fn primary(&mut self) -> Result<Expr, ParseError> {
        match self.peek().token_type {
            TokenType::Number | TokenType::Str => {
                let token = self.advance();
                Ok(Expr::Literal(token.literal))
            }
            TokenType::True => {
                self.advance();
                Ok(Expr::Bool(true))
            }
            TokenType::False => {
                self.advance();
                Ok(Expr::Bool(false))
            }
            TokenType::Nil => {
                self.advance();
                Ok(Expr::Nil)
            }
            TokenType::Name => {
                let name = self.advance();
                Ok(Expr::Variable { name })
            }
            TokenType::LeftParen => {
                self.advance();
                let expression = self.parse_expression()?;
                self.consume(TokenType::RightParen, "Expect ')' after expression.")?;
                Ok(Expr::Grouping {
                    expression: Box::new(expression),
                })
            }
            _ => {
                let peek_token = self.peek().clone();
                Err(self.error(peek_token, "Expect expression."))
            }
        }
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
            eprintln!("[line {}] Syntax error at end: {}", token.line, message);
        } else if token.token_type == TokenType::Newline {
            eprintln!("[line {}] Syntax error at end of line: {}", token.line, message);
        } else {
            eprintln!("[line {}] Syntax error at '{}': {}", token.line, token.lexeme, message);
        }
        ParseError
    }

    // error recovery: skip to the start of the next line (just past the next NEWLINE) or EOF.
    // if the error was reported at a NEWLINE itself, that NEWLINE is consumed and nothing
    // from the following line is lost. At top level a line starting with '}' can't begin a
    // statement (it is left over from a broken header), so those lines are skipped too.
    fn synchronize(&mut self) {
        loop {
            self.skip_line();
            if self.block_depth > 0 || !self.check(&TokenType::RightBrace) {
                break;
            }
        }
    }

    fn skip_line(&mut self) {
        while !self.is_at_end() {
            if self.peek().token_type == TokenType::Newline {
                self.advance();
                return;
            }
            self.advance();
        }
    }
}