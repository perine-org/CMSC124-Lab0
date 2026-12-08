use crate::callable::Callable;
use crate::draw;
use crate::environment::Environment;
use crate::interpreter::{Frame, Interpreter, RuntimeError};
use crate::token::{Literal, Token, TokenType};
use crate::value::{Cell, Color, Drawing, Value};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

// the biggest width, height or radius a shape can have
const MAX_SIZE: usize = 10_000;

// a built-in body receives two things: 
// 1. gets the interpreter (for the pen, color and picture) 
// 2. the list of values u passed in
type NativeBody = fn(&mut Interpreter, &[Value]) -> Result<Value, String>;

// a function implemented in Rust
pub struct NativeFunction {
    name: &'static str, // the function name
    arity: usize, // how many values are passed into it
    func: NativeBody, // and the code that runs
}

// how the built in functions run
impl Callable for NativeFunction {
    fn arity(&self) -> usize { self.arity }


    // receives the interpreter and the list of values that u passed
    fn call(&self, interp: &mut Interpreter, args: Vec<Value>) -> Result<Value, RuntimeError> {
        (self.func)(interp, &args).map_err(|msg| {
            let tok = Token::new(TokenType::Eof, self.name.to_string(), Literal::None, 0);
            RuntimeError::new(&tok, &msg) // either work and returned a results or the function 
        })
    }

    fn name(&self) -> String { self.name.to_string() }
}

// ---------------------------------------------------------------------------
// argument helpers
// ---------------------------------------------------------------------------

// a size argument: whole number, 1 to 10,000
fn size(args: &[Value], i: usize, func: &str, what: &str) -> Result<usize, String> {
    args[i].as_whole(1, MAX_SIZE).ok_or_else(|| {
        format!("{}: {} must be a whole number from 1 to {}.", func, what, MAX_SIZE)
    })
}

// shapes are drawn with the current pen character and color
fn pen_cell(interp: &Interpreter) -> Cell {
    Cell { ch: interp.pen, color: interp.color }
}

// a drawing, or a string (which becomes a one-row text shape)
fn drawing_arg(value: &Value, func: &str) -> Result<Drawing, String> {
    match value {
        Value::Drawing(d) => Ok(d.clone()),
        Value::Str(s) => Ok(Drawing::from_text(s)),
        other => Err(format!(
            "{}: expected a drawing or a string, got {}.",
            func,
            other.type_name()
        )),
    }
}

// turns the text into red or depending on the hex code
fn color_arg(value: &Value, func: &str) -> Result<Color, String> {
    match value {
        Value::Str(name) => Color::parse(name).ok_or_else(|| {
            format!(
                "{}: unknown color '{}'. Use black, red, green, yellow, blue, magenta, cyan or white.",
                func, name
            )
        }),
        other => Err(format!("{}: color must be a string, got {}.", func, other.type_name())),
    }
}

// ---------------------------------------------------------------------------
// shapes
// ---------------------------------------------------------------------------

// horizontal line
fn f_line(i: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let n = size(a, 0, "line", "width")?;
    Ok(Value::Drawing(draw::line(n, pen_cell(i))))
}

// hollow rectangle
fn f_box(i: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let w = size(a, 0, "box", "width")?;
    let h = size(a, 1, "box", "height")?;
    Ok(Value::Drawing(draw::hollow_box(w, h, pen_cell(i))))
}

// solid rectangle
fn f_fill(i: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let w = size(a, 0, "fill", "width")?;
    let h = size(a, 1, "fill", "height")?;
    Ok(Value::Drawing(draw::solid_box(w, h, pen_cell(i))))
}

// solid triangle
fn f_tri(i: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let h = size(a, 0, "tri", "height")?;
    Ok(Value::Drawing(draw::triangle(h, pen_cell(i))))
}
// solid circle
fn f_disc(i: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let r = size(a, 0, "disc", "radius")?;
    Ok(Value::Drawing(draw::disc(r, pen_cell(i))))
}

// pad(n): columns 0 to 10,000
fn f_pad(_: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let n = a[0]
        .as_whole(0, MAX_SIZE)
        .ok_or_else(|| format!("pad: columns must be a whole number from 0 to {}.", MAX_SIZE))?;
    Ok(Value::Drawing(draw::pad(n)))
}

