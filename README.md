# [Language name]

## Creators

- Erine Lourdes L. Medalla (e-rine)
- Percie Louise Y. Samaniego (perky-boo25)

## Overview

[One paragraph: what the language is for, who would use it, what writing it
feels like.]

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

Exit codes: 0 [when], 65 [when], 70 [when].

## File extension

`[.ext]` [Must match the `ext` field in every tests/lab*/manifest.json.]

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
| [op] | [arithmetic, comparison, logical, assignment, other] | [unary or binary] | [left, right, none] | [1 = loosest] |


### Literals


| Kind | Syntax | Produces |
|---|---|---|
| [number] | [e.g. 42, 3.14] | [what runtime value] |
| [string] | [e.g. "hello", escapes supported] | [what runtime value] |
| [boolean] | [true, false] | [what runtime value] |
| [nil] | [spelling] | [what runtime value] |


### Identifiers

- Start characters: [which]
- Continue characters: [which]
- Case-sensitive: [yes or no]
- [Reserved patterns, length limits, or other restrictions.]

### Comments

- Line comments: [token]
- Block comments: [tokens, or "not supported"]
- Nesting: [supported or not]
- [Harness note: comment_prefix in tests/lab*/manifest.json is set to the
  token above.]

## Whitespace and termination

- Whitespace significant: [yes or no, and where]
- Statement terminator: [e.g. semicolon, newline, none]
- Block delimiters: [e.g. braces, indentation]
- Grouping delimiters: [e.g. parentheses]

## Token output format

```
[one line of real --tokenize output]
```

[What each field means. Frozen as of Lab 1; changes are recorded in the
changelog.]

## Grammar

```
[Your complete context-free grammar, current as of the latest activity.
Unambiguous, with precedence and associativity encoded in rule structure.]
```

## Parse output format

```
[one line of real --parse output, e.g. (+ 1.0 (* 2.0 3.0))]
```

- Groupings print as: [form]
- Numbers print as: [form]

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
