mod scanner;
mod token;
mod ast;
mod parser;
mod repl;
mod value;
mod interpreter;
mod callable;
mod draw;
mod environment;
mod native;

use ast::Program;
use scanner::Scanner;
use std::env;
use std::fs;

// entry point that decides whether to run the REPL or process a source file
fn main() {
    let args: Vec<String> = env::args().collect();
    let args: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

    // command-line arguments determine which stage of the interpreter will run
    match args.as_slice() {
        // ./run
        [_] => repl::run_repl(repl::Mode::Eval),

        // ./run --tokenize | --parse | --eval   (REPL modes)
        [_, "--tokenize"] => repl::run_repl(repl::Mode::Tokenize),
        [_, "--parse"] => repl::run_repl(repl::Mode::Parse),
        [_, "--eval"] => repl::run_repl(repl::Mode::Eval),

        // ./run --tokenize | --parse | --eval <path>   (file modes)
        [_, "--tokenize", path] => run_tokenize(path),
        [_, "--parse", path] => run_parse(path),
        [_, "--eval", path] => run_eval(path),

        // ./run file.<ext>
        [_, path] if !path.starts_with("--") => run_program(path),

        // anything else
        _ => {
            eprintln!("Usage: {} [--tokenize | --parse | --eval] [<path>]", args[0]);
            std::process::exit(64);
        }
    }
}

// reads the source file or exits with an error message instead of panicking
fn read_source(path: &str) -> String {
    match fs::read_to_string(path) {
        Ok(source) => source,
        Err(err) => {
            eprintln!("Error reading '{}': {}", path, err);
            std::process::exit(65);
        }
    }
}

// runs only the scanner and prints the tokens produced from the source file
fn run_tokenize(path: &str) {
    let source = read_source(path);

    let mut s = Scanner::new(&source);
    let tokens = s.scan_tokens().clone();
    if s.had_error {
        std::process::exit(65);
    }

    for t in tokens {
        println!("{}", t);
    }
}

// scan + parse a file; any static error exits 65 before anything runs.
// shared by --parse, --eval and ./run so the front end exists only once
fn load_program(path: &str) -> Program {
    let source = read_source(path);

    let mut s = Scanner::new(&source);
    let tokens = s.scan_tokens().clone();
    if s.had_error {
        std::process::exit(65);
    }

    let mut p = parser::Parser::new(tokens);
    // parse_program returns one Program root
    let (program, had_error) = p.parse_program();
    if had_error {
        std::process::exit(65);
    }
    program
}

// scans and parses the file, then prints the resulting AST
fn run_parse(path: &str) {
    let program = load_program(path);

    // prints one line per statement
    let out = program.to_string();
    if !out.is_empty() {
        println!("{}", out);
    }
}

// --eval evaluates each expression statement and prints its value
fn run_eval(path: &str) {
    let program = load_program(path);
    let mut interp = interpreter::Interpreter::new();

    if let Err(err) = interp.run(&program, true) {
        err.report();           // stderr
        std::process::exit(70); // runtime error
    }
}

// plain ./run <file>: execute statements in order; only say/gap produce output
fn run_program(path: &str) {
    let program = load_program(path);
    let mut interp = interpreter::Interpreter::new();

    if let Err(err) = interp.run(&program, false) {
        err.report();           // stderr
        std::process::exit(70); // runtime error
    }
}