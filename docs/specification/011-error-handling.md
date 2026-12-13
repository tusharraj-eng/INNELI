# INNELI Language Specification
## 011 — Error Handling

**Specification ID:** INL-SPEC-011  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Architecture

---

# 1. Introduction

This specification defines the error handling architecture of the INNELI programming language.

INNELI aims to provide explicit, predictable, and safe error handling mechanisms.

The language must distinguish between compilation failures, recoverable operational errors, and unrecoverable runtime failures.

Developers must be able to handle expected failures without relying exclusively on exceptions.

# 2. Design Principles

The error handling system must follow these principles:

1. Explicit error handling.
2. Predictable control flow.
3. Strong type safety.
4. Clear error diagnostics.
5. Structured error information.
6. Safe error propagation.
7. Separation of recoverable and fatal failures.
8. Preservation of useful debugging information.
9. Minimal hidden control flow.
10. Consistent integration with the standard library.

# 3. Error Categories

INNELI will distinguish between the following categories.

## 3.1 Compile-Time Errors

Compile-time errors are detected during compilation.

Examples:

- Type mismatch.
- Undefined variables.
- Invalid function calls.
- Invalid imports.
- Ownership violations.
- Borrowing violations.
- Invalid syntax.

Compilation must fail when required correctness conditions are not satisfied.

## 3.2 Recoverable Errors

Recoverable errors represent expected operational failures.

Examples:

- File not found.
- Network connection failure.
- Invalid user input.
- Database connection failure.
- Permission denied.
- Parsing failure.

These errors should be represented through typed error values.

## 3.3 Fatal Runtime Errors

Fatal errors indicate conditions from which safe execution cannot continue.

Examples:

- Stack exhaustion.
- Unrecoverable runtime corruption.
- Internal virtual machine invariant violations.

Fatal runtime errors must produce useful diagnostic information.

# 4. Result Type

INNELI will provide a standard generic `Result<T, E>` type.

It represents either a successful value or an error.

Conceptual definition:

```inneli
enum Result<T, E> {
    Ok(T),
    Err(E)
}
```

Example:

```inneli
func divide(a: Float64, b: Float64) -> Result<Float64, MathError> {
    if b == 0.0 {
        return Err(MathError.DivisionByZero)
    }

    return Ok(a / b)
}
```

The type system must enforce correct handling of returned result values according to the language's error-handling rules.

# 5. Option Type

INNELI will provide an `Option<T>` type for values that may be absent.

Conceptual definition:

```inneli
enum Option<T> {
    Some(T),
    None
}
```

Example:

```inneli
func find_user(id: Int) -> Option<String> {
    if id == 1 {
        return Some("Tushar")
    }

    return None
}
```

Option values must be safely inspected before accessing their contained values.

The language must prevent implicit unsafe access to absent values.

# 6. Error Types

Developers must be able to define custom error types.

Proposed syntax:

```inneli
enum MathError {
    DivisionByZero,
    InvalidInput
}
```

Custom errors may contain additional contextual information.

Example:

```inneli
struct FileError {
    path: String,
    message: String
}
```

The exact relationship between error types, enumerations, and interfaces will follow the type-system specification.

# 7. Error Propagation

INNELI should provide concise error propagation.

Proposed syntax:

```inneli
func load_data() -> Result<String, FileError> {
    let data = File.read("data.txt")?

    return Ok(data)
}
```

The `?` operator propagates an error to the caller when the operation fails.

The compiler must verify that the enclosing function has a compatible error return type.

Error propagation must not silently discard errors.

# 8. Try and Catch

INNELI will investigate structured exception handling for exceptional runtime situations.

Proposed syntax:

```inneli
try {
    let data = File.read("data.txt")
    show(data)
}
catch error {
    show(error.message)
}
```

The compiler must validate exception handlers and their scopes.

The exception mechanism must not replace ordinary typed error handling.

# 9. Multiple Catch Handlers

Future versions may support handlers for specific error categories.

Proposed syntax:

```inneli
try {
    perform_operation()
}
catch FileError {
    show("File operation failed")
}
catch NetworkError {
    show("Network operation failed")
}
```

