use crate::ast::{Expr, Program, Stmt};
use crate::callable::UserFunction;
use crate::draw;
use crate::environment::{AssignError, DefineError, Environment};
use crate::native;
use crate::token::{Literal, Token, TokenType};
use crate::value::{Cell, Color, Drawing, Value};
use std::cell::RefCell;
use std::rc::Rc;

type EvalResult = Result<Value, RuntimeError>;

// how a statement finished: normally, or by `give` (which unwinds to the function call)
pub enum Flow {
    Normal,
    Return(Value),
}

// this is when the code is valid, but the value causes a problem at runtime
// keeping the token to show where the error happened
#[derive(Debug)]
pub struct RuntimeError {
    pub token: Token,
    pub message: String,
}

impl RuntimeError {
    pub fn new(token: &Token, message: &str) -> Self {
        RuntimeError { token: token.clone(), message: message.to_string() }
    }

    // sending errors to stderr so normal output stays clean
    pub fn report(&self) {
        eprintln!("[line {}] Runtime error: {}", self.token.line, self.message);
    }
}

// one finished picture: the shapes added since the last frame(), and how long it stays up
pub struct Frame {
    pub shapes: Vec<Drawing>,
    pub delay_ms: u64,
}

// holds the evaluator's state
pub struct Interpreter {
    // the scope currently running; blocks and calls swap it and always restore it
    env: Rc<RefCell<Environment>>,
    // the drawing character set by `pen` (used by the drawing built-ins)
    pub pen: char,
    // the active color set by `color(name)`; None = the terminal's default
    pub color: Option<Color>,
    // shapes added to the current picture, top to bottom (drawing statements, `say`, `gap`)
    pub picture: Vec<Drawing>,
    // pictures ended by frame(), in order
    pub frames: Vec<Frame>,
    // how many user functions are running; frame() only works at depth 0 (top level)
    pub call_depth: usize,
    // the most recent source line seen, for errors raised where no token is at hand
    // (e.g. a bad `rep` count or `pen` argument, since those nodes carry no token)
    line: usize,
}

impl Interpreter {
    pub fn new() -> Self {
        // built-ins live in the global scope so every call and block can see them
        let globals = Rc::new(RefCell::new(Environment::new()));
        native::define_all(&mut globals.borrow_mut());
        Interpreter {
            env: globals,
            pen: '*',
            color: None,
            picture: Vec::new(),
            frames: Vec::new(),
            call_depth: 0,
            line: 1,
        }
    }

    // walks the whole program
    // echo = true: bare expressions print their value (--eval and REPL)
    // echo = false: only `say` prints (plain ./run <file>)
    // when the program finishes, the pictures it built are shown; if it fails, nothing is
    // drawn (a half-built picture would be a wrong picture)
    pub fn run(&mut self, program: &Program, echo: bool) -> Result<(), RuntimeError> {
        match self.run_statements_top(program, echo) {
            Ok(()) => {
                self.finish();
                Ok(())
            }
            Err(err) => {
                self.picture.clear();
                self.frames.clear();
                Err(err)
            }
        }
    }

    fn run_statements_top(&mut self, program: &Program, echo: bool) -> Result<(), RuntimeError> {
        for stmt in &program.statements {
            match stmt {
                Stmt::Expression(e) if echo => match self.eval(e)? {
                    // a drawing joins the picture instead of being printed as text
                    Value::Drawing(d) => self.picture.push(d),
                    // frame(), delay() and other calls that return nil stay quiet
                    Value::Nil if matches!(e, Expr::Call { .. }) => {}
                    other => println!("{}", other),
                },
                // a top-level `give` is a static error, so Flow::Return can't happen here
                other => {
                    self.execute(other)?;
                }
            }
        }
        Ok(())
    }

