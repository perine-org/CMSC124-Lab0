use crate::interpreter;
use crate::parser::Parser;
use crate::scanner::Scanner;
use crate::token::{Token, TokenType};
use std::io::{self, Write};

#[derive(Clone, Copy)]
pub enum Mode {
    Tokenize,
    Parse,
    Eval,
}

// handles input through scanning, parsing, and evaluation.
// waits for the closing '}' before running a block in Parse and Eval modes.
pub fn run_repl(mode: Mode) {
    let stdin = io::stdin();
    // one interpreter for the whole session so state survives between lines
    let mut interp = interpreter::Interpreter::new();
    let mut buffer = String::new();

    loop {
        let prompt = if buffer.is_empty() { "> " } else { ".. " };
        print!("{}", prompt);
        // stop the REPL cleanly if stdout fails instead of panicking
        if let Err(err) = io::stdout().flush() {
            eprintln!("Error flushing stdout: {}", err);
            break;
        }

        let mut line = String::new();
        // handle input errors without crashing the session
        let bytes_read = match stdin.read_line(&mut line) {
            Ok(n) => n,
            Err(err) => {
                eprintln!("Error reading input: {}", err);
                break;
            }
        };

        // exit on EOF (Ctrl+D / Ctrl+Z)
        if bytes_read == 0 {
            break;
        }

        // tokenize mode always runs one line at a time
        if let Mode::Tokenize = mode {
            let mut s = Scanner::new(&line);
            let tokens = s.scan_tokens().clone();
            if !s.had_error {
                for t in &tokens {
                    println!("{}", t);
                }
            }
            continue;
        }

        buffer.push_str(&line);

        let mut s = Scanner::new(&buffer);
        let tokens = s.scan_tokens().clone();

        if s.had_error {
            buffer.clear();
            continue;
        }

        // wait for more lines if there are still unclosed '{' blocks
        if has_unclosed_brace(&tokens) {
            continue;
        }

        buffer.clear();

        // parsing happens after scanning so the REPL works with the same parser as file mode
        let mut p = Parser::new(tokens);
        // parse_program returns one Program root
        let (program, had_error) = p.parse_program();

        if had_error {
            continue;
        }

        // the selected mode decides whether to print the AST or evaluate it
        match mode {
            Mode::Parse => {
                // prints one line per statement
                let out = program.to_string();
                if !out.is_empty() {
                    println!("{}", out);
                }
            }
            Mode::Eval => {
                // a bare expression prints its value in the REPL; other statements just run
                if let Err(err) = interp.run(&program, true) {
                    err.report();
                    // runtime error: stop this line, keep the session alive
                }
            }
            // already handled above, kept as an empty arm to avoid panicking macros
            Mode::Tokenize => {}
        }
    }
}

// counts '{' vs '}' in the scanned tokens so braces inside strings or comments are ignored
fn has_unclosed_brace(tokens: &[Token]) -> bool {
    let mut depth: isize = 0;
    for t in tokens {
        match t.token_type {
            TokenType::LeftBrace => depth += 1,
            TokenType::RightBrace => depth -= 1,
            _ => {}
        }
    }
    depth > 0
}
