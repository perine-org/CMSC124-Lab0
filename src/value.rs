#![allow(dead_code)]

use crate::callable::Callable;
use crate::token::Literal;
use std::fmt;
use std::rc::Rc;

// the spelling of nil when a value is printed
pub const NIL: &str = "nil";

// ---------------------------------------------------------------------------
// colors
// ---------------------------------------------------------------------------

// the eight named colors from the design notes, plus Rgb for "#rrggbb" strings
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
    // turns a color name (or "#rrggbb") into a Color; None = not a color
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

    fn from_hex(text: &str) -> Option<Color> {
        let hex = text.strip_prefix('#')?;
        if hex.len() != 6 || !hex.is_ascii() {
            return None;
        }
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(Color::Rgb(r, g, b))
    }

    // the terminal escape that switches the text color to this one
    pub fn ansi_code(&self) -> String {
        match self {
            Color::Black => "\x1b[30m".to_string(),
            Color::Red => "\x1b[31m".to_string(),
            Color::Green => "\x1b[32m".to_string(),
            Color::Yellow => "\x1b[33m".to_string(),
            Color::Blue => "\x1b[34m".to_string(),
            Color::Magenta => "\x1b[35m".to_string(),
            Color::Cyan => "\x1b[36m".to_string(),
            Color::White => "\x1b[37m".to_string(),
            Color::Rgb(r, g, b) => format!("\x1b[38;2;{};{};{}m", r, g, b),
        }
    }
}

// ---------------------------------------------------------------------------
// drawings
// ---------------------------------------------------------------------------

// one character position in a drawing; color None = the terminal's default
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub color: Option<Color>,
}

// a drawing is a grid of cells, row by row, top to bottom
// (rows can differ in length; width() is the longest one)
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    pub rows: Vec<Vec<Cell>>,
}

impl Drawing {
    pub fn new(rows: Vec<Vec<Cell>>) -> Drawing {
        Drawing { rows }
    }

    // a string passed to stack or row becomes a one-row text shape (no color)
    pub fn from_text(text: &str) -> Drawing {
        let row = text.chars().map(|ch| Cell { ch, color: None }).collect();
        Drawing { rows: vec![row] }
    }

    pub fn height(&self) -> usize {
        self.rows.len()
    }

    pub fn width(&self) -> usize {
        self.rows.iter().map(|row| row.len()).max().unwrap_or(0)
    }

    // a colored copy: every visible (non-space) cell takes the color, the original is untouched
    pub fn painted(&self, color: Color) -> Drawing {
        let rows = self
            .rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| {
                        if cell.ch == ' ' {
                            *cell
                        } else {
                            Cell { ch: cell.ch, color: Some(color) }
                        }
                    })
                    .collect()
            })
            .collect();
        Drawing { rows }
    }
}

// plain text view of a drawing (colors are applied later, when the picture is rendered)
impl fmt::Display for Drawing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, row) in self.rows.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            for cell in row {
                write!(f, "{}", cell.ch)?;
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// values
// ---------------------------------------------------------------------------

// represents the values that expressions can produce during evaluation
#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    Str(String),
    Bool(bool),
    Nil,
    Drawing(Drawing),
    // Rc so copying a function value (passing it around) doesn't copy its body.
    // user functions and built-ins both implement Callable
    Function(Rc<dyn Callable>),
}

// equality for == and !=: same type and same contents; two functions are equal only if
// they are the very same function object. written by hand because Rc<dyn Callable> can't derive it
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

impl Value {
    // matched each literal so its value is kept without changing it
    pub fn from_literal(literal: &Literal) -> Value {
        match literal {
            Literal::Number(n) => Value::Number(*n),
            Literal::Str(s) => Value::Str(s.clone()),
            // 'None' has no value, so it is treated as nil here
            Literal::None => Value::Nil,
        }
    }

    // only nil and false are falsey; every number, string, drawing and function is truthy
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Nil => false,
            Value::Bool(b) => *b,
            _ => true,
        }
    }

    // used for == and !=; different types don't match, so 1 == "1" is false,
    // and NaN doesn't equal itself
    pub fn is_equal(&self, other: &Value) -> bool {
        self == other
    }

    // the name used in error messages ("expected a drawing, got a string")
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

    // a whole number within min..=max (the "sizes must be 1 to 10,000" rule); None otherwise
    pub fn as_whole(&self, min: usize, max: usize) -> Option<usize> {
        match self {
            Value::Number(n) if n.is_finite() && n.fract() == 0.0 && *n >= 0.0 => {
                let whole = *n as usize;
                if whole >= min && whole <= max {
                    Some(whole)
                } else {
                    None
                }
            }
            _ => None,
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
            Value::Function(func) => write!(f, "<fn {}>", func.name()),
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
        "0".to_string() // both zero forms print as `0`
    } else {
        format!("{}", n)
    }
}