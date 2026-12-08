use crate::token::{Literal, Token, TokenType};

// a line longer than this many tokens is rejected
pub const MAX_LINE_TOKENS: usize = 5000;

// read through the source code
pub struct Scanner {
    source: Vec<char>,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: usize,
    pub had_error: bool,
    line_tokens: usize, // tokens made on the current line (0 means blank or comment so far)
}

// keeps the scanner position and the tokens collected from the source
impl Scanner {
    pub fn new(source: &str) -> Self {
        let source = source.strip_prefix('\u{feff}').unwrap_or(source);
        Scanner {
            source: source.chars().collect(),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
            had_error: false,
            line_tokens: 0,
        }
    }

    // loops over the whole input, one token at a time
    pub fn scan_tokens(&mut self) -> &Vec<Token> {
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token();
        }

        // the last line may have no \n at the end
        self.end_line();

        self.tokens
            .push(Token::new(TokenType::Eof, String::new(), Literal::None, self.line));
        &self.tokens
    }

    // reads one character and decides what token starts there
    fn scan_token(&mut self) {
        let c = self.advance();

        match c {
            // whitespace and comments never make a token or count toward the limit
            ' ' | '\t' | '\r' => {}
            '\n' => {
                self.end_line();
                self.line += 1;
            }
            '/' if self.matches('/') => self.skip_rest_of_line(),
            '/' if self.matches('*') => self.block_comment(),
            // a line with too many tokens is rejected, the rest of the line is skipped
            _ if self.line_tokens >= MAX_LINE_TOKENS => {
                self.error("line is too long");
                self.skip_rest_of_line();
            }
            _ => self.code_token(c),
        }
    }

    // everything that produces a token (or an error)
    fn code_token(&mut self, c: char) {
        use TokenType::*;

        match c {
            '(' => self.add_token(LeftParen),
            ')' => self.add_token(RightParen),
            '{' => self.add_token(LeftBrace),
            '}' => self.add_token(RightBrace),
            ',' => self.add_token(Comma),
            '+' => self.add_token(Plus),
            '-' => self.add_token(Minus),
            '*' => self.add_token(Star),
            '/' => self.add_token(Slash),
            '%' => self.add_token(Percent),
            '=' => self.add_with_equals(EqualEqual, Equal),
            '<' => self.add_with_equals(LessEqual, Less),
            '>' => self.add_with_equals(GreaterEqual, Greater),
            // negation is spelled "not", so a lone ! is an error
            '!' if self.matches('=') => self.add_token(BangEqual),
            '!' => self.error("unexpected '!' (did you mean '!=' or 'not'?)"),
            '"' => self.string(),
            // a leading dot such as .5
            '.' if self.peek().is_ascii_digit() => self.invalid_number(),
            c if c.is_ascii_digit() => self.number(),
            c if is_word_start(c) => self.identifier(),
            c => self.error(&format!("unexpected character '{}'", c)),
        }
    }

    // reads the whole word first, then checks if it is a keyword or a name
    fn identifier(&mut self) {
        while is_word_char(self.peek()) {
            self.advance();
        }

        let token_type = match self.lexeme().as_str() {
            "make" => TokenType::Make,
            "give" => TokenType::Give,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "while" => TokenType::While,
            "rep" => TokenType::Rep,
            "say" => TokenType::Say,
            "pen" => TokenType::Pen,
            "gap" => TokenType::Gap,
            "and" => TokenType::And,
            "or" => TokenType::Or,
            "not" => TokenType::Not,
            "true" => TokenType::True,
            "false" => TokenType::False,
            "nil" => TokenType::Nil,
            _ => TokenType::Name,
        };

        self.add_token(token_type);
    }

    // reads an integer or a decimal such as 12 or 3.5
    fn number(&mut self) {
        self.skip_digits();

        // a dot belongs to the number only when a digit follows it
        if self.peek() == '.' && self.peek_next().is_ascii_digit() {
            self.advance();
            self.skip_digits();
        }

        // catches 12abc, 4. and 1.2.3
        if is_word_start(self.peek()) || self.peek() == '.' {
            self.invalid_number();
            return;
        }

        let text = self.lexeme();
        match text.parse::<f64>() {
            Ok(value) if value.is_finite() => {
                self.add_token_with_literal(TokenType::Number, Literal::Number(value))
            }
            _ => self.error(&format!("number '{}' is too large", text)),
        }
    }

    fn skip_digits(&mut self) {
        while self.peek().is_ascii_digit() {
            self.advance();
        }
    }

    // consumes the rest of a malformed number so it is reported only once
    fn invalid_number(&mut self) {
        while is_word_char(self.peek()) || self.peek() == '.' {
            self.advance();
        }
        self.error(&format!("invalid number '{}'", self.lexeme()));
    }

    // reads a one-line string, translating the escapes \n, \" and \\
    fn string(&mut self) {
        let mut value = String::new();
        let mut valid = true;

        while !self.at_line_end() {
            match self.advance() {
                '"' => {
                    if valid {
                        self.add_token_with_literal(TokenType::Str, Literal::Str(value));
                    }
                    return;
                }
                // a backslash at the very end of the line is just an unterminated string
                '\\' if !self.at_line_end() => match self.advance() {
                    'n' => value.push('\n'),
                    c @ ('"' | '\\') => value.push(c),
                    c => {
                        self.error(&format!("invalid escape '\\{}'", c));
                        valid = false;
                    }
                },
                c => value.push(c),
            }
        }

        self.error("unterminated string");
    }

    // skips everything inside /* ... */ without creating tokens
    fn block_comment(&mut self) {
        let start_line = self.line;

        while !self.is_at_end() {
            match self.advance() {
                '*' if self.matches('/') => return,
                // a comment that spans lines ends the statement before it, like a line break
                '\n' => {
                    self.end_line();
                    self.line += 1;
                }
                _ => {}
            }
        }

        self.error_at(start_line, "unterminated block comment");
    }

    // a simple check: has the scanner run out of input
    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    // moves forward one character and returns it
    fn advance(&mut self) -> char {
        let c = self.source[self.current];
        self.current += 1;
        c
    }

    // consumes the next character only if it is the expected one
    fn matches(&mut self, expected: char) -> bool {
        let found = self.peek() == expected;
        if found {
            self.current += 1;
        }
        found
    }

    // looks at the next character without consuming it
    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source[self.current]
        }
    }

    // looks two characters ahead without consuming, needed for decimals
    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            '\0'
        } else {
            self.source[self.current + 1]
        }
    }

    // stops reading the current line but leaves its \n for scan_token
    fn skip_rest_of_line(&mut self) {
        while !self.at_line_end() {
            self.advance();
        }
    }

    fn at_line_end(&self) -> bool {
        self.is_at_end() || self.peek() == '\n'
    }

    // the source text of the token being scanned
    fn lexeme(&self) -> String {
        self.source[self.start..self.current].iter().collect()
    }

    // for tokens with no literal value
    fn add_token(&mut self, token_type: TokenType) {
        self.add_token_with_literal(token_type, Literal::None);
    }

    // for operators that may be followed by '=', such as < and <=
    fn add_with_equals(&mut self, with: TokenType, without: TokenType) {
        let token_type = if self.matches('=') { with } else { without };
        self.add_token(token_type);
    }

    // for tokens that carry an actual value
    fn add_token_with_literal(&mut self, token_type: TokenType, literal: Literal) {
        let text = self.lexeme();
        self.line_tokens += 1;
        self.tokens.push(Token::new(token_type, text, literal, self.line));
    }

    // NEWLINE is made only if the line had tokens (blank lines make nothing)
    fn end_line(&mut self) {
        if self.line_tokens > 0 {
            self.tokens.push(Token::new(
                TokenType::Newline,
                String::new(),
                Literal::None,
                self.line,
            ));
            self.line_tokens = 0;
        }
    }

    // scanning didn't go cleanly (format follows the manual: "line 3: message")
    fn error(&mut self, message: &str) {
        self.error_at(self.line, message);
    }

    // same as error, but for a line other than the current one
    fn error_at(&mut self, line: usize, message: &str) {
        self.had_error = true;
        eprintln!("[line {}] Lexical error: {}", line, message);
    }
}

// words and names are ASCII only
fn is_word_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}