use crate::ast::Stmt;
use crate::token::Literal;
use std::fmt;
use std::rc::Rc;

// the spelling of nil, shared so every place prints it the same way
pub const NIL: &str = "nil";

// a color: one of the eight named colors, or any hex color such as "#ff8800"
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Color {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    Rgb(u8, u8, u8),
}

impl Color {
    // accepts a color name (red) or a hex code (#ff8800 or the short form #f80, any case).
    // None for anything else, so the caller can report it
    pub fn parse(text: &str) -> Option<Color> {
        match text {
            "black" => Some(Color::Black),
            "red" => Some(Color::Red),
            "green" => Some(Color::Green),
            "yellow" => Some(Color::Yellow),
            "blue" => Some(Color::Blue),
            "magenta" => Some(Color::Magenta),
            "cyan" => Some(Color::Cyan),
            "white" => Some(Color::White),
            _ => Color::from_hex(text),
        }
    }

    // "#rrggbb" or "#rgb" (each digit doubled, so #f80 is #ff8800)
    fn from_hex(text: &str) -> Option<Color> {
        let digits = text.strip_prefix('#')?;
        // is_ascii_hexdigit also keeps non-ASCII text out, so slicing below is safe
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        match digits.len() {
            6 => {
                let r = u8::from_str_radix(&digits[0..2], 16).ok()?;
                let g = u8::from_str_radix(&digits[2..4], 16).ok()?;
                let b = u8::from_str_radix(&digits[4..6], 16).ok()?;
                Some(Color::Rgb(r, g, b))
            }
            3 => {
                let r = u8::from_str_radix(&digits[0..1], 16).ok()? * 17;
                let g = u8::from_str_radix(&digits[1..2], 16).ok()? * 17;
                let b = u8::from_str_radix(&digits[2..3], 16).ok()? * 17;
                Some(Color::Rgb(r, g, b))
            }
            _ => None,
        }
    }

    // the ANSI code for this color as terminal text: named colors use the
    // standard 30-37 codes, hex colors use 24-bit color (38;2;r;g;b)
    pub fn ansi_code(&self) -> String {
        match self {
            Color::Black => "30".to_string(),
            Color::Red => "31".to_string(),
            Color::Green => "32".to_string(),
            Color::Yellow => "33".to_string(),
            Color::Blue => "34".to_string(),
            Color::Magenta => "35".to_string(),
            Color::Cyan => "36".to_string(),
            Color::White => "37".to_string(),
            Color::Rgb(r, g, b) => format!("38;2;{};{};{}", r, g, b),
        }
    }
}

// a named color prints as its name, a hex color as "#rrggbb"
impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Color::Black => write!(f, "black"),
            Color::Red => write!(f, "red"),
            Color::Green => write!(f, "green"),
            Color::Yellow => write!(f, "yellow"),
            Color::Blue => write!(f, "blue"),
            Color::Magenta => write!(f, "magenta"),
            Color::Cyan => write!(f, "cyan"),
            Color::White => write!(f, "white"),
            Color::Rgb(r, g, b) => write!(f, "#{:02x}{:02x}{:02x}", r, g, b),
        }
    }
}

// one character of a drawing and the color it was drawn in (None = no color)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub color: Option<Color>,
}

// a picture: rows of cells. Drawings are plain values, so every layout or
// color operation builds a new Drawing and leaves its inputs unchanged.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    pub rows: Vec<Vec<Cell>>,
}

impl Drawing {
    pub fn new(rows: Vec<Vec<Cell>>) -> Drawing {
        Drawing { rows }
    }

    // a string passed to stack or row becomes a one-row text shape
    pub fn from_text(text: &str) -> Drawing {
        let row = text.chars().map(|ch| Cell { ch, color: None }).collect();
        Drawing { rows: vec![row] }
    }

    pub fn height(&self) -> usize {
        self.rows.len()
    }

    // the widest row, since rows can have different lengths
    pub fn width(&self) -> usize {
        self.rows.iter().map(|r| r.len()).max().unwrap_or(0)
    }

    // a colored copy (paint): every character takes the new color
    pub fn painted(&self, color: Color) -> Drawing {
        let rows = self
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| Cell { ch: cell.ch, color: Some(color) })
                    .collect()
            })
            .collect();
        Drawing { rows }
    }
}

