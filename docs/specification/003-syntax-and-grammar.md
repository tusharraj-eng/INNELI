# INNELI Language Specification
## 003 — Syntax and Grammar

**Specification ID:** INL-SPEC-003
- **Version:** 0.2.0
- **Status:** Draft — Architecture Audit Revision
- **Category:** Language Design
**Target Language Version:** INNELI 0.1.0

---

# 1. Introduction

This specification defines the grammatical structure and syntax rules of the INNELI programming language.

It establishes the syntax of:

- Programs and compilation units.
- Declarations.
- Variables and constants.
- Expressions.
- Operators.
- Functions.
- Control-flow statements.
- Structures and classes.
- Enumerations.
- Pattern matching.
- Modules and imports.
- Error handling.
- Type expressions.

The INNELI parser uses this grammar to transform lexical tokens into an Abstract Syntax Tree (AST).

This specification must remain consistent with:

- 002 — Lexical Structure.
- 004 — Type System.
- 005 — Expressions and Operators.
- 006 — Control Flow.
- 007 — Functions.
- 010 — Object-Oriented Programming.
- 011 — Error Handling.

# 2. Grammar Notation

INNELI uses Extended Backus–Naur Form (EBNF).

| Symbol | Meaning |
|---|---|
| `=` | Grammar definition |
| `|` | Alternative |
| `[ ]` | Optional element |
| `{ }` | Zero or more repetitions |
| `( )` | Grouping |
| `;` | End of grammar production |

Terminal symbols are represented using uppercase token names or quoted keyword spellings.

The grammar describes syntactic structure. Type checking, name resolution, ownership validation, and other semantic rules are handled by later compiler stages.

# 3. Program Structure

An INNELI source file represents a compilation unit.

A compilation unit contains zero or more top-level items followed by EOF.

```ebnf
program =
    { NEWLINE },
    [ top_level_item,
      { statement_terminator, top_level_item }
    ],
    [ statement_terminator ],
    EOF ;

top_level_item =
    import_declaration
    | declaration
    | statement ;
```

A valid program must consume the complete token stream.

Example:

```inl
import math

const VERSION: String = "0.1.0"

func main() {
    show("Welcome to INNELI!")
}

main()
```

Top-level executable statements are permitted in the initial syntax design. Whether they are permitted in every module type is a semantic and module-system decision.

# 4. Identifiers

Identifiers follow the lexical rules defined in Specification 002.

```ebnf
identifier =
    IDENTIFIER ;
```

Identifiers are case-sensitive.

Examples:

```inl
name
student_age
calculateSum
_private
```

Reserved keywords cannot be used as ordinary identifiers.

# 5. Declarations

A declaration introduces a named language entity.

```ebnf
declaration =
    variable_declaration
    | function_declaration
    | struct_declaration
    | enum_declaration
    | class_declaration
    | interface_declaration ;
```

A declaration may have an optional visibility modifier where permitted.

```ebnf
visibility_modifier =
    "pub"
    | "private" ;
```

The semantic rules for visibility depend on the declaration context.

# 6. Variable Declarations

INNELI supports immutable bindings, mutable bindings, and constants.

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

All variable declarations require an initializer in the initial language version.

Examples:

```inl
let name: String = "INNELI"

let age = 21

mut score: Int = 90

const PI: Float64 = 3.14159
```

The type checker determines whether the initializer is compatible with the declared type.

# 7. Type Expressions

Type expressions describe the types of variables, parameters, return values, and composite declarations.

```ebnf
type_expression =
    function_type
    | tuple_type
    | generic_type
    | simple_type ;

simple_type =
    identifier ;

generic_type =
    identifier,
    "<",
    type_expression,
    { ",", type_expression },
    ">" ;

tuple_type =
    "(",
    type_expression,
    ",",
    type_expression,
    { ",", type_expression },
    ")" ;

function_type =
    "func",
    "(",
    [ type_list ],
    ")",
    "->",
    type_expression ;

type_list =
    type_expression,
    { ",", type_expression } ;
```

Examples:

```inl
Int

String

Array<Int>

Map<String, Int>

(Int, String)

func(Int, Int) -> Int
```

Type validity and generic constraints are defined in the type-system specification.

# 8. Statements

Statements represent executable language constructs.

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
    | match_statement
    | try_statement
    | throw_statement ;
```

Expression statements:

```ebnf
expression_statement =
    expression ;
```

Examples:

```inl
show("Hello")

calculate(10, 20)