    // after the last frame()
    fn finish(&mut self) {
        use std::io::{IsTerminal, Write};

        let frames = std::mem::take(&mut self.frames);
        let last = std::mem::take(&mut self.picture);
        let mut scenes: Vec<(Drawing, u64)> = frames
            .into_iter()
            .map(|f| (draw::stack_all(&f.shapes), f.delay_ms))
            .collect();
        if !last.is_empty() {
            scenes.push((draw::stack_all(&last), 0));
        }

        let mut out = std::io::stdout();
        // a real terminal gets color and animation; piped output (tests) stays plain
        let tty = out.is_terminal() && std::env::var_os("CHARM_PLAIN").is_none();
        let animated = tty && scenes.len() > 1;

        if animated {
            // alternate screen (no scrollback), hide the cursor
            let _ = write!(out, "\x1b[?1049h\x1b[?25l");
        }
        for (i, (drawing, delay_ms)) in scenes.iter().enumerate() {
            if animated {
                // clear screen and scrollback so earlier frames can't be scrolled back to
                let _ = write!(out, "\x1b[3J\x1b[2J\x1b[H");
            } else if i > 0 {
                let _ = writeln!(out);
            }
            let _ = write!(out, "{}", draw::to_text(drawing, tty));
            let _ = out.flush();
            if animated && i + 1 < scenes.len() {
                std::thread::sleep(std::time::Duration::from_millis(*delay_ms));
            }
        }
        if animated {
            // back to the normal screen, leave the final picture there
            let _ = write!(out, "\x1b[?1049l\x1b[?25h");
            if let Some((last, _)) = scenes.last() {
                let _ = write!(out, "{}", draw::to_text(last, tty));
            }
            let _ = out.flush();
        }
    }
    
    // runs one statement; Flow::Return means a `give` is unwinding to its function call
    pub fn execute(&mut self, stmt: &Stmt) -> Result<Flow, RuntimeError> {
        match stmt {
            // a drawing produced by a bare statement (like `box(9, 4)`) joins the picture
            Stmt::Expression(e) => {
                if let Value::Drawing(d) = self.eval(e)? {
                    self.picture.push(d);
                }
                Ok(Flow::Normal)
            }

            // `make x = expr`: evaluate first, then bind in the current scope
            Stmt::Make { name, initializer } => {
                self.line = name.line;
                let value = self.eval(initializer)?;
                self.declare(name, value)?;
                Ok(Flow::Normal)
            }

            // `make f(a, b) { ... }`: the function captures the scope it is declared in,
            // and is bound there afterward, so it can call itself
            Stmt::Function { name, params, body } => {
                self.line = name.line;
                let function = UserFunction::new(
                    name.lexeme.clone(),
                    params.clone(),
                    body.clone(),
                    Rc::clone(&self.env),
                );
                self.declare(name, Value::Function(Rc::new(function)))?;
                Ok(Flow::Normal)
            }

            // `x = expr`: updates the nearest existing binding, never creates one
            Stmt::Assign { name, value } => {
                self.line = name.line;
                let value = self.eval(value)?;
                let result = self.env.borrow_mut().assign(&name.lexeme, value);
                match result {
                    Ok(()) => Ok(Flow::Normal),
                    Err(AssignError::Undefined) => Err(RuntimeError::new(
                        name,
                        &format!("Undefined variable '{}'.", name.lexeme),
                    )),
                    Err(AssignError::Reserved) => Err(RuntimeError::new(
                        name,
                        &format!("Cannot assign to '{}': it is a built-in.", name.lexeme),
                    )),
                }
            }

            // any value can be a condition: only nil and false are falsey
            Stmt::If { condition, then_branch, else_branch } => {
                if self.eval(condition)?.is_truthy() {
                    self.execute_block(then_branch)
                } else if let Some(else_branch) = else_branch {
                    self.execute_block(else_branch)
                } else {
                    Ok(Flow::Normal)
                }
            }

            // the condition is re-evaluated before every pass
            Stmt::While { condition, body } => {
                while self.eval(condition)?.is_truthy() {
                    if let Flow::Return(value) = self.execute_block(body)? {
                        return Ok(Flow::Return(value));
                    }
                }
                Ok(Flow::Normal)
            }

            // the count is evaluated once, before the first pass, and must be a whole number >= 0
            Stmt::Rep { count, body } => {
                let times = match self.eval(count)? {
                    Value::Number(n) if n.is_finite() && n >= 0.0 && n.fract() == 0.0 => n as u64,
                    _ => return Err(self.error_here("rep count must be a whole number, 0 or more.")),
                };
                for _ in 0..times {
                    if let Flow::Return(value) = self.execute_block(body)? {
                        return Ok(Flow::Return(value));
                    }
                }
                Ok(Flow::Normal)
            }

            // a bare { ... } gets its own scope
            Stmt::Block(statements) => self.execute_block(statements),

            // `give [expr]`: a bare give sends nil
            Stmt::Give { keyword, value } => {
                self.line = keyword.line;
                let value = match value {
                    Some(e) => self.eval(e)?,
                    None => Value::Nil,
                };
                Ok(Flow::Return(value))
            }

            // `say` adds the value to the picture as text; it ignores the pen and the color
            Stmt::Say(e) => {
                let text = self.eval(e)?.to_string();
                let rows = text
                    .split('\n')
                    .map(|line| line.chars().map(|ch| Cell { ch, color: None }).collect())
                    .collect();
                self.picture.push(Drawing::new(rows));
                Ok(Flow::Normal)
            }

            // the pen is exactly one character
            Stmt::Pen(e) => match self.eval(e)? {
                Value::Str(s) if s.chars().count() == 1 => {
                    self.pen = s.chars().next().unwrap_or('*');
                    Ok(Flow::Normal)
                }
                _ => Err(self.error_here("pen needs a string of exactly one character.")),
            },

            // `gap` adds one blank line to the picture
            Stmt::Gap => {
                self.picture.push(Drawing::new(vec![Vec::new()]));
                Ok(Flow::Normal)
            }
        }
    }

