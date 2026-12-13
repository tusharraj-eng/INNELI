# INNELI Language Specification
## 005 — Expressions and Operators

**Specification ID:** INL-SPEC-005  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Design

---

# 1. Introduction

This specification defines expressions, operators, operator precedence, associativity, and expression evaluation rules in the INNELI programming language.

An expression represents a computation that produces a value.

The INNELI compiler must parse expressions, validate operand types, and generate appropriate executable instructions.

# 2. Expression Design Principles

INNELI expressions follow these principles:

1. Predictable evaluation.
2. Consistent operator behavior.
3. Explicit type compatibility.
4. Well-defined precedence.
5. Well-defined associativity.
6. Safe arithmetic operations.
7. Short-circuit logical evaluation.
8. Clear compiler diagnostics.

# 3. Expression Categories

INNELI supports the following expression categories:

- Literal expressions.
- Identifier expressions.
- Arithmetic expressions.
- Comparison expressions.
- Logical expressions.
- Assignment expressions.
- Unary expressions.
- Function call expressions.
- Member access expressions.
- Index expressions.
- Range expressions.
- Array expressions.
- Tuple expressions.
- Conditional expressions.
- Match expressions.

# 4. Arithmetic Operators

Arithmetic operators perform mathematical operations.

| Operator | Name | Operation |
|---|---|---|
| + | Addition | Adds operands |
| - | Subtraction | Subtracts operands |
| * | Multiplication | Multiplies operands |
| / | Division | Divides operands |
| % | Remainder | Calculates remainder |

Example:

```inneli
let a: Int = 20
let b: Int = 10

let addition = a + b
let subtraction = a - b
let multiplication = a * b
let division = a / b
let remainder = a % b
```

Expected output:

```text
30
10
200
2
0
```

Arithmetic operators must validate operand compatibility during semantic analysis.

# 5. Comparison Operators

Comparison operators produce a Bool result.

| Operator | Meaning |
|---|---|
| == | Equal |
| != | Not Equal |
| > | Greater Than |
| < | Less Than |
| >= | Greater Than or Equal |
| <= | Less Than or Equal |

Example:

```inneli
let age = 21

show(age == 21)
show(age > 18)
show(age < 18)
```

Expected output:

```text
true
true
false
```

Comparison operations must only be supported for compatible types.

# 6. Logical Operators

INNELI supports three logical operators.

| Operator | Meaning |
|---|---|
| and | Logical AND |
| or | Logical OR |
| not | Logical NOT |

Example:

```inneli
let age = 21
let hasPermission = true

let allowed = age >= 18 and hasPermission

show(allowed)
```

Logical operators accept Bool operands.

Their result type is Bool.

# 7. Short-Circuit Evaluation

INNELI supports short-circuit evaluation for logical operators.

For `and`, the right operand is evaluated only when the left operand is true.

For `or`, the right operand is evaluated only when the left operand is false.

Example:

```inneli
let result = false and expensiveCheck()

let allowed = true or expensiveCheck()
```

In both expressions, `expensiveCheck()` must not execute.

Short-circuit behavior must be preserved by the compiler.

# 8. Assignment Operators

Assignment operators modify mutable variables.

Supported operators:

| Operator | Meaning |
|---|---|
| = | Assignment |
| += | Addition assignment |
| -= | Subtraction assignment |
| *= | Multiplication assignment |
| /= | Division assignment |
| %= | Remainder assignment |

Example:

```inneli
mut score = 100

score += 10
score -= 5
score *= 2
score /= 5
```

Assignment to immutable variables must produce a compile-time error.

Compound assignment operators must preserve the type and overflow rules of their corresponding arithmetic operations.

Assignment expressions are right-associative.

# 9. Bitwise Operators

Bitwise operators perform operations on individual bits.

| Operator | Name |
|---|---|
| & | Bitwise AND |
| \| | Bitwise OR |
| ^ | Bitwise XOR |
| ~ | Bitwise NOT |
| << | Left Shift |
| >> | Right Shift |

Example:

```inneli
let a: UInt8 = 12
let b: UInt8 = 10

let result = a & b
```

Bitwise operators are restricted to supported integer types.

Shift behavior, including invalid shift amounts, must be explicitly validated.

# 10. Unary Operators

Unary operators operate on a single operand.

Initial supported operators:

| Operator | Description |
|---|---|
| + | Unary positive |
| - | Unary negative |
| not | Logical NOT |
| ~ | Bitwise NOT |

Example:

```inneli
let value = 10

let negative = -value
let positive = +value

let active = not false
```

Unary operators must validate operand types.

# 11. Range Operators

INNELI supports range expressions.

Exclusive range:

```inneli
let numbers = 0..10
```

The range represents values from 0 through 9.

Inclusive range:

```inneli
let numbers = 0..=10
```

The range includes both endpoints.

Ranges must define:

- Start value.
- End value.
- Inclusive or exclusive endpoint.
- Iteration behavior.
- Integer overflow behavior.

Range expressions will initially support compatible integer endpoints.

