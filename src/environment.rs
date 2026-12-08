use crate::value::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// built-in function names are reserved: `make line = 3` and `line = 3` must fail
// (design notes: "All built-in names are reserved and cannot be declared with make")
pub const BUILTINS: &[&str] = &[
    "line", "box", "fill", "tri", "disc", "pad", "stack", "row",
    "paint", "color", "str", "clock", "frame", "delay",
];

pub fn is_builtin(name: &str) -> bool {
    BUILTINS.contains(&name)
}

// why a `make` failed; the interpreter turns this into a runtime error (exit 70)
#[derive(Debug, PartialEq)]
pub enum DefineError {
    Reserved,
}

// why an assignment failed; the interpreter turns these into runtime errors (exit 70)
#[derive(Debug, PartialEq)]
pub enum AssignError {
    Undefined,
    Reserved,
}

// one scope's bindings; `enclosing` links to the outer scope
// (used by `{ }` blocks, `if`/`while`/`rep` bodies, and function calls/closures)
// every variable is mutable and can hold any value (dynamic typing), so a binding is just a Value
pub struct Environment {
    values: HashMap<String, Value>,
    enclosing: Option<Rc<RefCell<Environment>>>,
}

impl Environment {
    pub fn new() -> Self {
        Environment { values: HashMap::new(), enclosing: None }
    }

    // makes a child scope whose lookups fall back to `enclosing`
    // (blocks, loop bodies, and function call frames whose parent is the function's closure)
    pub fn with_enclosing(enclosing: Rc<RefCell<Environment>>) -> Self {
        Environment { values: HashMap::new(), enclosing: Some(enclosing) }
    }

    // `make name = value` or `make name(params) { ... }`: creates a binding in this scope.
    // redeclaring a name in the same scope replaces it; a reserved built-in name is refused
    pub fn define(&mut self, name: &str, value: Value) -> Result<(), DefineError> {
        if is_builtin(name) {
            return Err(DefineError::Reserved);
        }
        self.values.insert(name.to_string(), value);
        Ok(())
    }

    // startup only: binds a built-in, bypassing the reserved-name check that define() enforces.
    // this is the one way a reserved name gets a value (see native::define_all)
    pub fn define_builtin(&mut self, name: &str, value: Value) {
        debug_assert!(is_builtin(name), "'{}' is missing from BUILTINS", name);
        self.values.insert(name.to_string(), value);
    }

    // looks in this scope, then outward; None = undefined
    pub fn get(&self, name: &str) -> Option<Value> {
        if let Some(value) = self.values.get(name) {
            return Some(value.clone());
        }
        match &self.enclosing {
            Some(outer) => outer.borrow().get(name),
            None => None,
        }
    }

    // `name = value`: updates the nearest existing binding; never creates one.
    // fails if the name is reserved or was never declared with `make`
    pub fn assign(&mut self, name: &str, value: Value) -> Result<(), AssignError> {
        if is_builtin(name) {
            return Err(AssignError::Reserved);
        }
        if let Some(slot) = self.values.get_mut(name) {
            *slot = value;
            return Ok(());
        }
        match &self.enclosing {
            Some(outer) => outer.borrow_mut().assign(name, value),
            None => Err(AssignError::Undefined),
        }
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}