# INNELI Language Specification
## 004 — Data Types and Type System

**Specification ID:** INL-SPEC-004  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Design

---

# 1. Introduction

This specification defines the type system of the INNELI programming language.

The type system determines the types of values, variables, expressions, functions, and data structures.

INNELI uses a statically typed and strongly typed type system.

Type checking must occur during compilation wherever possible.

The primary objectives are:

- Type safety.
- Predictable program behavior.
- Compile-time error detection.
- Reliable memory representation.
- Efficient execution.
- Developer productivity.

# 2. Type System Philosophy

INNELI follows these principles:

1. Static type checking.
2. Strong type safety.
3. Type inference.
4. Explicit type conversions.
5. Generic programming.
6. Null safety.
7. Predictable numeric behavior.
8. Clear compiler diagnostics.

# 3. Primitive Types

INNELI provides the following primitive types.

## 3.1 Integer Types

| Type | Width | Description |
|---|---|---|
| Int8 | 8-bit | Signed integer |
| Int16 | 16-bit | Signed integer |
| Int32 | 32-bit | Signed integer |
| Int64 | 64-bit | Signed integer |
| UInt8 | 8-bit | Unsigned integer |
| UInt16 | 16-bit | Unsigned integer |
| UInt32 | 32-bit | Unsigned integer |
| UInt64 | 64-bit | Unsigned integer |
| Int | 64-bit | Default signed integer |
| UInt | 64-bit | Default unsigned integer |

Integer values use fixed-width representations.

Integer overflow behavior must be explicitly defined for each arithmetic operation and compilation mode.

## 3.2 Floating-Point Types

| Type | Width | Description |
|---|---|---|
| Float32 | 32-bit | Single precision |
| Float64 | 64-bit | Double precision |

Examples:

```inneli
let price: Float32 = 99.99

let pi: Float64 = 3.141592653589793
```

Floating-point operations follow IEEE 754 semantics, subject to documented runtime and compiler behavior.

## 3.3 Boolean Type

The Bool type represents logical values.

Possible values:

- true
- false

Example:

```inneli
let isActive: Bool = true
let isComplete: Bool = false
```

Boolean values are used in conditional expressions and logical operations.

## 3.4 Character Type

The Char type represents one Unicode scalar value.

Example:

```inneli
let grade: Char = 'A'
let symbol: Char = '#'
```

A Char must represent exactly one Unicode scalar value.

## 3.5 String Type

The String type represents UTF-8 encoded text.

Example:

```inneli
let name: String = "INNELI"

let message: String = "Welcome to INNELI"
```

Strings will support:

- Concatenation.
- Comparison.
- String interpolation.
- Unicode handling.
- Substring operations.
- String searching.
- String formatting.

String indexing and character iteration semantics will be specified separately.

# 4. Special Types

## 4.1 Void

Void represents the absence of a meaningful return value.

Example:

```inneli
func greet() -> Void {
    show("Hello")
}
```

Functions without an explicit return type may default to Void when appropriate.

## 4.2 Null

Null represents the absence of a value.

Null must not be assignable to arbitrary non-optional types.

Its usage will be restricted to compatible optional contexts.

## 4.3 Never

Never represents computations that do not return normally.

Example:

```inneli
func terminate() -> Never {
    panic("Program terminated")
}
```

The exact runtime behavior will be defined in the runtime specification.

# 5. Composite Types

## 5.1 Arrays

Arrays represent ordered collections of elements of the same type.

Example:

```inneli
let numbers: Array<Int> = [10, 20, 30]
```

Array characteristics:

- Ordered elements.
- Homogeneous element types.
- Indexed access.
- Generic element type.
- Runtime bounds checking.

## 5.2 Tuples

Tuples represent fixed collections of values.

Example:

```inneli
let user: Tuple<String, Int> = ("Tushar", 21)
```

Tuple elements may have different types.

## 5.3 Structures

Structures represent user-defined composite data types.

Example:

```inneli
struct Student {
    name: String
    age: Int
}
```

Structure initialization:

```inneli
let student = Student {
    name: "Tushar",
    age: 21
}
```

## 5.4 Enumerations

Enumerations represent a fixed collection of named variants.

Example:

```inneli
enum Status {
    Pending,
    Active,
    Completed
}
```

Future versions will support associated data and generic enumerations.

## 5.5 Classes

Classes support object-oriented programming.

Example:

```inneli
class User {
    pub name: String
    pub age: Int
}
```

Class reference semantics and inheritance rules will be defined separately.

