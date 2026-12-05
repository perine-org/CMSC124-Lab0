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
        if self.line_tokens > 0 {
            self.add_layout_token(TokenType::Newline);
        }

        self.tokens
            .push(Token::new(TokenType::Eof, String::new(), Literal::None, self.line));
        &self.tokens
    }

    // reads one character and decides what token or literal starts there
    fn scan_token(&mut self) {
        let c = self.advance();

        match c {
            // whitespace never makes a token and never counts toward the limit
            ' ' | '\t' | '\r' => return,
            // a line end becomes NEWLINE only if the line had tokens (blank lines make nothing)
            '\n' => {
                if self.line_tokens > 0 {
                    self.add_layout_token(TokenType::Newline);
                }
                self.line_tokens = 0;
                self.line += 1;
                return;
            }
            _ => {}
        }

        // // is a comment anywhere on a line: skip to the end of the line
        if c == '/' && self.peek() == '/' {
            self.skip_rest_of_line();
            return;
        }

        // /* starts a block comment: skip everything up to the closing */
        if c == '/' && self.peek() == '*' {
            self.advance(); // consume the *
            self.block_comment();
            return;
        }

        // limit: a line with too many tokens is rejected, the rest of the line is skipped
        if self.line_tokens >= MAX_LINE_TOKENS {
            self.error("line is too long");
            self.skip_rest_of_line();
            return;
        }

        match c {
            '(' => self.add_token(TokenType::LeftParen),
            ')' => self.add_token(TokenType::RightParen),
            '{' => self.add_token(TokenType::LeftBrace),
            '}' => self.add_token(TokenType::RightBrace),
            '+' => self.add_token(TokenType::Plus),
            '-' => self.add_token(TokenType::Minus),
            '*' => self.add_token(TokenType::Star),
            '/' => self.add_token(TokenType::Slash),
            '<' => {
                if self.peek() == '=' {
                    self.advance();
                    self.add_token(TokenType::LessEqual);
                } else {
                    self.add_token(TokenType::Less);
                }
            }
            '>' => {
                if self.peek() == '=' {
                    self.advance();
                    self.add_token(TokenType::GreaterEqual);
                } else {
                    self.add_token(TokenType::Greater);
                }
            }
            //  no assignment inside expressions, so a lone = is an error
            '=' => {
                if self.peek() == '=' {
                    self.advance();
                    self.add_token(TokenType::EqualEqual);
                } else {
                    self.error("unexpected '=' (did you mean '=='?)");
                }
            }
            // a lone ! is an error
            '!' => {
                if self.peek() == '=' {
                    self.advance();
                    self.add_token(TokenType::BangEqual);
                } else {
                    self.error("unexpected '!' (did you mean '!='?)");
                }
            }

            '"' => self.string(),

            _ => {
                if c.is_ascii_digit() {
                    self.number();
                } else if is_word_start(c) {
                    self.identifier();
                } else {
                    self.error(&format!("unexpected character '{}'", c));
                }
            }
        }
    }

    // reads the whole word first, then checks if it is a keyword or a name
    fn identifier(&mut self) {
        while is_word_char(self.peek()) {
            self.advance();
        }

        let text: String = self.source[self.start..self.current].iter().collect();
        let token_type = match text.as_str() {
            "pen" => TokenType::Pen,
            "color" => TokenType::Color,
            "line" => TokenType::Line,
            "box" => TokenType::Box,
            "fill" => TokenType::Fill,
            "tri" => TokenType::Tri,
            "disc" => TokenType::Disc,
            "say" => TokenType::Say,
            "gap" => TokenType::Gap,
            "pad" => TokenType::Pad,
            "let" => TokenType::Let,
            "rep" => TokenType::Rep,
            "row" => TokenType::Row,
            "make" => TokenType::Make,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "frame" => TokenType::Frame,
            "delay" => TokenType::Delay,
            "true" => TokenType::True,
            "false" => TokenType::False,
            _ => TokenType::Name,
        };

        let is_say = token_type == TokenType::Say;
        self.add_token(token_type);

        // say keeps everything after it as plain text, spaces included
        if is_say {
            self.say_text();
        }
    }

    // takes the rest of a say line as one TEXT token (a // after say is part of the text)
    fn say_text(&mut self) {
        while self.peek() == ' ' || self.peek() == '\t' {
            self.advance();
        }

        self.start = self.current;
        while self.peek() != '\n' && !self.is_at_end() {
            self.advance();
        }

        let text: String = self.source[self.start..self.current].iter().collect();
        let text = text.trim_end().to_string(); // also drops a trailing \r

        // an empty say gets no TEXT token, the parser reports "say needs text"
        if !text.is_empty() {
            self.line_tokens += 1;
            self.tokens
                .push(Token::new(TokenType::Text, text.clone(), Literal::Str(text), self.line));
        }
    }

    // reads the complete whole number before converting its text into an i64
    fn number(&mut self) {
        while self.peek().is_ascii_digit() {
            self.advance();
        }

        // 12abc is a typo, not a number followed by a name
        if is_word_start(self.peek()) {
            self.error("invalid number");
            return;
        }

        let text: String = self.source[self.start..self.current].iter().collect();
        // convert the scanned digits into i64 or report a scanner error instead of panicking
        match text.parse::<i64>() {
            Ok(value) => self.add_token_with_literal(TokenType::Number, Literal::Int(value)),
            Err(_) => self.error(&format!("number '{}' is too large", text)),
        }
    }

    // reads everything between the quotes on the same line and stores only the contents
    // the parser checks that a pen has exactly one character
    fn string(&mut self) {
        while self.peek() != '"' && self.peek() != '\n' && !self.is_at_end() {
            self.advance();
        }

        if self.peek() != '"' {
            self.error("unterminated string");
            return;
        }

        self.advance(); // consume closing "

        let value: String = self.source[self.start + 1..self.current - 1].iter().collect();
        self.add_token_with_literal(TokenType::Str, Literal::Str(value));
    }

    // skips everything inside /* ... */ without creating tokens
    fn block_comment(&mut self) {
        let start_line = self.line;
        let mut had_newline = false;

        while !self.is_at_end() {
            if self.peek() == '*' && self.peek_next() == '/' {
                self.advance();
                self.advance();

                // a comment that spans lines ends the statement before it, like a line break
                if had_newline && self.line_tokens > 0 {
                    self.add_layout_token(TokenType::Newline);
                    self.line_tokens = 0;
                }
                return;
            }

            if self.peek() == '\n' {
                self.line += 1; // keep line numbers through the comment
                had_newline = true;
            }
            self.advance();
        }

        // fell through the loop: hit EOF without finding a closing */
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

    // looks at the next character without consuming it
    fn peek(&self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source[self.current]
        }
    }

    // looks two characters ahead without consuming, needed for */
    fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            '\0'
        } else {
            self.source[self.current + 1]
        }
    }

    // stops reading the current line but leaves its \n for scan_token
    fn skip_rest_of_line(&mut self) {
        while self.peek() != '\n' && !self.is_at_end() {
            self.advance();
        }
    }

    // for tokens with no literal value
    fn add_token(&mut self, token_type: TokenType) {
        self.add_token_with_literal(token_type, Literal::None);
    }

    // for tokens that carry an actual value
    fn add_token_with_literal(&mut self, token_type: TokenType, literal: Literal) {
        let text: String = self.source[self.start..self.current].iter().collect();
        self.line_tokens += 1;
        self.tokens.push(Token::new(token_type, text, literal, self.line));
    }

    // NEWLINE has no text in the source
    fn add_layout_token(&mut self, token_type: TokenType) {
        self.tokens
            .push(Token::new(token_type, String::new(), Literal::None, self.line));
    }

    // scanning didn't go cleanly (format follows the manual: "line 3: message")
    fn error(&mut self, message: &str) {
        self.error_at(self.line, message);
    }

    // same as error, but for a line other than the current one
    fn error_at(&mut self, line: usize, message: &str) {
        self.had_error = true;
        eprintln!("line {}: {}", line, message);
    }
}

// words and names are ASCII only
fn is_word_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}