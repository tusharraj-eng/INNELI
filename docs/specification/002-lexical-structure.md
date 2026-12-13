# INNELI Language Specification
## 002 — Lexical Structure

**Specification ID:** INL-SPEC-002
- **Version:** 0.2.0
- **Status:** Draft — Architecture Audit Revision
- **Category:** Language Design

---

## 1. Introduction

The lexical structure specification defines how INNELI source code is converted into tokens.

The INNELI Lexer reads source code and identifies meaningful lexical elements.

These elements are represented as tokens and passed to the parser.

The lexer is responsible for:

- Recognizing keywords and identifiers.
- Recognizing numeric and textual literals.
- Recognizing operators and delimiters.
- Processing whitespace and comments.
- Preserving source positions.
- Reporting lexical errors.
- Recovering from recoverable lexical errors.
- Producing an explicit end-of-file token.

The lexer must not perform syntactic or semantic analysis.

## 2. Source File Format

INNELI source files use the `.inl` extension.

Example:

`main.inl`

Source files must use UTF-8 encoding.

The initial implementation must accept valid UTF-8 source files and reject invalid UTF-8 input with a clear diagnostic.

The initial identifier syntax uses ASCII letters, digits, and underscores.

Source text is case-sensitive.

## 3. Token Categories

The lexer must recognize these token categories:

1. Keywords.
2. Identifiers.
3. Integer literals.
4. Floating-point literals.
5. String literals.
6. Character literals.
7. Boolean literals.
8. Null literal.
9. Operators.
10. Delimiters and punctuation.
11. Newline tokens.
12. End-of-file token.

Comments and ordinary whitespace are not emitted as parser tokens.

However, source positions must be preserved.

Newlines must be represented explicitly because the initial grammar uses newline-sensitive statement termination.

## 4. Reserved Keywords

Reserved keywords cannot be used as ordinary identifiers.

### 4.1 Variables

- `let`
- `mut`
- `const`

### 4.2 Functions

- `func`
- `return`

### 4.3 Control Flow

- `if`
- `else`
- `for`
- `while`
- `break`
- `continue`
- `match`
- `in`

### 4.4 Types and Structures

- `class`
- `struct`
- `interface`
- `enum`

### 4.5 Modules

- `import`
- `export`
- `as`

### 4.6 Error Handling

- `try`
- `catch`
- `finally`
- `throw`

### 4.7 Logical Operations

- `and`
- `or`
- `not`

### 4.8 Asynchronous Programming

- `async`
- `await`

### 4.9 Access Control

- `pub`
- `private`

### 4.10 Object-Oriented Programming

- `extends`
- `implements`
- `override`
- `abstract`
- `static`
- `final`

### 4.11 Special Keywords

- `true`
- `false`
- `null`
- `self`
- `super`

The word `init` is not a reserved keyword. It is an ordinary identifier used as a constructor name.

The word `spawn` is not a reserved keyword in this version. It may be provided through the concurrency API.

Future language features may introduce additional keywords. Such additions must consider source compatibility.

## 5. Identifiers

Identifiers represent names of variables, functions, classes, modules, and other declared entities.

Rules:

- An identifier must begin with an ASCII letter or underscore.
- Remaining characters may contain ASCII letters, digits, and underscores.
- Identifiers are case-sensitive.
- Reserved keywords cannot be used as ordinary identifiers.
- Identifiers must not contain whitespace.
- Identifiers must not contain punctuation.

Valid identifiers:

```inl
name
student_age
_total
user123
calculateSum
INNELI
```

Invalid identifiers:

```inl
123name
student-age
first name
```

## 6. Integer Literals

INNELI supports four integer literal formats.

### 6.1 Decimal

```inl
let a = 10
let b = 100
let c = 2026
```

### 6.2 Binary

Binary literals use the `0b` or `0B` prefix.

```inl
let value = 0b1010
```

### 6.3 Octal

Octal literals use the `0o` or `0O` prefix.

```inl
let value = 0o12
```

### 6.4 Hexadecimal

Hexadecimal literals use the `0x` or `0X` prefix.

```inl
let value = 0xFF
```

### 6.5 Digit Separators

Underscores may separate digits for readability.