// a drawing prints as its characters, one row per line (colors are applied
// when the picture is shown, not when it is converted to text)
impl fmt::Display for Drawing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, row) in self.rows.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            let line: String = row.iter().map(|cell| cell.ch).collect();
            write!(f, "{}", line)?;
        }
        Ok(())
    }
}

// something callable: a function made with `make f(...) { ... }`, or a built-in
#[derive(Debug)]
pub enum Function {
    User {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    // built-ins are looked up by name when called (box, row, paint, ...)
    Builtin(&'static str),
}

impl Function {
    pub fn name(&self) -> &str {
        match self {
            Function::User { name, .. } => name,
            Function::Builtin(name) => name,
        }
    }

    // how many arguments a user function expects (built-ins check their own)
    pub fn arity(&self) -> Option<usize> {
        match self {
            Function::User { params, .. } => Some(params.len()),
            Function::Builtin(_) => None,
        }
    }
}

// represents the values that expressions can produce during evaluation
#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    Str(String),
    Bool(bool),
    Nil,
    Drawing(Drawing),
    // Rc so copying a function value (passing it around) doesn't copy its body
    Function(Rc<Function>),
}

impl Value {
    // matched each literal so I can keep its value without changing it.
    // true, false and nil are their own Expr nodes, so a Literal is only a number or string
    pub fn from_literal(literal: &Literal) -> Value {
        match literal {
            Literal::Number(n) => Value::Number(*n),
            Literal::Str(s) => Value::Str(s.clone()),
            // 'None' has no value, so I treat it as nil here.
            Literal::None => Value::Nil,
        }
    }

    // defines how each runtime value behaves when used as a boolean
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Nil => false,          // nil is falsey
            Value::Bool(b) => *b,         // true is truthy, false is falsey
            Value::Number(_) => true,     // every number is truthy, even 0
            Value::Str(_) => true,        // every string is truthy, even ""
            Value::Drawing(_) => true,    // every drawing is truthy
            Value::Function(_) => true,   // every function is truthy
        }
    }

    // used for == and !=; different types don't match
    // so 1 == "1" is false, and NaN doesn't equal itself
    pub fn is_equal(&self, other: &Value) -> bool {
        self == other
    }

    // the type's name for runtime errors, e.g. "expected a number, got a string"
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Number(_) => "number",
            Value::Str(_) => "string",
            Value::Bool(_) => "bool",
            Value::Nil => "nil",
            Value::Drawing(_) => "drawing",
            Value::Function(_) => "function",
        }
    }

    // for sizes and counts: a whole number between min and max (inclusive), else None.
    // e.g. box(w, h) takes 1..=10000, pad(n) takes 0..=10000, rep takes 0 or more
    pub fn as_whole(&self, min: usize, max: usize) -> Option<usize> {
        match self {
            Value::Number(n) if n.fract() == 0.0 && *n >= min as f64 && *n <= max as f64 => {
                Some(*n as usize)
            }
            _ => None,
        }
    }
}

// compared by hand because functions can't derive it: a function equals only itself
impl PartialEq for Value {
    fn eq(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Number(a), Value::Number(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Nil, Value::Nil) => true,
            (Value::Drawing(a), Value::Drawing(b)) => a == b,
            (Value::Function(a), Value::Function(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", format_number(*n)),
            Value::Str(s) => write!(f, "{}", s),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Nil => write!(f, "{}", NIL),
            Value::Drawing(d) => write!(f, "{}", d),
            Value::Function(func) => match &**func {
                Function::User { name, .. } => write!(f, "<fn {}>", name),
                Function::Builtin(name) => write!(f, "<builtin {}>", name),
            },
        }
    }
}

// keeps number output consistent across the interpreter
fn format_number(n: f64) -> String {
    if n.is_nan() {
        "NaN".to_string()
    } else if n.is_infinite() {
        if n > 0.0 { "Infinity".to_string() } else { "-Infinity".to_string() }
    } else if n == 0.0 {
        "0".to_string() // both zero forms to print as `0`.
    } else {
        format!("{}", n)
    }
}