    // runs statements in a new child scope of the current one
    fn execute_block(&mut self, statements: &[Stmt]) -> Result<Flow, RuntimeError> {
        let child = Rc::new(RefCell::new(Environment::with_enclosing(Rc::clone(&self.env))));
        self.execute_in(statements, child)
    }

    // runs statements in the given scope, then ALWAYS goes back to the previous scope.
    // the restore happens on normal finish, on `give`, and on an error, so a failed call
    // or block can never leave the interpreter (or the REPL) stuck in a dead scope.
    // used by blocks and, with a fresh call scope, by user functions
    pub fn execute_in(
        &mut self,
        statements: &[Stmt],
        env: Rc<RefCell<Environment>>,
    ) -> Result<Flow, RuntimeError> {
        let previous = std::mem::replace(&mut self.env, env);
        let result = self.run_statements(statements);
        self.env = previous; // no `?` before this line
        result
    }

    // stops at the first statement that errors or gives
    fn run_statements(&mut self, statements: &[Stmt]) -> Result<Flow, RuntimeError> {
        for stmt in statements {
            match self.execute(stmt)? {
                Flow::Normal => {}
                returned => return Ok(returned),
            }
        }
        Ok(Flow::Normal)
    }

    // binds a name in the current scope; built-in names are reserved
    fn declare(&mut self, name: &Token, value: Value) -> Result<(), RuntimeError> {
        let result = self.env.borrow_mut().define(&name.lexeme, value);
        result.map_err(|err| match err {
            DefineError::Reserved => RuntimeError::new(
                name,
                &format!("Cannot declare '{}': it is a built-in.", name.lexeme),
            ),
        })
    }

    // an error for places where the AST carries no token: uses the last line seen
    fn error_here(&self, message: &str) -> RuntimeError {
        let token = Token::new(TokenType::Eof, String::new(), Literal::None, self.line);
        RuntimeError::new(&token, message)
    }

    // evaluation of the expression from the inside out
    // if something fails, return the error instead of printing it here
    pub fn eval(&mut self, expr: &Expr) -> EvalResult {
        match expr {
            // the scanner already gave the value, so just convert it
            Expr::Literal(literal) => Ok(Value::from_literal(literal)),
            Expr::Bool(b) => Ok(Value::Bool(*b)),
            Expr::Nil => Ok(Value::Nil),

            // the parser already handled the parentheses, so just evaluate what is inside
            Expr::Grouping { expression } => self.eval(expression),

            Expr::Unary { operator, right } => self.eval_unary(operator, right),

            Expr::Binary { left, operator, right } => {
                // evaluate left first so its error is reported first
                let left = self.eval(left)?;
                let right = self.eval(right)?;
                self.line = operator.line;
                binary(operator, left, right)
            }

            Expr::Logical { left, operator, right } => self.eval_logical(left, operator, right),

            // lookup: this scope, then outward; an undefined name is a runtime error
            Expr::Variable { name } => {
                self.line = name.line;
                let found = self.env.borrow().get(&name.lexeme);
                match found {
                    Some(value) => Ok(value),
                    None => Err(RuntimeError::new(
                        name,
                        &format!("Undefined variable '{}'.", name.lexeme),
                    )),
                }
            }

            // callee first, then arguments left to right, then the call itself
            Expr::Call { callee, paren, arguments } => {
                let callee = self.eval(callee)?;
                let mut args = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    args.push(self.eval(argument)?);
                }
                self.line = paren.line;

                match callee {
                    Value::Function(function) => {
                        // the arity check lives here, once, so no callable repeats it
                        if args.len() != function.arity() {
                            return Err(RuntimeError::new(
                                paren,
                                &format!(
                                    "Expected {} arguments but got {}.",
                                    function.arity(),
                                    args.len()
                                ),
                            ));
                        }
                        // natives raise errors with line 0 (they never see the call site),
                        // so give those the line of the call; errors from inside a user
                        // function already carry their own line and are left alone
                        function.call(self, args).map_err(|mut err| {
                            if err.token.line == 0 {
                                err.token.line = paren.line;
                            }
                            err
                        })
                    }
                    _ => Err(RuntimeError::new(paren, "Can only call functions.")),
                }
            }
        }
    }

    // `-` needs a number; `not` works on any value (only nil and false are falsey)
    fn eval_unary(&mut self, operator: &Token, right: &Expr) -> EvalResult {
        let value = self.eval(right)?;
        self.line = operator.line;
        match operator.token_type {
            TokenType::Minus => match value {
                Value::Number(n) => Ok(Value::Number(-n)),
                _ => Err(RuntimeError::new(operator, "Operand must be a number.")),
            },
            TokenType::Not => Ok(Value::Bool(!value.is_truthy())),
            _ => Err(RuntimeError::new(operator, "Unknown unary operator.")),
        }
    }

    // short-circuit logical operators return one of their operands:
    // `or` stops on a truthy left, `and` stops on a falsey left
    fn eval_logical(&mut self, left: &Expr, operator: &Token, right: &Expr) -> EvalResult {
        let left = self.eval(left)?;
        let short_circuits = match operator.token_type {
            TokenType::Or => left.is_truthy(),
            TokenType::And => !left.is_truthy(),
            _ => return Err(RuntimeError::new(operator, "Unknown logical operator.")),
        };
        if short_circuits {
            Ok(left)
        } else {
            self.eval(right)
        }
    }
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

