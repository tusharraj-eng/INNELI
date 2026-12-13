# INNELI Language Specification
## 007 — Functions and Procedures

**Specification ID:** INL-SPEC-007  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Design

---

# 1. Introduction

This specification defines functions, procedures, parameters, return values, function calls, recursion, closures, and related function features in the INNELI programming language.

Functions are fundamental building blocks for reusable and modular software development.

INNELI aims to provide a flexible function system supporting procedural, functional, and object-oriented programming.

# 2. Design Principles

INNELI functions follow these principles:

1. Strongly typed parameters.
2. Explicit return types for public APIs.
3. Type inference for local function declarations where appropriate.
4. Predictable function execution.
5. Safe parameter passing.
6. Defined function scope.
7. Reliable return behavior.
8. Support for recursion.
9. Generic function support.
10. Efficient function calls.

# 3. Function Declaration

Functions are declared using the `func` keyword.

Example:

```inneli
func greet() {
    show("Welcome to INNELI!")
}
```

Grammar:

```ebnf
function_declaration =
    [ "pub" ],
    [ "async" ],
    "func",
    identifier,
    [ generic_parameters ],
    "(",
    [ parameter_list ],
    ")",
    [ "->", type_expression ],
    block_statement ;
```

Functions must have a valid identifier unless they are anonymous functions.

# 4. Function Parameters

Parameters represent input values accepted by a function.

Example:

```inneli
func greet(name: String) {
    show("Hello, " + name)
}
```

Function parameters must have declared types in the initial language specification.

Grammar:

```ebnf
parameter_list =
    parameter,
    { ",", parameter } ;

parameter =
    identifier,
    ":",
    type_expression ;
```

The compiler must validate:

- Parameter names.
- Parameter types.
- Duplicate parameter declarations.
- Argument count.
- Argument type compatibility.

# 5. Return Types

Functions may return values.

Example:

```inneli
func add(a: Int, b: Int) -> Int {
    return a + b
}
```

Functions without an explicit return type default to Void when type inference confirms that no meaningful value is returned.

Example:

```inneli
func greet() {
    show("Hello")
}
```

Functions with non-Void return types must return a compatible value on every reachable execution path.

# 6. Return Statements

The `return` keyword terminates the current function and optionally returns a value.

Example:

```inneli
func calculate() -> Int {
    return 100
}
```

Returning an incompatible type must generate a compile-time error.

Example:

```inneli
func calculate() -> Int {
    return "Hello"
}
```

Expected diagnostic:

```text
Type Error: INL-FUNC-001

Expected return type: Int
Found return type: String
```

# 7. Function Calls

Functions are invoked using parentheses.

Example:

```inneli
func add(a: Int, b: Int) -> Int {
    return a + b
}

let result = add(10, 20)
```

The compiler must verify:

- Function existence.
- Argument count.
- Argument types.
- Parameter compatibility.
- Return type.

Calling an undefined function must generate a diagnostic.

# 8. Named Arguments

INNELI will support named function arguments.

Example:

```inneli
func createUser(
    name: String,
    age: Int
) {
    show(name)
    show(age)
}

createUser(
    name: "Tushar",
    age: 21
)
```

Named arguments allow developers to explicitly identify the destination parameter.

Rules:

- Named arguments must reference valid parameter names.
- A parameter cannot receive multiple values.
- Required parameters must receive values.
- Argument types must match parameter types.

The initial implementation will support positional and named arguments separately.

Mixed positional and named argument ordering will be specified before implementation.

# 9. Default Parameters

INNELI will support default parameter values.

Example:

```inneli
func greet(name: String, message: String = "Hello") {
    show(message + " " + name)
}

greet("Tushar")

greet("Tushar", "Welcome")
```

The first call uses the default message.

The second call provides an explicit message.

Rules:

- Default expressions must satisfy the declared parameter type.
- Parameters with defaults may be omitted.
- Required parameters cannot be omitted.
- Default values must be evaluated according to documented call semantics.

# 10. Function Overloading

INNELI will support function overloading.

Multiple functions may share the same name when their signatures are distinguishable.

Example:

```inneli
func display(value: Int) {
    show(value)
}

func display(value: String) {
    show(value)
}

display(100)
display("INNELI")
```

The compiler selects the correct function using static argument types.

Overload resolution must be deterministic.

Functions cannot be overloaded solely by changing their return type.

Ambiguous overload resolution must produce a compile-time error.

# 11. Recursion

INNELI supports recursive function calls.

Example:

```inneli
func factorial(n: Int) -> Int {

    if n <= 1 {
        return 1
    }

    return n * factorial(n - 1)
}

let result = factorial(5)
```

