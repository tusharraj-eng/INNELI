# INNELI Language Specification
## 004 — Data Types and Type System

**Specification ID:** INL-SPEC-004
- **Version:** 0.2.0
- **Status:** Draft — Architecture Audit Revision
- **Category:** Language Design
**Target Language Version:** INNELI 0.1.0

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

# 2. Type System Principles

INNELI follows these principles:

1. Static type checking.
2. Strong type safety.
3. Type inference.
4. Explicit type conversions.
5. Generic programming.
6. Null safety.
7. Predictable numeric behavior.
8. Clear compiler diagnostics.
9. Consistent type compatibility rules.
10. No implicit unsafe conversions.

# 3. Primitive Types

## 3.1 Integer Types

| Type | Width | Description |
|---|---:|---|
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

Integer types use fixed-width representations.

Signed integers use two's complement representation.

Unsigned integers represent non-negative values.

The compiler must validate that integer literals fit within their selected types.

## 3.2 Floating-Point Types

| Type | Width | Description |
|---|---:|---|
| Float32 | 32-bit | Single precision |
| Float64 | 64-bit | Double precision |

Examples:

```inl
let price: Float32 = 99.99
let pi: Float64 = 3.141592653589793
```

Floating-point operations follow IEEE 754 semantics.

## 3.3 Boolean Type

The Bool type represents logical values.

Supported values:

- true
- false

Example:

```inl
let isActive: Bool = true
let isComplete: Bool = false
```

Logical operations require Bool operands.

## 3.4 Character Type

The Char type represents exactly one Unicode scalar value.

Example:

```inl
let grade: Char = 'A'
let symbol: Char = '#'
```

A Char must contain exactly one Unicode scalar value.

## 3.5 String Type

String represents UTF-8 encoded text.

Example:

```inl
let name: String = "INNELI"
let message: String = "Welcome to INNELI"
```

String operations include:

- Concatenation.
- Equality comparison.
- Lexicographical comparison where defined.
- Formatting.
- Searching.
- Substring operations.
- Unicode-aware iteration.

String indexing semantics must be explicitly documented by the standard library.

# 4. Special Types

## 4.1 Void

Void represents the absence of a meaningful return value.

Example:

```inl
func greet() -> Void {
    show("Hello")
}
```

A function without an explicit return type defaults to Void.

## 4.2 Null

Null represents the null literal.

The `null` literal has the special Null type.

Null is not assignable to arbitrary types.

It is not implicitly interchangeable with Option<T>.

Optional values must use the Option<T> type and its constructors.

The initial language version may restrict standalone Null values to contexts explicitly supported by the compiler.

## 4.3 Never

Never represents computations that do not return normally.

Example:

```inl
func terminate() -> Never {
    panic("Program terminated")
}
```

Never may be used as the return type of functions that always terminate execution or never return normally.

# 5. Composite Types

## 5.1 Arrays

Arrays represent ordered collections of values of the same element type.

Example:

```inl
let numbers: Array<Int> = [10, 20, 30]
```

Array characteristics:

- Ordered elements.
- Homogeneous element types.
- Zero-based indexing.
- Generic element type.
- Runtime bounds checking.

An array literal must contain elements compatible with one inferred or explicitly declared element type.

## 5.2 Tuples

Tuples represent fixed collections of values.

Canonical tuple type syntax:

```inl
(String, Int)
```

Example:

```inl
let user: (String, Int) = ("Tushar", 21)
```

Tuple characteristics:

- Fixed number of elements.
- Potentially different element types.
- Positional element access.
- Statically known element types.

Tuple syntax must remain consistent between the grammar and type-system specifications.

## 5.3 Structures

Structures represent user-defined composite data types.

Example:

```inl
struct Student {
    name: String
    age: Int
}
```

Initialization:

```inl
let student = Student {
    name: "Tushar",
    age: 21
}
```

Structure fields have statically determined types.

## 5.4 Enumerations

Enumerations represent a fixed collection of named variants.

Example:

```inl
enum Status {
    Pending,
    Active,
    Completed
}
```

Associated data variants will be supported through the enum model.

Example:

```inl
enum Response {
    Success(Int),
    Failure(String)
}
```

## 5.5 Classes

Classes represent object-oriented reference types.

Example:

```inl
class User {
    pub name: String
    pub age: Int
}
```

Class reference semantics, inheritance, and object lifecycle are defined in Specification 010.

# 6. Type Inference

INNELI supports compile-time type inference.

Examples:

```inl
let age = 21
let name = "Tushar"
let price = 99.99
let active = true
```

Expected inferred types:

| Expression | Inferred Type |
|---|---|
| 21 | Int |
| "Tushar" | String |
| 99.99 | Float64 |
| true | Bool |

Numeric literals may receive a different type when an explicit compatible type annotation provides sufficient context.

The compiler must reject ambiguous or invalid type inference.

Type inference must remain deterministic.

# 7. Explicit Type Annotations

Developers may explicitly declare types.

Examples:

```inl
let age: Int = 21
let price: Float64 = 99.99
let name: String = "Tushar"
```

Type annotations are particularly useful for:

- Public APIs.
- Function parameters.
- Return types.
- Complex expressions.
- Generic declarations.