score = score + 1
```

The semantic analyzer validates whether an expression is permitted as a statement.

# 9. Blocks

Blocks group statements into lexical scopes.

```ebnf
block_statement =
    "{",
    { NEWLINE },
    [ statement,
      { statement_terminator, statement }
    ],
    [ statement_terminator ],
    "}" ;

block_item =
    statement,
    { statement_terminator | NEWLINE }
    | NEWLINE ;

statement_terminator =
    NEWLINE, { NEWLINE }
    | ";", { NEWLINE } ;
```

Examples:

```inl
{
    let x = 10
    let y = 20

    show(x + y)
}
```

Blocks introduce lexical scopes.

Scope resolution and variable visibility are defined in the relevant semantic specifications.

# 10. Expressions

Expressions represent values, computations, and operations.

The expression grammar follows the precedence and associativity rules defined in Specification 005.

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
    bitwise_or_expression,
    { "and", bitwise_or_expression } ;

bitwise_or_expression =
    bitwise_xor_expression,
    { "|", bitwise_xor_expression } ;

bitwise_xor_expression =
    bitwise_and_expression,
    { "^", bitwise_and_expression } ;

bitwise_and_expression =
    equality_expression,
    { "&", equality_expression } ;

equality_expression =
    comparison_expression,
    { equality_operator, comparison_expression } ;

comparison_expression =
    shift_expression,
    { comparison_operator, shift_expression } ;

shift_expression =
    range_expression,
    { shift_operator, range_expression } ;

range_expression =
    additive_expression,
    [ range_operator, additive_expression ] ;

additive_expression =
    multiplicative_expression,
    { additive_operator, multiplicative_expression } ;

multiplicative_expression =
    unary_expression,
    { multiplicative_operator, unary_expression } ;

unary_expression =
    { unary_operator },
    postfix_expression ;

postfix_expression =
    primary_expression,
    { postfix_suffix } ;

postfix_suffix =
    call_suffix
    | member_suffix
    | index_suffix
    | propagation_suffix ;
```

# 11. Assignment Operators

```ebnf
assignment_operator =
    "="
    | "+="
    | "-="
    | "*="
    | "/="
    | "%=" ;
```

Examples:

```inl
score = 90

score += 5

score -= 2

score *= 2

score /= 2

score %= 3
```

Assignment expressions are right-associative.

The left-hand side must represent a valid assignable location.

The semantic analyzer determines whether the target is mutable.

# 12. Binary and Unary Operators

```ebnf
equality_operator =
    "=="
    | "!=" ;

comparison_operator =
    "<"
    | ">"
    | "<="
    | ">=" ;

shift_operator =
    "<<"
    | ">>" ;

range_operator =
    ".."
    | "..=" ;

additive_operator =
    "+"
    | "-" ;

multiplicative_operator =
    "*"
    | "/"
    | "%" ;

unary_operator =
    "!"
    | "not"
    | "+"
    | "-"
    | "~" ;
```

The lexer must recognize every operator according to the longest-match rule.

Operator semantics and evaluation rules are defined in Specification 005.

# 13. Postfix Expressions

Postfix expressions support function calls, member access, indexing, and error propagation.

### 13.1 Function Calls

```ebnf
call_suffix =
    "(",
    [ argument_list ],
    ")" ;

argument_list =
    argument,
    { ",", argument } ;

argument =
    [ identifier, ":" ],
    expression ;
```

Examples:

```inl
show("Hello")

add(10, 20)

greet(name: "Tushar")
```

Named arguments must be validated against function parameter declarations.

### 13.2 Member Access

```ebnf
member_suffix =
    ".",
    identifier ;
```

Example:

```inl
student.name

student.introduce()
```

### 13.3 Array Indexing

```ebnf
index_suffix =
    "[",
    expression,
    "]" ;
```

Example:

```inl
let first = numbers[0]

numbers[index]
```

Index validity and bounds checking are semantic and runtime responsibilities.

### 13.4 Error Propagation

```ebnf
propagation_suffix =
    "?" ;
```

Example:

```inl
let value = calculate()?
```

The semantic analyzer must validate that the enclosing function supports compatible error propagation.

# 14. Primary Expressions

```ebnf
primary_expression =
    integer_literal
    | float_literal
    | string_literal
    | character_literal
    | boolean_literal
    | null_literal
    | identifier
    | array_literal
    | tuple_expression
    | struct_initializer
    | parenthesized_expression ;
```

Literal token definitions come from Specification 002.

