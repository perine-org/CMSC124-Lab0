# ArtLang

## Creators

- Erine Lourdes L. Medalla (e-rine)
- Percie Louise Y. Samaniego (perky-boo25)

## Overview

ArtLang is a small programming language for drawing ASCII art in the terminal. It is built for beginner coders and artists who want to create colorful, animated ASCII art. You can start with `pen` or start with a few built-in shapes like `box`, `tri`, and `disc`, arrange them with `stack` and `row`, color them with `paint`. To bring a picture to life, split your program into frames and choose how long each one stays on screen, and the frames play one after another like a flipbook producing an animation. Programs stay short and readable, and use simple variables, functions, and loops, so even a beginner can turn a few lines of code into a full animated picture.

## Host language and build

- Host language: Rust
- Version metadata: 1.98.0
- Build: `./build.sh`
- A fresh clone needs the Rust toolchain (`cargo`) installed. Run `./build.sh` once to produce the `./run` executable. 

## Running it

| Command | What it does |
| --- | --- |
| `./run <file>` | Executes a program. |
| `./run --tokenize <file>` | Prints the token stream. |
| `./run --parse <file>` | Prints the parsed tree, one line per statement. |
| `./run --eval <file>` | Runs the program and also prints the value of every bare expression statement, one per line. |
| `./run` | Starts the REPL. Variables persist across lines and bare expressions print their value. |