Expected output:

```text
120
```

The runtime must manage recursive function calls using a well-defined call stack or equivalent execution mechanism.

Stack exhaustion must be handled safely.

# 12. Generic Functions

INNELI will support generic functions.

Example:

```inneli
func identity<T>(value: T) -> T {
    return value
}

let number = identity(100)

let name = identity("Tushar")
```

Generic parameters must be resolved through type inference or explicit type arguments.

Future versions will support generic constraints.

# 13. Anonymous Functions

INNELI will support anonymous functions.

Proposed syntax:

```inneli
let add = func(a: Int, b: Int) -> Int {
    return a + b
}
```

Anonymous functions do not require a declared function name.

Their parameter and return types must be validated.

# 14. Closures

Closures are functions that can capture variables from their surrounding lexical environment.

Proposed syntax:

```inneli
func createCounter() {
    mut count = 0

    return func() {
        count += 1
        return count
    }
}
```

Closure implementation must define:

- Variable capture.
- Capture ownership.
- Mutable captures.
- Lifetime behavior.
- Memory management.
- Closure invocation.

Closure capture semantics must remain compatible with the ownership and memory model.

# 15. Higher-Order Functions

Higher-order functions accept functions as parameters or return functions.

Example:

```inneli
func apply(
    value: Int,
    operation: func(Int) -> Int
) -> Int {
    return operation(value)
}
```

Usage:

```inneli
let result = apply(10, func(x: Int) -> Int {
    return x * 2
})
```

Expected result:

```text
20
```

Function types must be supported by the semantic analyzer and runtime.

# 16. Variadic Parameters

INNELI may support variadic functions.

Proposed syntax:

```inneli
func sum(...numbers: Array<Int>) -> Int {
    mut total = 0

    for number in numbers {
        total += number
    }

    return total
}
```

Variadic parameters must define:

- Argument collection behavior.
- Element type.
- Parameter position restrictions.
- Runtime representation.

Variadic parameters are planned for a later implementation stage.

# 17. Function Visibility

INNELI uses explicit visibility modifiers.

Public function:

```inneli
pub func calculate() -> Int {
    return 100
}
```

Private function:

```inneli
private func internalHelper() {
    show("Internal operation")
}
```

Functions without an explicit public modifier are private to their defining module by default.

Visibility rules will be integrated with the module system.

# 18. Function Scope

Every function creates its own lexical scope.

Parameters are accessible within the function body.

Local variables are accessible within their declaring scope and nested scopes.

Local variables must not be accessible outside their defining function.

# 19. Function Call Evaluation

Function arguments are evaluated from left to right.

The runtime must preserve this evaluation order.

The function call mechanism must define:

- Argument evaluation.
- Parameter binding.
- Call frame creation.
- Function execution.
- Return value handling.
- Call frame destruction.

# 20. Call Stack

The INNELI runtime must support function invocation and return.

The execution environment must maintain the necessary function execution state.

A call frame may contain:

- Function identifier.
- Local variables.
- Parameter values.
- Return location.
- Temporary values.
- Relevant execution metadata.

The exact bytecode calling convention will be defined in the virtual machine specification.

# 21. Async Functions

INNELI will support asynchronous functions.

Proposed syntax:

```inneli
async func fetchData() {
    show("Fetching data")
}
```

Invocation:

```inneli
async func main() {
    await fetchData()
}
```

Async functions must integrate with the INNELI concurrency and runtime model.

Their execution and scheduling behavior will be specified separately.

# 22. Function Diagnostics

The compiler must detect:

- Undefined functions.
- Duplicate declarations.
- Invalid argument counts.
- Incompatible argument types.
- Invalid return types.
- Missing return paths.
- Ambiguous overloads.
- Invalid generic arguments.
- Invalid function visibility.
- Invalid async/await usage.

Diagnostics must include source locations and actionable explanations.

# 23. Implementation Priorities

Function features will be implemented incrementally.

Initial implementation:

- Function declarations.
- Typed parameters.
- Function calls.
- Return values.
- Void functions.
- Recursion.
- Compile-time function checking.

Later implementation:

- Named arguments.
- Default parameters.
- Function overloading.
- Generic functions.
- Anonymous functions.
- Closures.
- Higher-order functions.
- Variadic parameters.
- Async functions.

# 24. Compatibility

Function calling conventions and public function signatures must follow documented compatibility rules.

Breaking changes must be documented.

Compiler conformance tests must validate function declaration, invocation, and return behavior.

# 25. Status

This document defines the initial function system design for INNELI 0.1.0.

The specification is a draft and requires validation through parser, semantic analyzer, bytecode compiler, and runtime implementations.