### 14.1 Array Literals

```ebnf
array_literal =
    "[",
    [ expression_list ],
    "]" ;
```

Example:

```inl
let numbers = [10, 20, 30]
```

### 14.2 Tuple Expressions

```ebnf
tuple_expression =
    "(",
    expression,
    ",",
    expression,
    { ",", expression },
    ")" ;
```

Example:

```inl
let user = ("Tushar", 21)
```

### 14.3 Parenthesized Expressions

```ebnf
parenthesized_expression =
    "(",
    expression,
    ")" ;
```

### 14.4 Expression Lists

```ebnf
expression_list =
    expression,
    { ",", expression } ;
```

### 14.5 Struct Initializers

```ebnf
struct_initializer =
    identifier,
    "{",
    [ field_initializer_list ],
    "}" ;

field_initializer_list =
    field_initializer,
    { ",", field_initializer },
    [ "," ] ;

field_initializer =
    identifier,
    ":",
    expression ;
```

Example:

```inl
let user = User {
    name: "Tushar",
    age: 21
}
```

The semantic analyzer must validate the target type and required fields.

# 15. Conditional Statements

INNELI supports conditional execution using `if`, `else if`, and `else`.

```ebnf
if_statement =
    "if",
    expression,
    block_statement,
    { "else", "if", expression, block_statement },
    [ "else", block_statement ] ;
```

Example:

```inl
if age >= 18 {
    show("Adult")
} else if age >= 13 {
    show("Teenager")
} else {
    show("Child")
}
```

Conditions must evaluate to Bool.

# 16. Loops

### 16.1 While Loop

```ebnf
while_statement =
    "while",
    expression,
    block_statement ;
```

Example:

```inl
mut count = 1

while count <= 5 {
    show(count)
    count += 1
}
```

### 16.2 For Loop

```ebnf
for_statement =
    "for",
    identifier,
    "in",
    expression,
    block_statement ;
```

Examples:

```inl
for item in items {
    show(item)
}

for index in 0..10 {
    show(index)
}
```

Iteration semantics are defined in Specification 006.

# 17. Functions

Functions are declared using the `func` keyword.

```ebnf
function_declaration =
    [ visibility_modifier ],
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
    type_expression,
    [ "=", expression ] ;
```

Examples:

```inl
func greet(name: String) {
    show("Hello, " + name)
}

func add(a: Int, b: Int) -> Int {
    return a + b
}
```

A function without an explicit return type has the default return type defined by the type-system specification.

### 17.1 Return Statement

```ebnf
return_statement =
    "return",
    [ expression ] ;
```

Example:

```inl
func calculate() -> Int {
    return 100
}
```

### 17.2 Function Visibility

Visibility modifiers may precede function declarations.

```inl
pub func calculate() -> Int {
    return 100
}
```

### 17.3 Async Functions

Async functions use the `async` modifier.

```inl
async func fetchData() {
    show("Fetching data")
}
```

The asynchronous execution model is defined in Specification 012.

# 18. Break and Continue

```ebnf
break_statement =
    "break" ;

continue_statement =
    "continue" ;
```

These statements are valid only in appropriate loop contexts.

The semantic analyzer must validate their placement.

# 19. Structures

Structures define user-created data types.

```ebnf
struct_declaration =
    [ visibility_modifier ],
    "struct",
    identifier,
    [ generic_parameter_list ],
    "{",
    { NEWLINE },
    { struct_field },
    "}" ;

struct_field =
    [ visibility_modifier ],
    identifier,
    ":",
    type_expression,
    statement_terminator ;
```

Example:

```inl
struct User {
    name: String
    age: Int
}
```

Structure initialization follows the struct initializer grammar defined earlier.

# 20. Enumerations

```ebnf
enum_declaration =
    [ visibility_modifier ],
    "enum",
    identifier,
    [ generic_parameter_list ],
    "{",
    { NEWLINE },
    [ enum_variant_list ],
    { NEWLINE },
    "}" ;

enum_variant_list =
    enum_variant,
    { ",", enum_variant },
    [ "," ] ;

enum_variant =
    identifier,
    [ "(" , type_list, ")" ] ;
```

Example:

```inl
enum Status {
    Pending,
    Active,
    Completed
}
```

Associated data variants:

```inl
enum Result {
    Success(Int),
    Failure(String)
}
```

Enum semantics are defined in the type-system specification.

# 21. Classes

Classes provide object-oriented declarations.

