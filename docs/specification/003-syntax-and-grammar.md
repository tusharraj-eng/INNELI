# INNELI Language Specification
## 003 — Syntax and Grammar

**Specification ID:** INL-SPEC-003  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Design

---

# 1. Introduction

This specification defines the grammatical structure and syntax rules of the INNELI programming language.

It establishes how valid INNELI programs, declarations, expressions, statements, functions, control-flow structures, and other language constructs must be written.

The INNELI Parser will use this specification to transform lexical tokens into an Abstract Syntax Tree (AST).

# 2. Grammar Notation

INNELI uses Extended Backus–Naur Form (EBNF).

The following conventions are used:

| Symbol | Meaning |
|---|---|
| `=` | Definition |
| `|` | Alternative |
| `[ ]` | Optional element |
| `{ }` | Repetition |
| `( )` | Grouping |
| `;` | End of grammar rule |

# 3. Program Structure

An INNELI source file consists of declarations and statements.

Example:

```inneli
import math

const VERSION: String = "0.1.0"

func main() {
    show("Welcome to INNELI!")
}

main()
```

Grammar:

```ebnf
program =
    { top_level_item },
    EOF ;

top_level_item =
    import_declaration
    | declaration
    | statement ;
```

A source file is parsed as a complete compilation unit.

# 4. Identifiers

Identifiers represent names of variables, functions, modules, classes, and other declarations.

Grammar:

```ebnf
identifier =
    identifier_start,
    { identifier_continue } ;
```

The initial identifier rules follow the lexical specification.

Examples:

```inneli
name
student_age
calculateSum
_private
```

Identifiers are case-sensitive.

# 5. Variable Declarations

INNELI supports three variable declaration forms.

### 5.1 Immutable Variables

```inneli
let name: String = "Tushar"
let age = 21
```

### 5.2 Mutable Variables

```inneli
mut score: Int = 90

score = 95
```

### 5.3 Constants

```inneli
const PI: Float64 = 3.14159
const VERSION: String = "1.0"
```

Grammar:

```ebnf
variable_declaration =
    immutable_declaration
    | mutable_declaration
    | constant_declaration ;

immutable_declaration =
    "let",
    identifier,
    [ ":", type_expression ],
    "=",
    expression ;

mutable_declaration =
    "mut",
    identifier,
    [ ":", type_expression ],
    "=",
    expression ;

constant_declaration =
    "const",
    identifier,
    [ ":", type_expression ],
    "=",
    expression ;
```

All declarations must have an initializer in the initial language version.

# 6. Data Types

INNELI will support primitive and composite types.

### Primitive Types

```inneli
let age: Int = 21
let price: Float64 = 99.99
let active: Bool = true
let name: String = "INNELI"
let grade: Char = 'A'
```

### Composite Types

```inneli
let numbers: Array<Int> = [10, 20, 30]
```

Planned types:

- Int
- Int8
- Int16
- Int32
- Int64
- UInt
- Float32
- Float64
- Bool
- Char
- String
- Byte
- Array
- Tuple
- Struct
- Enum
- Class
- Optional
- Result

Exact type rules are defined in the dedicated type-system specification.

# 7. Statements

A statement represents an executable instruction.

Examples:

```inneli
let age = 21

show(age)

age = 22
```

Grammar:

```ebnf
statement =
    variable_declaration
    | expression_statement
    | if_statement
    | while_statement
    | for_statement
    | return_statement
    | break_statement
    | continue_statement
    | block_statement
    | match_statement ;
```

# 8. Expressions

Expressions represent values or computations.

Examples:

```inneli
10 + 20

age >= 18

name == "Tushar"

calculate(10, 20)
```

Grammar:

```ebnf
expression =
    assignment_expression ;

assignment_expression =
    logical_or_expression,
    [ assignment_operator, assignment_expression ] ;

logical_or_expression =
    logical_and_expression,
    { "or", logical_and_expression } ;

logical_and_expression =
    equality_expression,
    { "and", equality_expression } ;

equality_expression =
    comparison_expression,
    { equality_operator, comparison_expression } ;

comparison_expression =
    additive_expression,
    { comparison_operator, additive_expression } ;

additive_expression =
    multiplicative_expression,
    { additive_operator, multiplicative_expression } ;

multiplicative_expression =
    unary_expression,
    { multiplicative_operator, unary_expression } ;

unary_expression =
    [ "not" | "-" | "+" | "~" ],
    postfix_expression ;

postfix_expression =
    primary_expression,
    { call_suffix | member_suffix } ;

primary_expression =
    integer_literal
    | float_literal
    | string_literal
    | character_literal
    | boolean_literal
    | identifier
    | parenthesized_expression ;

parenthesized_expression =
    "(",
    expression,
    ")" ;
```

# 9. Operator Precedence

Higher precedence operators are evaluated before lower precedence operators.

Initial precedence proposal:

| Priority | Operators | Description |
|---|---|---|
| 1 | `()` | Grouping |
| 2 | Function calls, member access | Postfix |
| 3 | `!`, `not`, `-`, `+`, `~` | Unary |
| 4 | `*`, `/`, `%` | Multiplication |
| 5 | `+`, `-` | Addition |
| 6 | `<<`, `>>` | Bitwise shift |
| 7 | `<`, `>`, `<=`, `>=` | Comparison |
| 8 | `==`, `!=` | Equality |
| 9 | `&` | Bitwise AND |
| 10 | `^` | Bitwise XOR |
| 11 | `|` | Bitwise OR |
| 12 | `and` | Logical AND |
| 13 | `or` | Logical OR |
| 14 | `=`, `+=`, `-=` | Assignment |

Assignment operators are right-associative.

Most binary arithmetic operators are left-associative.

The exact operator table will be maintained as the language evolves.

# 10. Conditional Statements

INNELI supports if, else-if, and else.

Example:

```inneli
let age = 21

if age >= 18 {
    show("Adult")
} else if age >= 13 {
    show("Teenager")
} else {
    show("Child")
}
```

Grammar:

```ebnf
if_statement =
    "if",
    expression,
    block_statement,
    { "else", "if", expression, block_statement },
    [ "else", block_statement ] ;
```

Conditions must evaluate to Bool.

# 11. Loops

### 11.1 While Loop

```inneli
mut count = 1

while count <= 5 {
    show(count)
    count += 1
}
```

Grammar:

```ebnf
while_statement =
    "while",
    expression,
    block_statement ;
```

### 11.2 For Loop

```inneli
for item in items {
    show(item)
}
```

Range iteration:

```inneli
for i in 0..10 {
    show(i)
}
```

Grammar:

```ebnf
for_statement =
    "for",
    identifier,
    "in",
    expression,
    block_statement ;
```

Range semantics and iteration protocols will be defined separately.

# 12. Functions

Functions are declared using the `func` keyword.

Example:

```inneli
func greet(name: String) {
    show("Hello, " + name)
}

greet("Tushar")
```

Functions with return values:

```inneli
func add(a: Int, b: Int) -> Int {
    return a + b
}

let result = add(10, 20)
```

Grammar:

```ebnf
function_declaration =
    [ "pub" ],
    [ "async" ],
    "func",
    identifier,
    "(",
    [ parameter_list ],
    ")",
    [ "->", type_expression ],
    block_statement ;

parameter_list =
    parameter,
    { ",", parameter } ;

parameter =
    identifier,
    ":",
    type_expression ;

return_statement =
    "return",
    [ expression ] ;
```

# 13. Classes

INNELI supports object-oriented programming.

Example:

```inneli
class Student {
    pub name: String
    pub age: Int

    func introduce() {
        show("My name is " + self.name)
    }
}
```

Object creation:

```inneli
let student = Student {
    name: "Tushar",
    age: 21
}

student.introduce()
```