// keeps binary operator handling in one place so type checking stays consistent
fn binary(operator: &Token, left: Value, right: Value) -> EvalResult {
    match operator.token_type {
        TokenType::Plus => add(operator, left, right),

        TokenType::Minus => numeric(operator, &left, &right, |a, b| Value::Number(a - b)),
        TokenType::Star => numeric(operator, &left, &right, |a, b| Value::Number(a * b)),
        // zero is checked first so it gets its own error instead of inf/NaN
        TokenType::Slash => divide(operator, &left, &right, "Division by zero.", |a, b| a / b),
        // `%` keeps the left operand's sign for the remainder
        TokenType::Percent => divide(operator, &left, &right, "Modulo by zero.", |a, b| a % b),

        // equality works on any pair of types; different types are simply not equal
        // (1 == "1" is false, not an error), so there is no type check here
        TokenType::EqualEqual => Ok(Value::Bool(left.is_equal(&right))),
        TokenType::BangEqual => Ok(Value::Bool(!left.is_equal(&right))),

        // ordering only makes sense for numbers, so non-number operands are errors
        TokenType::Less => numeric(operator, &left, &right, |a, b| Value::Bool(a < b)),
        TokenType::LessEqual => numeric(operator, &left, &right, |a, b| Value::Bool(a <= b)),
        TokenType::Greater => numeric(operator, &left, &right, |a, b| Value::Bool(a > b)),
        TokenType::GreaterEqual => numeric(operator, &left, &right, |a, b| Value::Bool(a >= b)),

        // return an error here because these operators are not ready yet
        _ => Err(RuntimeError::new(
            operator,
            &format!("Operator '{}' is not supported yet.", operator.lexeme),
        )),
    }
}

// `+` adds two numbers or joins two strings
fn add(operator: &Token, left: Value, right: Value) -> EvalResult {
    match (&left, &right) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
        (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{}{}", a, b))),
        // reject mixed types instead of converting them automatically
        _ => Err(RuntimeError::new(
            operator,
            "Operands must be two numbers or two strings.",
        )),
    }
}

// applies `op` to two numbers, or reports a type error
fn numeric(
    operator: &Token,
    left: &Value,
    right: &Value,
    op: impl FnOnce(f64, f64) -> Value,
) -> EvalResult {
    let (a, b) = nums(operator, left, right)?;
    Ok(op(a, b))
}

// like `numeric`, but a zero right operand is its own runtime error
fn divide(
    operator: &Token,
    left: &Value,
    right: &Value,
    zero_message: &str,
    op: impl FnOnce(f64, f64) -> f64,
) -> EvalResult {
    let (a, b) = nums(operator, left, right)?;
    if b == 0.0 {
        return Err(RuntimeError::new(operator, zero_message));
    }
    Ok(Value::Number(op(a, b)))
}

// shared type checks for operators that only accept numbers
fn nums(operator: &Token, left: &Value, right: &Value) -> Result<(f64, f64), RuntimeError> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => Ok((*a, *b)),
        _ => Err(RuntimeError::new(operator, "Operands must be numbers.")),
    }
}