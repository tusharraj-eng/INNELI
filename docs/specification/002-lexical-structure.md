# INNELI Language Specification
## 002 — Lexical Structure

**Specification ID:** INL-SPEC-002  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Design

---

## 1. Introduction

The lexical structure specification defines how INNELI source code is converted into tokens.

The INNELI Lexer is responsible for reading source code character by character and identifying meaningful lexical elements.

These elements are represented as tokens and passed to the parser.

## 2. Source File Format

INNELI source files use the `.inl` extension.

Example:

`main.inl`

INNELI source code uses UTF-8 encoding.

The initial identifier syntax will use ASCII letters, digits, and underscores.

## 3. Token Categories

The Lexer must recognize the following token categories:

1. Keywords
2. Identifiers
3. Integer Literals
4. Floating-Point Literals
5. String Literals
6. Character Literals
7. Boolean Literals
8. Operators
9. Delimiters
10. Comments
11. End-of-File

Whitespace and comments are ignored by the parser but their source positions must remain available for diagnostics.

## 4. Reserved Keywords

The initial reserved keyword set is:

### Variables
- let
- mut
- const

### Functions
- func
- return

### Control Flow
- if
- else
- for
- while
- break
- continue
- match
- in

### Types and Structures
- class
- struct
- interface
- enum

### Modules
- import
- export
- as

### Error Handling
- try
- catch
- finally
- throw

### Logical Operations
- and
- or
- not

### Asynchronous Programming
- async
- await

### Access Control
- pub
- private

### Special Keywords
- true
- false
- null
- self
- super

The reserved keyword set may evolve before the first stable release.

## 5. Identifiers

Identifiers represent names of variables, functions, classes, modules, and other declared entities.

Rules:

- An identifier must begin with an ASCII letter or underscore.
- Remaining characters may contain letters, digits, and underscores.
- Identifiers are case-sensitive.
- Reserved keywords cannot be used as ordinary identifiers.

Valid identifiers:

```inneli
name
student_age
_total
user123
calculateSum
```

Invalid identifiers:

```inneli
123name
student-age
first name
```

## 6. Integer Literals

INNELI supports decimal integer literals.

Examples:

```inneli
let a = 10
let b = 100
let c = 2026
```

The language will also support:

- Binary literals: 0b1010
- Octal literals: 0o12
- Hexadecimal literals: 0xFF

Underscores may separate digits for readability.

Example:

```inneli
let population = 1_000_000
```

Invalid numeric forms must produce clear lexical errors.

## 7. Floating-Point Literals

Floating-point values use decimal notation.

Examples:

```inneli
let price = 99.99
let pi = 3.14159
let scientific = 1.5e10
```

Floating-point type selection and precision are defined in the type-system specification.

## 8. String Literals

Strings use double quotation marks.

Example:

```inneli
let name = "Tushar"
let message = "Welcome to INNELI"
```

Supported escape sequences:

- \n — New line
- \t — Tab
- \r — Carriage return
- \\ — Backslash
- \" — Double quotation mark
- \0 — Null character

String interpolation will be designed separately.

## 9. Character Literals

Character literals use single quotation marks.

Example:

```inneli
let grade = 'A'
let symbol = '#'
```

A character literal represents exactly one Unicode scalar value.

## 10. Boolean Literals

Boolean literals:

```inneli
true
false
```

These are reserved keywords.

## 11. Operators

The initial operator set includes:

### Arithmetic

```text
+  -  *  /  %
```

### Assignment

```text
=  +=  -=  *=  /=
```

### Comparison

```text
==  !=  <  >  <=  >=
```

### Logical

```text
and  or  not
```

### Bitwise

```text
&  |  ^  ~  <<  >>
```

### Other

```text
->  =>  .  ..  ..
```

Operator precedence and associativity will be defined in the expression specification.

## 12. Delimiters

The initial delimiter set:

```text
(  )
{  }
[  ]
,  :  ;  .
```

Semicolons will be optional at statement boundaries where grammar permits.

## 13. Comments

INNELI supports single-line comments:

```inneli
// This is a single-line comment
```

It also supports block comments:

```inneli
/*
This is a block comment.
It can span multiple lines.
*/
```

Nested block comments are not supported in the initial version.

Comments must be ignored during normal parsing.

## 14. Whitespace

Whitespace characters include:

- Space
- Tab
- Carriage Return
- Line Feed

Whitespace separates lexical elements.

The Lexer must track line and column positions.

## 15. Source Position Tracking

Every token must contain source location information.

Required information:

- Starting byte offset
- Ending byte offset
- Starting line
- Starting column
- Ending line
- Ending column

This information will be used by compiler diagnostics and editor integrations.

## 16. Error Reporting

The Lexer must detect:

- Unterminated strings.
- Invalid escape sequences.
- Invalid numeric literals.
- Unexpected characters.
- Invalid character literals.

Errors should include source location and a meaningful explanation.

The Lexer should recover from recoverable errors where possible to report multiple diagnostics in one compilation.

## 17. End-of-File Token

The Lexer must generate an explicit EOF token after processing the complete source file.

This allows the parser to detect the end of input reliably.

## 18. Example

Source code:

```inneli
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

LET
IDENTIFIER(version)
EQUAL
FLOAT(0.1)

IDENTIFIER(show)
LEFT_PAREN
IDENTIFIER(name)
RIGHT_PAREN

EOF
```

## 19. Compatibility

Lexical changes that affect previously valid source code must be documented.

Reserved keyword additions require compatibility consideration.

## 20. Status

This document defines the initial lexical design for INNELI 0.1.0.

The specification is a draft and must be reviewed before stable implementation.