# 8. Type Conversion

INNELI prefers explicit type conversions.

Implicit conversions between unrelated types are prohibited.

Invalid example:

```inl
let age: Int = 21
let price: Float64 = age
```

Explicit conversion:

```inl
let price: Float64 = age.to_float64()
```

Conversions must document:

- Source type.
- Destination type.
- Precision loss.
- Overflow behavior.
- Failure behavior.

Lossy conversions must be explicitly identifiable.

The compiler must not silently perform potentially lossy conversions.

# 9. Type Compatibility

Two types are compatible only when the language explicitly defines their compatibility.

The compiler must validate:

- Assignment compatibility.
- Function argument compatibility.
- Return type compatibility.
- Operator operand compatibility.
- Collection element compatibility.
- Generic type compatibility.

Structurally similar types must not automatically be considered identical unless a specific compatibility rule permits it.

# 10. Mutability

INNELI distinguishes immutable and mutable bindings.

Immutable:

```inl
let age = 21
```

Mutable:

```inl
mut score = 90
score = 95
```

Constant:

```inl
const PI: Float64 = 3.14159
```

Rules:

- `let` creates an immutable binding.
- `mut` creates a mutable binding.
- `const` creates a compile-time constant where required by the language rules.
- Reassignment to immutable bindings is prohibited.

Binding immutability and object immutability are separate concepts.

# 11. Optional Types

Option<T> represents a value that may or may not exist.

Conceptual definition:

```inl
enum Option<T> {
    Some(T),
    None
}
```

Examples:

```inl
let username: Option<String> = Some("Tushar")

let nickname: Option<String> = None
```

Rules:

- Some(value) contains a valid value of type T.
- None represents the absence of a value.
- Optional values must be handled explicitly.
- Unsafe implicit unwrapping is prohibited.
- Accessing an absent value must not produce undefined behavior.

The compiler must validate optional handling.

# 12. Result Types

Result<T, E> represents an operation that may succeed or fail.

Conceptual definition:

```inl
enum Result<T, E> {
    Ok(T),
    Err(E)
}
```

Examples:

```inl
let response: Result<Int, String> = Ok(200)

let failure: Result<Int, String> = Err("Request failed")
```

Rules:

- Ok(value) represents successful completion.
- Err(error) represents failure.
- Both variants must carry values of their declared types.
- Result values must be handled according to the language's error-handling rules.

# 13. Generic Types

INNELI supports generic programming.

Example:

```inl
struct Box<T> {
    value: T
}
```

Generic functions:

```inl
func identity<T>(value: T) -> T {
    return value
}
```

Generic parameters must be validated during semantic analysis.

Generic constraints and advanced specialization are reserved for later implementation stages.

# 14. Numeric Type Rules

Numeric operations require compatible operand types.

The initial rules are:

1. Both operands must have compatible numeric types.
2. Mixed signed and unsigned arithmetic requires explicit conversion.
3. Mixed integer and floating-point arithmetic requires explicit conversion.
4. Arithmetic result types must be deterministic.
5. Integer overflow follows checked arithmetic rules.
6. Floating-point operations follow IEEE 754 semantics.

The result type of ordinary arithmetic between compatible operands is the corresponding operand type.

# 15. Function Types

Function types describe callable values.

Example:

```inl
func calculate(a: Int, b: Int) -> Int {
    return a + b
}
```

Function type syntax:

```inl
func(Int, Int) -> Int
```

Function type compatibility requires compatible parameter and return types according to the language's function compatibility rules.

# 16. Type Checking

The compiler must perform static type checking.

Example:

```inl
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

- Variable declarations.
- Assignments.
- Function calls.
- Function return types.
- Arithmetic operations.
- Comparison operations.
- Conditional expressions.
- Collection element types.
- Generic arguments.
- Optional values.
- Result values.

# 17. Type Errors

The compiler must identify:

- Invalid assignments.
- Incompatible operands.
- Invalid function arguments.
- Incorrect return types.
- Invalid collection elements.
- Invalid conversions.
- Ambiguous type inference.
- Invalid generic arguments.
- Invalid optional operations.
- Invalid Result operations.

Diagnostics must include source locations and actionable explanations.

# 18. Memory Representation

Primitive types must have documented representations.

Composite types must follow the runtime representation rules.

The language must distinguish between:

- Value types.
- Reference types.
- Owned values.
- Borrowed references.
- Shared references.

Detailed memory and ownership semantics are defined in Specification 008.

# 19. Compatibility

Changes to type rules must be documented.

Breaking changes must be reviewed before stable releases.

Compiler conformance tests must validate type-checking behavior.

# 20. Implementation Priorities

Initial implementation:

- Primitive types.
- Type annotations.
- Type inference for basic expressions.
- Variable assignment checking.
- Function argument checking.
- Function return checking.
- Basic arrays.
- Basic tuples.
- Numeric compatibility.
- Basic Option and Result type definitions.

Advanced generics, trait-like constraints, and complex type inference may be implemented in later releases.

# 21. Status

This document defines the revised initial type-system design for INNELI 0.1.0.

It remains a draft until validated against the grammar, expression semantics, ownership model, and runtime representation.

**End of Specification 004 — Data Types and Type System**