# 6. Type Inference

INNELI supports compile-time type inference.

Example:

```inneli
let age = 21
let name = "Tushar"
let price = 99.99
let active = true
```

The compiler infers:

| Expression | Inferred Type |
|---|---|
| 21 | Int |
| "Tushar" | String |
| 99.99 | Float64 |
| true | Bool |

The compiler must reject expressions whose types cannot be determined reliably.

Type inference must not introduce unpredictable runtime behavior.

# 7. Explicit Type Annotations

Developers may specify types explicitly.

Example:

```inneli
let age: Int = 21

let price: Float64 = 99.99

let name: String = "Tushar"
```

Explicit type annotations are especially useful for public APIs, function signatures, and complex expressions.

# 8. Type Conversion

INNELI prefers explicit type conversions.

Implicit conversions between unrelated types are prohibited.

Example of invalid conversion:

```inneli
let age: Int = 21

let price: Float64 = age
```

Explicit conversion:

```inneli
let price: Float64 = age.to_float64()
```

Conversion operations must define:

- Valid source types.
- Valid destination types.
- Precision loss.
- Overflow behavior.
- Failure handling.

Lossy conversions must be explicitly identifiable.

# 9. Type Checking

The compiler must perform static type checking.

Example:

```inneli
let age: Int = "Twenty"
```

Expected diagnostic:

```text
Type Error: INL-TYPE-001

Expected type: Int
Found type: String

Cannot assign a String value to a variable
declared as Int.
```

The semantic analyzer must validate:

- Variable assignments.
- Function arguments.
- Function return types.
- Arithmetic operations.
- Comparison operations.
- Conditional expressions.
- Collection element types.
- Generic type constraints.

# 10. Mutability

INNELI distinguishes immutable and mutable bindings.

Immutable:

```inneli
let age = 21
```

Mutable:

```inneli
mut score = 90

score = 95
```

Constant:

```inneli
const PI: Float64 = 3.14159
```

The compiler must reject reassignment to immutable bindings.

The exact distinction between immutable bindings and deeply immutable objects will be defined in the ownership specification.

# 11. Optional Types

Optional types represent values that may or may not exist.

Example:

```inneli
let username: Option<String> = Some("Tushar")

let nickname: Option<String> = None
```

Optional values must be explicitly handled before accessing their contained values.

Unsafe implicit null dereferencing is prohibited.

# 12. Result Types

Result types represent successful or unsuccessful operations.

Example:

```inneli
Result<Int, String>
```

Conceptual variants:

- Ok(value)
- Err(error)

Result types will be used for recoverable errors and operations that may fail.

# 13. Generic Types

INNELI will support generic programming.

Example:

```inneli
struct Box<T> {
    value: T
}
```

Generic functions:

```inneli
func identity<T>(value: T) -> T {
    return value
}
```

Generic type constraints will be supported in a future implementation stage.

# 14. Type Compatibility

Types must follow explicitly defined compatibility rules.

The compiler must not silently allow unsafe conversions.

Type compatibility will be evaluated during semantic analysis.

# 15. Numeric Operations

Numeric operations must define:

- Operand compatibility.
- Result type.
- Overflow behavior.
- Division behavior.
- Integer division.
- Floating-point division.
- Remainder behavior.

Mixed numeric operations will require explicit conversions unless a specific safe conversion rule is defined.

# 16. Function Types

INNELI will support function types.

Example:

```inneli
func calculate(a: Int, b: Int) -> Int {
    return a + b
}
```

Function signatures define parameter types and return types.

Function type compatibility will be checked during compilation.

# 17. Type Errors

The compiler must identify:

- Invalid assignments.
- Incompatible operands.
- Invalid function arguments.
- Incorrect return types.
- Invalid collection elements.
- Invalid conversions.
- Missing required type information.
- Invalid generic arguments.

Diagnostics must contain source locations and actionable explanations.

# 18. Memory Representation

Primitive types will use well-defined representations.

Composite types will follow documented runtime representation rules.

The language must maintain clear distinctions between:

- Value types.
- Reference types.
- Owned values.
- Borrowed references.
- Shared references.

Detailed memory semantics will be defined in the ownership and memory model specification.

# 19. Compatibility

Changes to type rules must be documented.

Breaking changes must be reviewed before stable releases.

Compiler conformance tests must validate type-checking behavior.

# 20. Status

This document defines the initial type system design for INNELI 0.1.0.

The specification is a draft and requires implementation validation before the stable release.