```ebnf
class_declaration =
    [ visibility_modifier ],
    "class",
    identifier,
    [ generic_parameter_list ],
    [ inheritance_clause ],
    [ implementation_clause ],
    class_body ;

inheritance_clause =
    "extends",
    type_expression ;

implementation_clause =
    "implements",
    type_list ;

class_body =
    "{",
    { NEWLINE },
    { class_member },
    "}" ;

class_member =
    class_field
    | function_declaration
    | constructor_declaration ;
```

### 21.1 Class Fields

```ebnf
class_field =
    [ visibility_modifier ],
    [ "static" ],
    identifier,
    ":",
    type_expression,
    [ "=", expression ],
    statement_terminator ;
```

### 21.2 Constructors

```ebnf
constructor_declaration =
    [ visibility_modifier ],
    "func",
    "init",
    "(",
    [ parameter_list ],
    ")",
    block_statement ;
```

Example:

```inl
class Student {
    pub name: String
    pub age: Int

    func init(name: String, age: Int) {
        self.name = name
        self.age = age
    }

    func introduce() {
        show(self.name)
    }
}
```

Object lifecycle, inheritance, overriding, and access-control semantics are defined in Specification 010.

# 22. Interfaces

```ebnf
interface_declaration =
    [ visibility_modifier ],
    "interface",
    identifier,
    [ generic_parameter_list ],
    "{",
    { NEWLINE },
    { interface_member },
    "}" ;

interface_member =
    function_signature,
    statement_terminator ;

function_signature =
    [ visibility_modifier ],
    "func",
    identifier,
    "(",
    [ parameter_list ],
    ")",
    [ "->", type_expression ] ;
```

Interfaces describe required method signatures.

Implementation compatibility is checked by the semantic analyzer.

# 23. Generic Parameters

```ebnf
generic_parameter_list =
    "<",
    identifier,
    { ",", identifier },
    ">" ;
```

Example:

```inl
struct Container<T> {
    value: T
}
```

Generic constraints and type inference are defined in Specification 004 and Specification 007.

# 24. Pattern Matching

```ebnf
match_statement =
    "match",
    expression,
    "{",
    { NEWLINE },
    { match_arm },
    "}" ;

match_arm =
    pattern,
    "=>",
    expression,
    [ "," ],
    { NEWLINE } ;

pattern =
    wildcard_pattern
    | literal_pattern
    | identifier_pattern
    | enum_pattern
    | tuple_pattern ;

wildcard_pattern =
    "_" ;

literal_pattern =
    integer_literal
    | float_literal
    | string_literal
    | character_literal
    | boolean_literal
    | null_literal ;

identifier_pattern =
    identifier ;

enum_pattern =
    identifier,
    [ "(",
    [ pattern_list ],
    ")" ] ;

tuple_pattern =
    "(",
    pattern,
    ",",
    pattern,
    { ",", pattern },
    ")" ;

pattern_list =
    pattern,
    { ",", pattern } ;
```

Example:

```inl
match status {
    Pending => show("Waiting"),
    Active => show("Running"),
    Completed => show("Finished"),
    _ => show("Unknown")
}
```

Pattern exhaustiveness and binding rules are defined in Specification 006.

# 25. Modules and Imports

```ebnf
import_declaration =
    "import",
    module_path,
    [ "as", identifier ] ;

module_path =
    identifier,
    { ".", identifier } ;
```

Examples:

```inl
import math

import database as db
```

Module paths must follow the module-system rules in Specification 009.

# 26. Error Handling

### 26.1 Try/Catch/Finally

```ebnf
try_statement =
    "try",
    block_statement,
    [ catch_clause ],
    [ finally_clause ] ;

catch_clause =
    "catch",
    [ identifier ],
    block_statement ;

finally_clause =
    "finally",
    block_statement ;
```

Example:

```inl
try {
    let result = calculate()
} catch error {
    show(error)
} finally {
    show("Completed")
}
```

The semantic analyzer must enforce the required catch/finally combinations and exception rules.

### 26.2 Throw

```ebnf
throw_statement =
    "throw",
    expression ;
```

Throw semantics are defined in Specification 011.

# 27. Statement Termination

# 27. Statement Termination

INNELI uses newline-sensitive statement termination.

A statement may terminate through:

- A logical newline.
- An explicit semicolon.
- The closing delimiter of a block where permitted by the grammar.
- End-of-file for the final top-level item.

The parser must follow these rules:

