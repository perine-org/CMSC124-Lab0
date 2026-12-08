# ArtLang

## Creators

- Erine Lourdes L. Medalla (e-rine)
- Percie Louise Y. Samaniego (perky-boo25)

## Overview

ArtLang is a small programming language for drawing ASCII art in the terminal. It is built for beginner coders and artists who want to create colorful, animated ASCII art. You start with a few built-in shapes like `box`, `tri`, and `disc`, arrange them with `stack` and `row`, color them with `paint`, and show them with `say`. To bring a picture to life, split your program into frames and choose how long each one stays on screen, and the frames play one after another like a flipbook producing an animation. Programs stay short and readable, and use simple variables, functions, and loops, so even a beginner can turn a few lines of code into a full animated picture.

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

```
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

```
(+ 1.0 (* 2.0 3.0))
```

- Groupings print as: `(group <expr>)`, e.g. `(group (+ 1.0 2.0))`
- Numbers print as: the number with at least one decimal place, e.g. `1.0`, `3.14`

## Semantics

### Values and types

[What runtime values exist, and how they are represented in the host
language.]

### Value printing

- Numbers: [e.g. 5 rather than 5.0]
- Nil: [spelling]
- Strings: [with or without quotes]

### Truthiness

[The complete rule. Which values are false in a condition; everything else is
true.]

### Operator semantics

- Arithmetic: [accepted operand types]
- `+` on strings: [concatenation, error, or coercion]
- Mixed types: [what happens]
- Comparison: [accepted operand types]
- Equality across types: [false, or an error]
- Division by zero: [value produced, or runtime error]

### Scope and bindings

- Redeclaration in the same scope: [allowed or an error]
- Uninitialized variable holds: [value]
- Shadowing: [behavior]
- Undefined name: [static error with exit 65, or runtime error with exit 70]

### Control flow and functions

- Logical operators return: [booleans, or the operand]
- Dangling else binds to: [which if]
- Closure capture of a loop variable: [per iteration, or shared]
- Function with no return statement produces: [value]
- Arity mismatch: [message and exit code]

## Native functions


| Name | Arguments | Returns | Notes |
|---|---|---|---|
| [name] | [count and types] | [type] | [caveats] |


## Errors and diagnostics

Message format:

```
[one real static error]
[one real runtime error]
```


| Failure | Exit code |
|---|---|
| [lexical error] | 65 |
| [syntax error] | 65 |
| [runtime error] | 70 |


## Testing conventions


| Folder | Activity | Mode | Flag |
|---|---|---|---|
| tests/lab1 | Scanner | sidecar | `--tokenize` |
| tests/lab2 | Parser | sidecar | `--parse` |
| tests/lab3 | Evaluator | inline | `--eval` |
| tests/lab4 | Context | inline | none |
| tests/lab5 | Functions | inline | none |


```
[specific tests]...
```

Run locally with:

```bash
curl -sSL https://raw.githubusercontent.com/WhiteLicorice/cmsc-124-harness/v1.1/run_tests.py -o run_tests.py
./build.sh
python3 run_tests.py tests/lab1
```

## Sample code

```
[a short program]
```

Output:

```
[its output]
```

## Design rationale

[Why the language is the way it is. Cover the choices that surprised you, the
features you cut, and the decisions you reversed. Specific reasons, not
approval of your own work.]

## Known limitations

- [What doesn't work, what is unimplemented, where behavior is worse than you
  would like.]

## Changelog


| Activity | What changed in the language |
|---|---|
| Lab 1 | [entry] |