Exit codes: 0 on success, 65 for a static error (a scanner or parser error, or a file that can't be read), 70 for a runtime error.

## File extension

`.art`

## Lexical structure

### Keywords

| Keyword | Purpose |
|---|---|
| `make` | Declares a variable (`make x = 3`) or a function (`make f(a, b) { ... }`) |
| `give` | Returns a value from a function, or `nil` if no value is given (not allowed outside a function) |
| `if` | Runs a block when the condition is true |
| `else` | Runs a block when the `if` condition is false |
| `while` | Repeats a block while the condition is truthy |
| `rep` | Repeats a block `n` times (`n` is a whole number, 0 or more, evaluated once) |
| `say` | Adds a value to the picture as text, ignoring the pen and color |
| `pen` | Sets the drawing character (exactly one character) |
| `gap` | Adds a blank line to the picture |
| `and` | Logical AND; short-circuits and returns an operand |
| `or` | Logical OR; short-circuits and returns an operand |
| `not` | Logical negation |
| `true` | Boolean literal for true |
| `false` | Boolean literal for false |
| `nil` | Literal for no value |


### Operators

| Operator | Category | Operands | Associativity | Precedence |
|---|---|---|---|---|
| `=` | assignment | binary | none | 1 |
| `or` | logical | binary | left | 2 |
| `and` | logical | binary | left | 3 |
| `==` `!=` | comparison | binary | left | 4 |
| `<` `<=` `>` `>=` | comparison | binary | left | 5 |
| `+` `-` | arithmetic | binary | left | 6 |
| `*` `/` `%` | arithmetic | binary | left | 7 |
| `not` | logical | unary | right | 8 |
| `-` (negation) | arithmetic | unary | right | 8 |
| `( )` call | other | binary | left | 9 |


### Literals

| Kind | Syntax | Produces |
|---|---|---|
| number | `42`, `3.14` (integers and decimals; no leading or trailing dot, so `.5` and `5.` are errors; `12abc` is an error) | `Value::Number(f64)`, e.g. `42` → `42.0` |
| string | `"hello"` (double quotes, one line, escapes `\n`, `\"` and `\\`) | `Value::Str(String)` with escapes already resolved |
| boolean | `true`, `false` | `Value::Bool(bool)` |
| nil | `nil` | `Value::Nil` |


### Identifiers

- Start characters: an ASCII letter (`a-z`, `A-Z`) or `_`
- Continue characters: ASCII letters, digits (`0-9`) or `_`
- Case-sensitive: yes, so `Tower` and `tower` are different names. Keywords and built-ins are lowercase, so `Box` is not the built-in `box`.
- Restrictions:
  - ASCII only, so non-ASCII letters are an "unexpected character" static error (exit 65).
  - Keywords are reserved and cannot be used as names: `make give if else while rep say pen gap and or not true false nil`.
  - Built-in function names are reserved too and cannot be declared with `make`: `line box fill tri disc pad stack row paint color str clock frame delay`.
  - No length limit is specified.

### Comments

- Line comments: `//` to the end of the line (may follow code on the same line)
- Block comments: `/* ... */`, usable inside a line or across several lines
- Nesting: not supported
- Harness note: `comment_prefix` in `tests/lab*/manifest.json` is set to `//`.

## Whitespace and termination

- Whitespace significant: spaces and tabs are discarded and mean nothing. Newlines are significant: a NEWLINE token ends each line that has tokens, and blank or comment-only lines produce none.
- Statement terminator: newline (one statement per line, no semicolons)
- Block delimiters: braces `{ }`. A `{` ends its header line, a `}` starts its own line, and `else` follows the closing brace as `} else {`.
- Grouping delimiters: parentheses `( )`, which are also used for calls

## Token output format

**Input:**

```text
4
```

**Output:**

```text
Token(type=NUMBER, lexeme=4, literal=4.0, line=1)
```

Each field means:

- `type`: the token's type name, such as `NUMBER`, `IDENT` or `NEWLINE`
- `lexeme`: the exact source text the token was scanned from
- `literal`: the parsed value for number and string tokens (`4` becomes `4.0`)
- `line`: the line the token appears on, starting at 1

Frozen as of Lab 1; changes are recorded in the changelog.


## Grammar

```
program      = { statement } EOF ;

statement    = makeStmt | ifStmt | whileStmt | repStmt | blockStmt
             | giveStmt | sayStmt | penStmt | gapStmt | exprOrAssign ;

makeStmt     = "make" IDENT ( "=" expression
             | "(" [ params ] ")" block ) EOL ;
ifStmt       = "if" expression block [ "else" block ] EOL ;
whileStmt    = "while" expression block EOL ;
repStmt      = "rep" expression block EOL ;
blockStmt    = block EOL ;
giveStmt     = "give" [ expression ] EOL ;
sayStmt      = "say" expression EOL ;
penStmt      = "pen" expression EOL ;
gapStmt      = "gap" EOL ;
exprOrAssign = expression [ "=" expression ] EOL ;  (* left of "=" must be IDENT *)

block        = "{" EOL { statement } "}" ;
params       = IDENT { "," IDENT } ;

expression   = or ;
or           = and { "or" and } ;
and          = equality { "and" equality } ;
equality     = comparison { ( "==" | "!=" ) comparison } ;
comparison   = term { ( "<" | "<=" | ">" | ">=" ) term } ;
term         = factor { ( "+" | "-" ) factor } ;
factor       = unary { ( "*" | "/" | "%" ) unary } ;
unary        = ( "not" | "-" ) unary | call ;
call         = primary { "(" [ args ] ")" } ;
args         = expression { "," expression } ;
primary      = NUMBER | STRING | "true" | "false" | "nil"
             | IDENT | "(" expression ")" ;
```

Notes:

- `EOL` means the next token is on a later line or is EOF.
- Simple statements stay on one line. A `{` ends its header line, a `}` starts its own line, and `else` follows the closing brace as `} else {`.
- All binary operators are left-associative. Precedence runs from `or` (loosest) down to `call` (tightest).
- Every drawing command is a call such as `box(9, 4)`, so it parses as an `exprOrAssign` statement.
- Built-in function names (`box`, `row`, `paint` and so on) are `IDENT` tokens, so they need no grammar rules of their own.
- After a syntax error, the parser skips to the next line that can start a statement.
- `give` outside a function is a static error, not a syntax error. The grammar accepts it and a later check rejects it.

## Parse output format

**Input:**

```text
1 + 2 * 3
```

**Output:**

```text
(+ 1.0 (* 2.0 3.0))
```

- Groupings print as: `(group <expr>)`, e.g. `(group (+ 1.0 2.0))`
- Numbers print as: the number with at least one decimal place, e.g. `1.0`, `3.14`

## Semantics

### Values and types

ArtLang supports six runtime value types. Each type determines how values are stored, compared, and displayed by the interpreter.

| Type | Host Representation | Description |
| --- | --- | --- |
| **Number** | `f64` | Handles both whole numbers and decimals. |
| **String** | `String` | Stores text; escape sequences (`\n`, `\"`, `\\`) are resolved during scanning. |
| **Boolean** | `bool` | Represents `true` or `false`. |
| **Nil** | `Value::Nil` | Represents the absence of a value. |
| **Drawing** | `Drawing` (`Vec<Vec<Cell>>`) | Immutable 2D grid of characters with optional colors. |
| **Function** | `Rc<dyn Callable>` | Represents both user-defined functions and built-in functions. |


### Value printing

| Type | Output Format | Example |
| --- | --- | --- |
| **Numbers** | Shortest form without trailing `.0`; `-0` prints as `0`; `NaN`, `Infinity`, `-Infinity` print by name | `5.0` → `5` |
| **Strings** | Printed without quotation marks | `"hi"` → `hi` |
| **Booleans** | Literal text | `true`, `false` |
| **Nil** | Literal text | `nil` |
| **Drawings** | Rendered row by row; plain text when captured, ANSI color codes in a terminal | `###` |
| **Functions** | Tagged name | `<fn tower>`, `<builtin box>` |

---

### Truthiness

ArtLang uses a minimal truthiness rule for conditions and `not`:

- **Falsey:** `false` and `nil` only.
- **Truthy:** everything else — including `0`, `0.0`, `""`, drawings, and functions.

---

### Operator Semantics

#### Evaluation Order
- Operands are always evaluated **left to right**.

#### Arithmetic & String Concatenation
- **Numeric operators (`-`, `*`, `/`, `%`, unary `-`):** accept numbers only.
- **Addition (`+`):** adds two numbers or joins two strings (`"a" + "b"` → `"ab"`).
- **Modulo (`%`):** keeps the sign of the left operand.

#### Comparison & Equality
- **Comparison (`<`, `<=`, `>`, `>=`):** accepts numbers only and returns a boolean.
- **Equality (`==`, `!=`):** works on any two values; mismatched types are never equal (`1 == "1"` → `false`). Functions compare by identity (`Rc::ptr_eq`); drawings compare by cell contents.

#### Type Checking & Zero Errors
Operators never implicitly coerce types. Invalid operand types or zero divisors raise a runtime error (exit code `70`):

| Case | Example | Runtime Error Message |
| --- | --- | --- |
| Mixed `+` | `"a" + 1` | `Operands must be two numbers or two strings.` |
| Non-numeric op / comparison | `"a" < 1` | `Operands must be numbers.` |
| Non-numeric unary `-` | `-"hi"` | `Operand must be a number.` |
| Division by zero | `10 / 0` | `Division by zero.` |
| Modulo by zero | `10 % 0` | `Modulo by zero.` |

---

### Scope and Bindings

ArtLang uses **lexical (static) scoping**,  a variable's visibility is determined by where it is written in the source code.

| Rule | Behavior |
| --- | --- |
| **Scopes** | Every `{ }` block, loop body, and function call creates a new child scope; lookups walk outward and the innermost match wins. |
| **Declaration (`make`)** | Always creates or replaces a binding in the current scope. Requires an initializer (`make x = expr`). Built-in names are reserved and cannot be declared. |
| **Shadowing** | A `make` inside a nested block hides an outer variable with the same name without modifying it; the outer binding returns when the block exits. |
| **Assignment (`=`)** | Updates the nearest existing binding along the scope chain; never creates a new variable. |
| **Undefined names** | Reading or assigning an undeclared name is a runtime error (`Undefined variable 'x'.`, exit code `70`). |
| **Lifetime & binding time** | Bindings are created at runtime. Scopes are always restored on block exit, `give`, or runtime error. Variables captured by a closure live as long as the closure exists. |

---

### Control Flow and Functions

#### Logical Operators (`and`, `or`)
- Both **short-circuit** (the right operand is only evaluated when needed) and return the deciding operand rather than forcing a boolean:
  - `nil or "ok"` → `"ok"`
  - `false and (1 / 0)` → `false` (division is never evaluated)

#### Conditionals (`if` / `else`)
- Every `if` and `else` branch requires `{ }` braces, with `else` directly following `}` as `} else {`, eliminating the dangling-else ambiguity.

#### Loops (`while`, `rep`)
- Each iteration runs its body in a fresh scope, so bindings declared inside the loop are per-iteration while outer bindings remain shared.
- `rep n` evaluates `n` once and requires a whole number `>= 0`.

#### Functions, Closures & Return Statement (give)
- Functions are **first-class values** that capture their defining lexical scope and create a fresh scope on each call.
- A function with no `give` (or a bare `give`) returns `nil`.
- `give` inside nested blocks, conditionals, or loops unwinds immediately to the enclosing function call.
- `give` outside a function is a **static error** (exit code `65`).
- Calling with the wrong argument count (`Expected N arguments but got M.`) or calling a non-function (`Can only call functions.`) is a **runtime error** (exit code `70`).

## Native functions

All 14 built-in functions are available at startup and are reserved (cannot be declared with `make` or reassigned with `=`).

| Name | Arguments | Returns | Notes |
| --- | --- | --- | --- |
| `line(width)` | 1 (whole number) | `Drawing` | Horizontal line; uses active `pen` and `color` |
| `box(width, height)` | 2 (whole numbers) | `Drawing` | Hollow rectangle; uses active `pen` and `color` |
| `fill(width, height)` | 2 (whole numbers) | `Drawing` | Solid rectangle; uses active `pen` and `color` |
| `tri(height)` | 1 (whole number) | `Drawing` | Centered triangle (bottom width `2h - 1`); uses active `pen` and `color` |
| `disc(radius)` | 1 (whole number) | `Drawing` | Aspect-corrected filled circle; uses active `pen` and `color` |
| `pad(columns)` | 1 (whole number) | `Drawing` | Blank horizontal spacer for positioning with `row` |
| `stack(top, bottom)` | 2 (`Drawing` or `String`) | `Drawing` | Places top above bottom, centered |
| `row(left, right)` | 2 (`Drawing` or `String`) | `Drawing` | Places left beside right, bottom-aligned with 2 spaces between |
| `paint(shape, color)` | 2 (`Drawing` or `String`, `String`) | `Drawing` | Colored copy of shape; original is unchanged |
| `color(name)` | 1 (`String`) | `Nil` | Sets active drawing color (`"off"` clears it) |
| `frame()` | 0 | `Nil` | Saves current picture as a frame (`100` ms default); top-level only |
| `delay(ms)` | 1 (whole number) | `Nil` | Sets last frame's duration in ms; must follow `frame()` |
| `str(value)` | 1 (any value) | `String` | Converts value to its printed text form |
| `clock()` | 0 | `Number` | Seconds since the Unix epoch |

*Colors accept `black`, `red`, `green`, `yellow`, `blue`, `magenta`, `cyan`, `white`, or hex codes (`#rrggbb`, `#rgb`).*

## Errors and diagnostics

#### Message format:

```text
[line 1] Lexical error: unterminated string
[line 1] Syntax error at '=': Expect name after 'make'.
[line 1] Runtime error: Division by zero.
```

| Failure | Exit code |
| --- | --- |
| Lexical error  | 65 |
| Syntax / static error| 65 |
| Runtime error | 70 |
| Invalid CLI usage | 64 |

## Testing conventions

| Folder | Activity | Mode | Flag |
|---|---|---|---|
| tests/lab1 | Scanner | sidecar | `--tokenize` |
| tests/lab2 | Parser | sidecar | `--parse` |
| tests/lab3 | Evaluator | inline | `--eval` |
| tests/lab4 | Context | inline | none |
| tests/lab5 | Functions | inline | none |


#### Run locally with:

```bash
curl -sSL https://raw.githubusercontent.com/WhiteLicorice/cmsc-124-harness/v1.1/run_tests.py -o run_tests.py
./build.sh
python3 run_tests.py tests/lab0
python3 run_tests.py tests/lab1
python3 run_tests.py tests/lab2
python3 run_tests.py tests/lab3
python3 run_tests.py tests/lab4
python3 run_tests.py tests/lab5
```

## Sample code

```
// ./play examples/castle.art

// switches between two flag shapes so it looks like the wind is blowing
make flag(step, ink) {
    if step % 2 == 0 {
        give paint("|>>", ink)
    } else {
        give paint("|> ", ink)
    }
}

// moves the yellow sun from left to right by adding spaces on each side
make sky(step) {
    make left = step * 2
    make right = 26 - left
    pen "O"
    make sun = paint(line(3), "yellow")
    give row(row(pad(left), sun), pad(right))
}

// builds one tower: a flag, a pointed roof, and stacked wall floors
make tower(floors, ink, step) {
    pen "^"
    make top = stack(flag(step, ink), paint(tri(4), ink))
    pen "#"
    make body = top
    rep floors {
        body = stack(body, paint(box(7, 3), "white"))
    }
    give body
}

// builds the middle wall and a gate that flickers between yellow and red
make keep(wide, step) {
    make torch = "yellow"
    if step % 2 == 1 {
        torch = "red"
    }
    pen "="
    make top = paint(line(wide), "yellow")
    pen "#"
    make upper = paint(box(wide, 3), "white")
    make side = paint(box(3, 3), "white")
    make gate = paint(fill(3, 3), torch)
    make lower = row(row(side, gate), side)
    give stack(stack(top, upper), lower)
}

// puts the sky, two towers, middle wall, and grass ground together
make scene(step) {
    make left = tower(2, "cyan", step)
    make right = tower(2, "magenta", step)
    make castle = row(row(left, keep(13, step)), right)
    pen "~"
    make ground = paint(line(31), "green")
    give stack(stack(sky(step), castle), ground)
}

// play 12 frames of animation
make step = 0
while step < 12 {
    scene(step)
    gap
    say "Castle at Dawn"
    frame()
    delay(180)
    step = step + 1
}

// keep the final picture on screen at the end
scene(12)
gap
say "Castle at Dawn"
```

### Output:

![Drawing Demo](assets/castle.gif)

### Running the examples

1. Clone the repository: `git clone` the project link, then `cd` into the folder.
2. Build the project: `cargo build --release`
3. Run an example: `./play examples/<name>.art`

Requires the [Rust toolchain](https://rustup.rs). Run `./play` with no file for the REPL (Ctrl+D to exit).

### Other examples to play
```
./play examples/christmas.art
```
![Drawing Demo](assets/christmas.gif)

```
./play examples/moonlight.art
```
![Drawing Demo](assets/moonlight.gif)
## Design rationale

### **Where it came from**

We got the idea while looking for inspiration for our CMSC 131 special problem. Our project was based on a terminal-based Tamagotchi, so our feed was filled with videos of ASCII art made using Python. Most of the programs we found were complicated and used pygame.

We also noticed that many of our batchmates are talented in art. So we thought, why not combine the two? **Coding + Art = ArtLang.**

We wanted to make terminal drawing easier through code that is simple, readable, and short to type. We also wanted to bring something creative into a compsci course.

We moved away from PokerScript because it wasn't something we were particularly interested in. ArtLang gave us a new direction while still letting us work with the same scanner, parser, and interpreter concepts.

### **Design choices**

- **Newlines instead of semicolons** -  Makes statements easier to write and avoids unnecessary punctuation.
- **Short keywords** -  Uses simple words like `make`, `give`, `rep`, `say`, and `pen` to keep code short and readable.
- **Reserved built-in names** -  Prevents users from accidentally naming variables after built-in functions and drawing commands.
- **Separate drawing settings** - Shapes use the current `pen` and `color`, so users don't have to specify them every time.
- **Automatic drawing** - Shapes are automatically added to the picture without needing a separate `show` or `draw` call.
- **Adjusted circles** - `disc` accounts for the terminal's character proportions so circles look more natural.
- **No partial output on errors** - Drawings only appear after successful execution, preventing incomplete results.
- **Strict type handling** - Different data types are not automatically converted, helping avoid unexpected results.
- **Simple conditions** - Only `nil` and `false` are considered false. Even `0` and `""` are treated as true.
- **Limited shape sizes** - Sizes must be whole numbers between 1 and 10,000 to avoid invalid values.

### **Decisions we reversed**

- **PokerScript → ArtLang** - Changed the language's theme, purpose, keywords, and file extension (`.pkr` → `.art`).
- **Semicolons → Newlines** - Removed semicolons to make writing statements simpler.
- `set` / `deal`→`make` - Replaced two variable declarations with one since separate mutable and immutable declarations weren't necessary.
- `show`→`say`+`gap` - Made text output fit better into the drawing system.
- `!!`→`//` and `/* */` - Switched to more familiar comment syntax.

### **Features we left out**

- **No `else if`, `break`, or `continue`** - Kept control flow simple; nested `else` statements can still handle chained conditions.
- **No lists, maps, or string indexing** - Focused on drawing instead of adding unnecessary data structures.
- **No overlay, rotate, or crop** - Kept layout options limited to `stack` and `row` to avoid complicating scene arrangement.
- **No `frame()` inside functions** - Animation is handled at the top level to keep its execution predictable.
- **No Libraries or GUIs** - ArtLang focuses entirely on terminal-based drawing without extra dependencies.

## Known limitations

- Loops cannot be stopped early using `break` or skipped using `continue`.
- Multiple conditions using `else if` are not supported. They must be written using nested `else` statements.
- The language does not support user input, reading or writing files, or connecting multiple `.art` files.
- Text must stay on one line, comments cannot be nested, and variable names only support English letters, numbers, and underscores.
- `frame()` can only be used outside functions.
- Using a variable that has not been declared will only be detected when the program runs.
- Deep recursive function calls may cause the program to crash.
- Colored terminal output is only available when running directly in a terminal.
- The REPL only recognizes unfinished code blocks with missing curly braces (`{ }`) when entering multi-line code.

## Changelog


| Activity | What changed in the language |
|---|---|
| Lab 1 | Implemented the PokerScript scanner with poker keywords, operators, numbers, strings, `~` identifiers, `!!` / `!!!` comments, `--tokenize` mode, and lexical error reporting (exit code 65). |
| Lab 2 | Added the AST, grammar, recursive-descent expression parser, semicolon-based error recovery, `--parse` S-expression output, and REPL parsing. |
| Lab 3 | Added the evaluator, `Value` enum, runtime type and zero-division checks, line-numbered runtime errors (exit code 70), `--eval` mode, REPL evaluation, and `tests/lab3`. |
| Lab 4 | Added statements and lexical scoping with `show`, mutable `set`, immutable `deal`, right-associative assignment, `{ }` blocks, the `Environment` chain, persistent REPL state, and `tests/lab4`. |
| Lab 5 | Redesigned PokerScript (`.pkr`) into ArtLang (`.art`), adding newline-based syntax, comments (`//`, `/* */`), string escapes, `nil`, control flow (`if`/`else`, `while`, `rep`, `and`/`or`), functions and closures (`make`/`give`), drawing commands (`pen`, `say`, `gap`), 14 built-in functions, multi-line REPL support, and a `./play` runner. |