1. A statement separator is required between independent statements.
2. Multiple consecutive newlines are permitted.
3. An explicit semicolon terminates a statement.
4. A trailing statement separator before a closing brace is optional.
5. Newlines inside parentheses and brackets are treated as continuation whitespace.
6. Newlines after operators requiring a right-hand operand do not terminate the expression.
7. A newline after a complete expression terminates the statement where permitted.
8. A closing brace terminates its block.

The parser must distinguish between hard statement boundaries and soft continuation newlines.

This behavior must be covered by parser conformance tests.

# 28. Operator Precedence and Associativity

The following table is authoritative for the initial expression grammar.

Higher precedence means tighter binding.

| Priority | Operators | Associativity |
|---|---|---|
| 1 | Grouping `()` | — |
| 2 | Call `()`, member `.`, indexing `[]`, propagation `?` | Left |
| 3 | Unary `!`, `not`, `+`, `-`, `~` | Right |
| 4 | `*`, `/`, `%` | Left |
| 5 | `+`, `-` | Left |
| 6 | `..`, `..=` | Non-associative |
| 7 | `<<`, `>>` | Left |
| 8 | `<`, `>`, `<=`, `>=` | Non-associative |
| 9 | `==`, `!=` | Non-associative |
| 10 | `&` | Left |
| 11 | `^` | Left |
| 12 | `|` | Left |
| 13 | `and` | Left |
| 14 | `or` | Left |
| 15 | `=`, `+=`, `-=`, `*=`, `/=`, `%=` | Right |

The parser must reject invalid chained non-associative expressions unless explicitly permitted by a future language edition.

This table must remain consistent with Specification 005.

# 29. Parser Error Handling

The parser must identify:

- Unexpected tokens.
- Missing expressions.
- Missing closing delimiters.
- Invalid declarations.
- Malformed function signatures.
- Invalid blocks.
- Invalid operator sequences.
- Invalid statement termination.
- Malformed generic arguments.

Parser diagnostics must include:

- Diagnostic category.
- Human-readable message.
- Source file.
- Line and column.
- Relevant source span.

The parser should recover from syntax errors where possible.

Recovery must guarantee forward progress.

A syntax error must not cause an infinite parsing loop.

# 30. Abstract Syntax Tree

The parser must generate an Abstract Syntax Tree.

The AST must represent the following categories.

### Program and Declarations

- Program
- Import Declaration
- Variable Declaration
- Function Declaration
- Struct Declaration
- Enum Declaration
- Class Declaration
- Interface Declaration

### Statements

- Block Statement
- Expression Statement
- If Statement
- While Statement
- For Statement
- Return Statement
- Break Statement
- Continue Statement
- Match Statement
- Try Statement
- Throw Statement

### Expressions

- Literal Expression
- Identifier Expression
- Unary Expression
- Binary Expression
- Assignment Expression
- Function Call
- Member Access
- Index Expression
- Propagation Expression
- Array Expression
- Tuple Expression
- Struct Initializer

### Supporting Nodes

- Type Expression
- Function Parameter
- Generic Parameter
- Match Arm
- Pattern
- Source Span

Every AST node that corresponds to source code must preserve source-location information.

# 31. Parser Implementation Requirements

The initial parser implementation must support:

1. Complete compilation-unit parsing.
2. Variable declarations.
3. Primitive expressions.
4. Unary and binary expressions.
5. Operator precedence.
6. Function calls.
7. Member access.
8. Array indexing.
9. Blocks.
10. If/else.
11. While loops.
12. For loops.
13. Function declarations.
14. Return statements.
15. Parser diagnostics.
16. Error recovery.
17. Source-span preservation.

Features not included in the initial compiler release may remain specified but must be clearly marked as unsupported by the implementation.

# 32. Compatibility

Grammar changes must be documented and reviewed for source compatibility.

New reserved keywords and syntax must be evaluated for potential conflicts with existing programs.

Breaking syntax changes must follow the language compatibility policy.

The parser must have automated unit, integration, and regression tests.

# 33. Status

This document defines the revised grammatical structure of INNELI 0.1.0.

It is a draft pending consistency validation against:

- Specification 002 — Lexical Structure.
- Specification 004 — Type System.
- Specification 005 — Expressions and Operators.
- Specification 006 — Control Flow.
- Specification 007 — Functions.
- Specification 010 — Object-Oriented Programming.
- Specification 011 — Error Handling.

The grammar must be validated with parser tests before being considered stable.

**End of Specification 003 — Syntax and Grammar**