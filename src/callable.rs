use crate::ast::Stmt;
use crate::environment::Environment;
use crate::interpreter::{Flow, Interpreter, RuntimeError};
use crate::token::Token;
use crate::value::Value;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

// anything that can be called: user functions (`make f(a, b) { ... }`) and built-ins (see native.rs).
// the call site checks arity() once, so no implementation repeats that check
pub trait Callable {
    // how many arguments a call must pass
    fn arity(&self) -> usize;

    // runs the callable with already-evaluated arguments and returns its result
    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<Value>) -> Result<Value, RuntimeError>;

    // used when the function is printed or shown in debug output
    fn name(&self) -> String;
}

// lets `Value` derive Debug while holding an Rc<dyn Callable>
impl fmt::Debug for dyn Callable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<fn {}>", self.name())
    }
}

// a function declared in the program: its code plus the scope it was declared in
pub struct UserFunction {
    name: String,
    params: Vec<Token>,
    body: Vec<Stmt>,
    // the environment where the declaration ran (NOT the call site), so the body
    // sees the names around where it was written
    closure: Rc<RefCell<Environment>>,
}

impl UserFunction {
    pub fn new(
        name: String,
        params: Vec<Token>,
        body: Vec<Stmt>,
        closure: Rc<RefCell<Environment>>,
    ) -> Self {
        UserFunction { name, params, body, closure }
    }
}

impl Callable for UserFunction {
    fn arity(&self) -> usize {
        self.params.len()
    }

    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<Value>) -> Result<Value, RuntimeError> {
        // a fresh scope for every call, parented to the closure, so calls never share locals
        let env = Rc::new(RefCell::new(Environment::with_enclosing(Rc::clone(&self.closure))));
        for (param, arg) in self.params.iter().zip(arguments) {
            // parameters are local to this call and every variable is reassignable.
            // define() refuses reserved built-in names (`make f(box) { }`), so surface that as a runtime error
            if env.borrow_mut().define(&param.lexeme, arg).is_err() {
                return Err(RuntimeError::new(
                    param,
                    &format!("Cannot use built-in name '{}' as a parameter.", param.lexeme),
                ));
            }
        }

        // track depth so frame() can refuse to run inside a function
        interpreter.call_depth += 1;
        let result = interpreter.execute_in(&self.body, env);
        interpreter.call_depth -= 1;

        match result? {
            // `give` inside the function stopped the body and sent a value back here
            // (a bare `give` sends nil)
            Flow::Return(value) => Ok(value),
            // reaching the end of the function without `give` produces `nil`
            Flow::Normal => Ok(Value::Nil),
        }
    }

    fn name(&self) -> String {
        self.name.clone()
    }
}