```inl
let population = 1_000_000
let binary = 0b1010_1100
let hexadecimal = 0xFF_AA
```

An underscore:

- Must appear between valid digits.
- Must not appear at the beginning or end of a digit sequence.
- Must not appear immediately after a numeric prefix.
- Must not appear consecutively.

Invalid examples:

```inl
let a = _100
let b = 100_
let c = 1__000
let d = 0x_FF
```

The lexer must detect malformed numeric literals and produce meaningful diagnostics.

Integer range validation belongs to the semantic analysis and type-checking stages.

## 7. Floating-Point Literals

Floating-point literals use decimal notation.

Examples:

```inl
let price = 99.99
let pi = 3.14159
let scientific = 1.5e10
let negative = -12.5
```

The exponent marker may use `e` or `E`.

An exponent may contain an optional sign.

Examples:

```inl
let a = 1e10
let b = 2.5E-4
let c = 3.0e+8
```

A floating-point literal must contain a valid significand and, when present, a valid exponent.

A decimal point is part of a floating-point literal only when followed by a valid fractional digit.

This rule ensures that range expressions can be tokenized correctly.

For example:

```inl
let range = 1..10
let decimal = 1.25
```

The first expression must produce an integer token followed by a range operator and another integer token.

The second expression must produce one floating-point token.

Floating-point type selection and precision are defined in the type-system specification.

## 8. String Literals

Strings use double quotation marks.

Examples:

```inl
let name = "INNELI"
let message = "Welcome to INNELI"
```

Supported escape sequences:

| Escape | Meaning |
|---|---|
| `\n` | New line |
| `\t` | Tab |
| `\r` | Carriage return |
| `\\` | Backslash |
| `\"` | Double quotation mark |
| `\0` | Null character |

Invalid escape sequences must produce lexical diagnostics.

An unterminated string must produce an error with its source location.

Raw strings and multiline strings are not included in the initial lexical implementation.

String interpolation will be designed separately.

## 9. Character Literals

Character literals use single quotation marks.

Examples:

```inl
let grade = 'A'
let symbol = '#'
let newline = '\n'
```

A character literal represents exactly one Unicode scalar value.

A character literal must contain exactly one valid character after escape processing.

Invalid examples:

```inl
let a = ''
let b = 'AB'
```

Invalid escape sequences and unterminated character literals must produce diagnostics.

## 10. Boolean and Null Literals

Boolean literals:

```inl
true
false
```

Null literal:

```inl
null
```

These are reserved keywords and must be emitted as dedicated literal tokens.

Their type-system behavior is defined in the type-system specification.

## 11. Operators

The lexer must recognize the following operators.

### 11.1 Arithmetic Operators

```text
+  -  *  /  %
```

### 11.2 Assignment Operators

```text
=  +=  -=  *=  /=  %=
```

### 11.3 Comparison Operators

```text
==  !=  <  >  <=  >=
```

### 11.4 Logical Operators

```text
and  or  not  !
```

### 11.5 Bitwise Operators

```text
&  |  ^  ~  <<  >>
```

### 11.6 Range Operators

```text
..  ..=
```

### 11.7 Other Operators

```text
->  =>  ?  .
```

The `?` operator is used for error propagation.

The `!` operator is a unary logical negation operator.

Operator precedence, associativity, and evaluation behavior are defined in the expressions-and-operators specification.

### 11.8 Longest-Match Rule

The lexer must use maximal munch, also known as the longest-match rule.

When multiple operators share a prefix, the lexer must select the longest valid operator.

Examples:

```text
=    -> EQUAL
==   -> EQUAL_EQUAL

<    -> LESS
<=   -> LESS_EQUAL
<<   -> SHIFT_LEFT

.    -> DOT
..   -> RANGE
..=  -> RANGE_INCLUSIVE

%    -> PERCENT
%=   -> PERCENT_EQUAL
```

This rule is mandatory for deterministic tokenization.

## 12. Delimiters and Punctuation

The initial delimiter and punctuation set is:

```text
(  )
{  }
[  ]
,  :  ;  .
```

The lexer must produce distinct token kinds for each delimiter.

Semicolons are optional at statement boundaries where permitted by the grammar.

## 13. Comments

INNELI supports single-line comments:

```inl
// This is a single-line comment
```

It also supports block comments:

```inl
/*
This is a block comment.
It can span multiple lines.
*/
```

Nested block comments are not supported in the initial version.

An unterminated block comment must produce a lexical diagnostic.

Comments must not produce ordinary parser tokens.

However, newlines occurring inside comments must still be preserved as newline tokens.

## 14. Whitespace and Newlines

Whitespace characters include:

- Space.
- Horizontal tab.
- Carriage return.
- Line feed.

Spaces and tabs separate lexical elements and are ignored by the parser.

Newline handling must preserve statement boundaries.

The lexer must recognize:

- LF (`\n`).
- CRLF (`\r\n`).
- CR (`\r`).

CRLF must be treated as one logical newline.

The lexer must emit a `NEWLINE` token for each logical line break outside string literals.

Newlines inside multiline block comments must also be preserved.

The parser will determine whether a newline terminates a statement based on grammatical context.

## 15. Source Position Tracking

Every emitted token must contain source location information.

Required information:

- Starting byte offset.
- Ending byte offset.
- Starting line.
- Starting column.
- Ending line.
- Ending column.

Byte offsets are zero-based and use UTF-8 byte positions.

Line and column numbers are one-based.

Columns count Unicode scalar values rather than UTF-8 bytes.

A tab counts as one logical source column. Editors may apply their own visual tab width.

Source spans must use a consistent convention:

- Start offset is inclusive.
- End offset is exclusive.

Source position information will be used by compiler diagnostics, source maps, and editor integrations.

## 16. Token Representation

Each token must contain:

- Token kind.
- Source span.
- Optional literal value or decoded payload.

The lexer must distinguish between identifiers and reserved keywords.

The lexer must distinguish integer literals from floating-point literals.

String and character token payloads should contain decoded values while retaining the original source span.

The exact Rust data structures will be defined during implementation.

## 17. Error Reporting and Recovery

The lexer must detect:

- Invalid UTF-8 input.
- Unterminated strings.
- Unterminated character literals.
- Invalid escape sequences.
- Invalid numeric literals.
- Invalid digit separators.
- Unexpected characters.
- Unterminated block comments.

Every lexical diagnostic should include:

- Error category.
- Source span.
- Human-readable message.

The lexer should recover from recoverable errors where possible and continue scanning to report additional diagnostics.

Recovery must always guarantee forward progress to prevent infinite scanning loops.

## 18. End-of-File Token

The lexer must generate an explicit EOF token after processing the complete source file.

The EOF token must have a valid source position at the end of the source.

The parser will use EOF to detect the end of input reliably.

The lexer must emit exactly one EOF token.

## 19. Tokenization Example

Source code:

```inl
let name: String = "INNELI"
let version = 0.1

show(name)
```

Expected conceptual token sequence:

```text
LET
IDENTIFIER(name)
COLON
IDENTIFIER(String)
EQUAL
STRING("INNELI")
NEWLINE

LET
IDENTIFIER(version)
EQUAL
FLOAT(0.1)
NEWLINE

NEWLINE

IDENTIFIER(show)
LEFT_PAREN
IDENTIFIER(name)
RIGHT_PAREN
NEWLINE

EOF
```

The exact treatment of a trailing newline must be consistent with the parser contract.

## 20. Compatibility

Lexical changes that affect previously valid source code must be documented.

Adding a new reserved keyword may make an existing identifier invalid.

Therefore, reserved keyword additions require compatibility consideration.

The lexer must follow the language edition and compatibility rules defined by the security-and-compatibility specification.

## 21. Implementation Requirements

The initial lexer implementation must include:

1. Source text handling.
2. Token definitions.
3. Keyword recognition.
4. Identifier scanning.
5. Integer scanning.
6. Floating-point scanning.
7. String scanning.
8. Character scanning.
9. Operator recognition.
10. Delimiter recognition.
11. Comment handling.
12. Newline preservation.
13. Source span tracking.
14. Error diagnostics.
15. EOF generation.

The implementation must include unit tests for valid and invalid lexical inputs.

## 22. Status

This document defines the revised lexical design for INNELI 0.1.0.

The specification remains a draft until it has been cross-checked against the grammar, expression, type-system, and error-handling specifications.

**End of Specification 002 — Lexical Structure**