// ---------------------------------------------------------------------------
// layout and color
// ---------------------------------------------------------------------------

// first above second
fn f_stack(_: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let top = drawing_arg(&a[0], "stack")?;
    let bottom = drawing_arg(&a[1], "stack")?;
    Ok(Value::Drawing(draw::stack_all(&[top, bottom])))
}

// first left then second
fn f_row(_: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let left = drawing_arg(&a[0], "row")?;
    let right = drawing_arg(&a[1], "row")?;
    Ok(Value::Drawing(draw::row(&left, &right)))
}

// paint(d, name): gives a colored copy of a drawing but the original drawing is unchanged
fn f_paint(_: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let drawing = drawing_arg(&a[0], "paint")?;
    let color = color_arg(&a[1], "paint")?;
    Ok(Value::Drawing(drawing.painted(color)))
}

// color(name): sets the active color for shapes made after this, "off" clears it
fn f_color(i: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    if let Value::Str(s) = &a[0] {
        if s == "off" {
            i.color = None;
            return Ok(Value::Nil);
        }
    }
    i.color = Some(color_arg(&a[0], "color")?);
    Ok(Value::Nil)
}

// ---------------------------------------------------------------------------
// animation
// ---------------------------------------------------------------------------

// frame(): ends the current picture and starts a new one (top level only)
fn f_frame(i: &mut Interpreter, _: &[Value]) -> Result<Value, String> {
    if i.call_depth > 0 {
        return Err("frame() can only be used at the top level, not inside a function.".to_string());
    }
    let shapes = std::mem::take(&mut i.picture);
    i.frames.push(Frame { shapes, delay_ms: 100 });
    Ok(Value::Nil)
}

// delay(ms): how long the most recent frame stays on screen
fn f_delay(i: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    let ms = a[0]
        .as_whole(0, 3_600_000)
        .ok_or_else(|| "delay: milliseconds must be a whole number from 0 to 3600000.".to_string())?;
    match i.frames.last_mut() {
        Some(frame) => {
            frame.delay_ms = ms as u64;
            Ok(Value::Nil)
        }
        None => Err("delay() must come after a frame().".to_string()),
    }
}

// ---------------------------------------------------------------------------
// values
// ---------------------------------------------------------------------------

// str(v): any value as a string, using the same text `say` would show
fn f_str(_: &mut Interpreter, a: &[Value]) -> Result<Value, String> {
    Ok(Value::Str(a[0].to_string()))
}

// clock(): seconds as a number
fn f_clock(_: &mut Interpreter, _: &[Value]) -> Result<Value, String> {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "System clock is before 1970.".to_string())?
        .as_secs_f64();
    Ok(Value::Number(secs))
}

// registers every built-in in the global scope. built-in names are reserved, so this
// uses define_builtin; `make box = 3` and `box = 3` are rejected by define()/assign()
pub fn define_all(env: &mut Environment) {
    let natives = [
        NativeFunction { name: "line", arity: 1, func: f_line },
        NativeFunction { name: "box", arity: 2, func: f_box },
        NativeFunction { name: "fill", arity: 2, func: f_fill },
        NativeFunction { name: "tri", arity: 1, func: f_tri },
        NativeFunction { name: "disc", arity: 1, func: f_disc },
        NativeFunction { name: "pad", arity: 1, func: f_pad },
        NativeFunction { name: "stack", arity: 2, func: f_stack },
        NativeFunction { name: "row", arity: 2, func: f_row },
        NativeFunction { name: "paint", arity: 2, func: f_paint },
        NativeFunction { name: "color", arity: 1, func: f_color },
        NativeFunction { name: "str", arity: 1, func: f_str },
        NativeFunction { name: "clock", arity: 0, func: f_clock },
        NativeFunction { name: "frame", arity: 0, func: f_frame },
        NativeFunction { name: "delay", arity: 1, func: f_delay },
    ];
    for n in natives {
        env.define_builtin(n.name, Value::Function(Rc::new(n)));
    }
}