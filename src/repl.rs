use crate::scanner::Scanner;
use std::io::{self, Write};

#[derive(Clone, Copy)]
pub enum Mode {
    Tokenize,
}

// handles one input line at a time through scanning
pub fn run_repl(mode: Mode) {
    let stdin = io::stdin();
    loop {
        print!("> ");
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

        let mut s = Scanner::new(&line);
        let tokens = s.scan_tokens().clone();

        if s.had_error {
            continue;
        }

        // tokenize mode: show the tokens and stop here
        match mode {
            Mode::Tokenize => {
                for t in &tokens {
                    println!("{}", t);
                }
            }
        }
    }
}