# 12. Function Call Operators

Functions are invoked using parentheses.

Example:

```inneli
func add(a: Int, b: Int) -> Int {
    return a + b
}

let result = add(10, 20)
```

The compiler must validate:

- Function existence.
- Argument count.
- Argument types.
- Return type.

# 13. Member Access

The dot operator accesses members of structures, classes, modules, and other supported types.

Example:

```inneli
let student = Student {
    name: "Tushar",
    age: 21
}

show(student.name)
```

The compiler must validate that the requested member exists and is accessible.

# 14. Index Access

Index expressions access elements in supported collections.

Example:

```inneli
let numbers = [10, 20, 30]

show(numbers[0])
```

The initial array indexing convention is zero-based.

Runtime bounds checking must prevent invalid memory access.

# 15. Operator Precedence

Operators are evaluated according to the following precedence table.

Higher priority operators are evaluated first.

| Priority | Operators | Description |
|---|---|---|
| 1 | `()` `[]` `.` | Calls, indexing, member access |
| 2 | `+` `-` `not` `~` | Unary operators |
| 3 | `*` `/` `%` | Multiplication and division |
| 4 | `+` `-` | Addition and subtraction |
| 5 | `<<` `>>` | Bitwise shifts |
| 6 | `<` `>` `<=` `>=` | Comparisons |
| 7 | `==` `!=` | Equality |
| 8 | `&` | Bitwise AND |
| 9 | `^` | Bitwise XOR |
| 10 | `\|` | Bitwise OR |
| 11 | `and` | Logical AND |
| 12 | `or` | Logical OR |
| 13 | `=` `+=` `-=` `*=` `/=` `%=` | Assignment |

Parentheses can explicitly control evaluation order.

Example:

```inneli
let result = (10 + 5) * 2
```

Result:

```text
30
```

# 16. Associativity

Associativity determines evaluation direction when operators have equal precedence.

Initial rules:

- Arithmetic binary operators: Left-associative.
- Comparison operators: Non-associative.
- Logical AND: Left-associative.
- Logical OR: Left-associative.
- Assignment operators: Right-associative.
- Unary operators: Right-to-left nesting.

Example:

```inneli
let result = 20 - 5 - 3
```

Evaluation:

```text
(20 - 5) - 3
= 12
```

Chained comparisons must use explicit logical operators.

Example:

```inneli
let valid = age >= 18 and age <= 60
```

# 17. Evaluation Order

INNELI uses left-to-right evaluation for function arguments and ordinary binary operand evaluation.

Logical operators follow their short-circuit rules.

Assignment evaluation must evaluate the assignment target and value according to explicitly defined language rules.

The compiler must preserve observable program behavior during optimization.

# 18. Numeric Division

Integer division and floating-point division have different semantics.

Integer example:

```inneli
let result: Int = 10 / 3
```

Result:

```text
3
```

Integer division truncates toward zero.

Floating-point example:

```inneli
let result: Float64 = 10.0 / 3.0
```

The result is approximately:

```text
3.3333333333333335
```

Division by zero must have documented behavior.

Integer division by zero must produce a runtime error.

Floating-point division follows the documented IEEE 754 behavior.

# 19. Integer Overflow

Integer arithmetic must use defined overflow semantics.

INNELI will provide:

- Checked arithmetic.
- Wrapping arithmetic.
- Explicit overflow handling APIs.

Ordinary integer arithmetic will be checked in the initial safe execution mode.

Overflow must never silently cause undefined program behavior.

The compiler may provide optimized arithmetic in release mode only when language semantics are preserved.

# 20. Floating-Point Behavior

Floating-point operations follow IEEE 754 semantics.

The language must document:

- Positive infinity.
- Negative infinity.
- NaN.
- Signed zero.
- Floating-point rounding.
- Comparison behavior.

NaN must follow IEEE 754 comparison behavior.

# 21. Expression Type Checking

The semantic analyzer must validate:

- Operand compatibility.
- Operator compatibility.
- Result types.
- Assignment mutability.
- Function call signatures.
- Comparison compatibility.
- Numeric conversions.

Invalid expressions must generate meaningful compile-time diagnostics.

# 22. Error Diagnostics

Example:

```inneli
let result = 10 + "Hello"
```

Expected diagnostic:

```text
Type Error: INL-EXPR-001

Cannot apply operator '+' to operands
of type Int and String.

Location: main.inl:1
```

Division by zero:

```text
Runtime Error: INL-RUN-001

Integer division by zero.

Location: main.inl:1
```

# 23. Grammar Integration

The expression grammar must recognize the operators defined in this specification.

The parser must implement the documented precedence and associativity rules.

Assignment targets must be validated separately from ordinary expressions.

# 24. Compatibility

Operator behavior must remain consistent across compatible compiler releases.

Breaking changes to precedence, associativity, or evaluation order must be documented.

# 25. Status

This document defines the initial expressions and operators design for INNELI 0.1.0.

The specification is a draft and must be validated through parser, semantic analyzer, and runtime conformance tests.