Handler matching must be deterministic.

# 10. Finally Block

A `finally` block may be executed after a structured exception-handling operation.

Proposed syntax:

```inneli
try {
    perform_operation()
}
catch error {
    show(error.message)
}
finally {
    cleanup()
}
```

The specification must define its behavior during normal completion, handled exceptions, and propagation.

Resource cleanup must primarily use deterministic ownership-based mechanisms rather than depending exclusively on `finally`.

# 11. Throwing Errors

INNELI may support explicit exception throwing.

Proposed syntax:

```inneli
throw ApplicationError("Operation failed")
```

Thrown errors must follow the documented exception propagation rules.

The compiler must prevent invalid exception declarations and incompatible handler behavior.

# 12. Error Propagation and Function Signatures

Functions returning recoverable errors must declare their result types.

Example:

```inneli
func read_config() -> Result<String, FileError> {
    return File.read("config.txt")
}
```

The compiler must verify that returned values match the declared function type.

Functions must not silently convert recoverable failures into successful results.

# 13. Error Conversion

INNELI may provide explicit or trait-based conversion between compatible error types.

The conversion system must avoid ambiguous or lossy error transformations.

Error conversion must preserve useful diagnostic context.

# 14. Panic and Fatal Errors

INNELI may provide a panic mechanism for unrecoverable programming conditions.

Proposed syntax:

```inneli
panic("Unexpected internal state")
```

A panic must generate a runtime diagnostic.

The language must define whether a panic can be caught or whether it always terminates the current execution context.

The initial runtime should prioritize safe termination and diagnostic quality.

# 15. Stack Traces

The runtime should provide stack traces for unhandled exceptions and fatal errors.

A stack trace should include:

- Function names.
- Source file names.
- Line numbers.
- Relevant execution frames.
- Error information.

Stack trace generation must be compatible with debug and release builds.

# 16. Error Messages

INNELI diagnostics must be understandable and actionable.

Example:

```text
Runtime Error: INL-ERR-001

Division by zero.

Location:
src/main.inl:12:18

Suggestion:
Check the denominator before performing division.
```

The runtime should preserve the original error cause when errors are wrapped or propagated.

# 17. Error Handling and Memory Safety

Error handling must integrate with the ownership and resource-management system.

The runtime must ensure that:

- Owned resources are cleaned up correctly.
- Error propagation does not leak resources.
- Invalid references are not accessed during cleanup.
- Partially initialized objects are handled safely.
- Cleanup behavior is well-defined during failure.

# 18. Asynchronous Error Handling

Asynchronous functions must provide defined error propagation behavior.

Example:

```inneli
async func load_data() -> Result<String, NetworkError> {
    let response = await network.get("/data")

    return Ok(response.body)
}
```

The async runtime must preserve errors across suspension and resumption.

Detailed asynchronous error behavior will be defined in the concurrency specification.

# 19. Error Handling in the Standard Library

Standard library APIs must document their failure behavior.

Examples include:

- File operations.
- Network operations.
- Database operations.
- Parsing.
- Serialization.
- Collection access.
- System operations.

APIs should use typed errors wherever practical.

# 20. Diagnostics and Debugging

The compiler and runtime must support:

- Error codes.
- Source locations.
- Stack traces.
- Error causes.
- Contextual messages.
- Suggested corrections where possible.

The debugger should make it possible to inspect errors and their propagation paths.

# 21. Implementation Priorities

Initial implementation:

- Result type.
- Option type.
- Custom error types.
- Basic error propagation.
- Runtime error reporting.
- Structured diagnostics.

Later implementation:

- Exception handling.
- Multiple catch handlers.
- Finally blocks.
- Error conversion.
- Stack traces.
- Panic handling.
- Asynchronous error propagation.

# 22. Compatibility

Error propagation rules, standard error types, and exception behavior are part of the language contract.

Changes must be documented and versioned.

The compiler and runtime must include error-handling conformance and regression tests.

# 23. Status

This document defines the initial error handling architecture for INNELI 0.1.0.

The specification is a draft.

The relationship between typed errors, exceptions, panic behavior, and resource cleanup must be validated through compiler and runtime prototypes before stable release.