Class inheritance, constructors, access modifiers, and object lifecycle rules will be defined in the object-oriented programming specification.

# 14. Structures

Structures represent user-defined data types.

Example:

```inneli
struct User {
    name: String
    age: Int
}
```

Structure initialization:

```inneli
let user = User {
    name: "Tushar",
    age: 21
}
```

# 15. Enumerations

Example:

```inneli
enum Status {
    Pending,
    Active,
    Completed
}
```

Enums will support named variants and will later support associated data.

# 16. Pattern Matching

Example:

```inneli
match status {
    Pending => show("Waiting"),
    Active => show("Running"),
    Completed => show("Finished")
}
```

Grammar:

```ebnf
match_statement =
    "match",
    expression,
    "{",
    { match_arm },
    "}" ;

match_arm =
    pattern,
    "=>",
    expression,
    [ "," ] ;
```

Pattern exhaustiveness and matching rules will be defined in a dedicated specification.

# 17. Modules and Imports

INNELI supports modular programming.

Example:

```inneli
import math

import database as db
```

Grammar:

```ebnf
import_declaration =
    "import",
    module_path,
    [ "as", identifier ] ;

module_path =
    identifier,
    { ".", identifier } ;
```

Export declarations:

```inneli
pub func calculate() {
    show("Calculation")
}
```

# 18. Error Handling

INNELI will support structured error handling.

Planned syntax:

```inneli
try {
    let result = calculate()
} catch error {
    show(error)
} finally {
    show("Completed")
}
```

The exact exception model and interaction with Result and Optional types will be defined in the error-handling specification.

# 19. Asynchronous Functions

INNELI will support asynchronous programming.

Example:

```inneli
async func fetchData() {
    show("Fetching data")
}

async func main() {
    await fetchData()
}
```

The runtime execution model will be specified separately.

# 20. Block Statements

Blocks use curly braces.

Example:

```inneli
{
    let x = 10
    let y = 20

    show(x + y)
}
```

Grammar:

```ebnf
block_statement =
    "{",
    { statement },
    "}" ;
```

# 21. Statement Termination

INNELI will use newline-sensitive statement termination.

Semicolons may be used explicitly where permitted.

Example:

```inneli
let age = 21
let name = "Tushar"

show(age)
show(name)
```

The parser must implement clearly defined newline and continuation rules to avoid ambiguity.

# 22. Type Expressions

Grammar:

```ebnf
type_expression =
    simple_type
    | generic_type
    | function_type
    | tuple_type ;

simple_type =
    identifier ;

generic_type =
    identifier,
    "<",
    type_expression,
    { ",", type_expression },
    ">" ;
```

Examples:

```inneli
Int
String
Array<Int>
Map<String, Int>
```

# 23. Parser Error Handling

The parser must identify:

- Missing expressions.
- Unexpected tokens.
- Missing closing brackets.
- Invalid declarations.
- Invalid function signatures.
- Malformed blocks.
- Invalid operator sequences.

Errors must include:

- Error message.
- Source file.
- Line number.
- Column number.
- Relevant source context.

The parser should support error recovery where possible.

# 24. Abstract Syntax Tree

The parser must generate an Abstract Syntax Tree.

The AST must represent:

- Program
- Variable Declaration
- Function Declaration
- Class Declaration
- Struct Declaration
- Enum Declaration
- Binary Expression
- Unary Expression
- Function Call
- If Statement
- While Statement
- For Statement
- Return Statement
- Block Statement
- Match Statement
- Import Declaration

Source spans must be preserved for diagnostics.

# 25. Compatibility

Grammar changes must be documented.

Breaking syntax changes must be considered before stable releases.

The compiler must include automated grammar and parser tests.

# 26. Status

This document defines the initial syntax and grammar design for INNELI 0.1.0.

The grammar is a draft and requires validation against the lexer, parser, and semantic analyzer implementations.