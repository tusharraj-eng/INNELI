# INNELI Language Specification
## 013 — Runtime and Execution Model

**Specification ID:** INL-SPEC-013  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Compiler and Runtime Architecture

---

# 1. Introduction

This specification defines the execution architecture and runtime model of the INNELI programming language.

INNELI will initially use a custom bytecode format and a custom virtual machine.

The compiler and runtime implementation will primarily use Rust.

The runtime must provide a reliable execution environment for INNELI programs while maintaining compatibility with the language's type system, ownership model, error handling, modules, and concurrency architecture.

The initial implementation will prioritize correctness, portability, security, and maintainability.

# 2. Design Principles

The runtime architecture must follow these principles:

1. Predictable execution.
2. Memory safety.
3. Bytecode verification.
4. Cross-platform portability.
5. Modular architecture.
6. Efficient execution.
7. Clear runtime diagnostics.
8. Deterministic language semantics.
9. Secure execution boundaries.
10. Extensibility for future backends.
11. Compatibility across compiler and runtime versions.
12. Comprehensive testing.

# 3. Execution Architecture

INNELI will initially use a compiler-to-bytecode execution model.

The execution pipeline is:

```text
INNELI SOURCE CODE
        |
        v
      LEXER
        |
        v
      PARSER
        |
        v
       AST
        |
        v
 SEMANTIC ANALYSIS
        |
        v
       HIR
        |
        v
       MIR
        |
        v
 BYTECODE COMPILER
        |
        v
 BYTECODE VERIFIER
        |
        v
 INNELI VIRTUAL MACHINE
        |
        v
    RUNTIME SYSTEM
        |
        v
    PROGRAM OUTPUT
```

Each stage must have clearly defined responsibilities.

# 4. Compiler and Runtime Separation

The compiler and runtime must be separate architectural components.

## 4.1 Compiler Responsibilities

The compiler is responsible for:

- Reading source files.
- Lexical analysis.
- Parsing.
- AST generation.
- Semantic analysis.
- Type checking.
- Ownership analysis.
- Borrow checking.
- Intermediate representation generation.
- Bytecode generation.
- Source-level diagnostics.

## 4.2 Runtime Responsibilities

The runtime is responsible for:

- Bytecode loading.
- Bytecode verification.
- Virtual machine execution.
- Runtime value management.
- Function invocation.
- Memory allocation.
- Resource management.
- Standard library integration.
- Runtime error reporting.
- Execution scheduling.

The compiler must not rely on undocumented runtime behavior.

# 5. Bytecode Architecture

INNELI will define its own bytecode instruction format.

The bytecode format must be independent of Rust implementation details.

Bytecode must support:

- Primitive values.
- Arithmetic operations.
- Comparisons.
- Local variables.
- Global variables.
- Conditional branching.
- Loops.
- Function calls.
- Function returns.
- Collection operations.
- Object operations.
- Module references.
- Error propagation.
- Runtime operations.

The instruction set must be versioned.

# 6. Bytecode File Format

Compiled INNELI programs will use the `.inbc` extension.

The bytecode file format should contain:

- Magic identifier.
- Format version.
- Language edition.
- Module metadata.
- Constant pool.
- Function metadata.
- Instruction sections.
- Type metadata where required.
- Source mapping information.
- Optional debugging metadata.
- Integrity information where applicable.

The exact binary layout will be specified in a separate bytecode format document.

The loader must reject unsupported or malformed bytecode.

# 7. Bytecode Instructions

The initial instruction set will investigate the following instruction categories.

## 7.1 Constant Instructions

Conceptual examples:

```text
CONST_INT
CONST_FLOAT
CONST_BOOL
CONST_STRING
CONST_NULL
```

These instructions load constant values.

## 7.2 Stack Instructions

```text
PUSH
POP
DUP
SWAP
```

These instructions manipulate the virtual machine operand stack.

## 7.3 Local Variable Instructions

```text
LOAD_LOCAL
STORE_LOCAL
```

These instructions access local variables within a function frame.

## 7.4 Arithmetic Instructions

```text
ADD
SUB
MUL
DIV
MOD
NEG
```

These instructions perform arithmetic operations.

## 7.5 Comparison Instructions

```text
EQ
NE
LT
LE
GT
GE
```

These instructions perform comparisons.

## 7.6 Control Flow Instructions

```text
JUMP
JUMP_IF_TRUE
JUMP_IF_FALSE
```

These instructions control execution flow.

## 7.7 Function Instructions

```text
CALL
RETURN
```

These instructions support function invocation and return.

## 7.8 Collection Instructions

Future instruction categories may include:

```text
NEW_ARRAY
ARRAY_GET
ARRAY_SET
ARRAY_LENGTH
```

The final instruction names, operands, stack effects, and encoding must be defined in the bytecode specification.

# 8. Stack-Based Virtual Machine

The initial INNELI Virtual Machine will use a stack-based execution architecture.

The VM will maintain an operand stack for intermediate values.

Example source:

```inneli
let a = 10
let b = 20
let result = a + b
```

Illustrative bytecode:

```text
CONST_INT 10
STORE_LOCAL 0

CONST_INT 20
STORE_LOCAL 1

LOAD_LOCAL 0
LOAD_LOCAL 1
ADD

STORE_LOCAL 2
```

The VM must validate operand availability before executing stack operations.

Stack underflow must produce a controlled runtime failure rather than memory corruption.

# 9. Virtual Machine Architecture

The Virtual Machine will contain the following logical components:

- Bytecode Loader.
- Bytecode Verifier.
- Instruction Decoder.
- Execution Engine.
- Operand Stack.
- Call Stack.
- Local Variable Storage.
- Constant Pool Access.
- Runtime Value Representation.
- Runtime Error Handler.

These components should be modular and independently testable.

# 10. Instruction Execution

The execution engine will interpret verified bytecode instructions.

Each instruction must have documented:

- Opcode.
- Operand format.
- Input stack requirements.
- Output stack effects.
- Type requirements.
- Control flow behavior.
- Runtime failure conditions.

Instruction execution must not access invalid memory.

# 11. Call Stack and Function Frames

The VM will maintain a call stack for function execution.

Each function frame may contain:

- Function identity.
- Instruction position.
- Local variables.
- Operand stack boundary.
- Return information.
- Debugging information.

The runtime must create and release function frames according to documented execution rules.

# 12. Function Calls

Function invocation must follow the function specification.

The VM must validate:

- Function identity.
- Argument count.
- Argument representation.
- Calling convention.
- Return behavior.

The compiler and runtime must agree on function calling conventions.

# 13. Runtime Values

The runtime must define representations for language values.

Initial value categories include:

- Signed integers.
- Unsigned integers.
- Floating-point values.
- Boolean values.
- Characters.
- Strings.
- Null values.
- Arrays.
- Tuples.
- Structures.
- Class instances.
- Function values.
- References.
- Managed objects.

The runtime representation must preserve the language's type guarantees.

# 14. Constant Pool

The bytecode format may contain a constant pool.

The constant pool stores reusable immutable values and metadata required during execution.

Potential entries include:

- Integer constants.
- Floating-point constants.
- String constants.
- Function names.
- Type identifiers.
- Module identifiers.

The loader must validate constant references before execution.

# 15. Bytecode Verification

Bytecode verification is a mandatory security and correctness boundary.

The verifier must validate:

1. Bytecode format version.
2. Instruction validity.
3. Operand encoding.
4. Instruction boundaries.
5. Jump destinations.
6. Stack consistency.
7. Function boundaries.
8. Local variable indices.
9. Constant pool references.
10. Type-related constraints where represented.
11. Control flow consistency.
12. Resource and execution limits where applicable.

Unverified bytecode must never be executed.

The verifier must reject malformed bytecode with useful diagnostics.

# 16. Runtime Memory Management

The runtime must implement the memory semantics defined by the memory management specification.

It must support the required allocation and cleanup mechanisms.

The runtime architecture must distinguish:

- VM operand stack.
- VM call stack.
- Owned heap allocations.
- Managed heap allocations.
- Runtime metadata.
- Temporary execution data.

The exact allocation strategies must be validated through implementation prototypes.

# 17. Runtime Errors

The VM must detect and safely report runtime errors.

Potential errors include:

- Division by zero.
- Invalid operation.
- Stack overflow.
- Invalid function invocation.
- Invalid runtime type operation.
- Allocation failure.
- Unhandled language errors.
- Invalid execution state.

Runtime errors must include source information whenever available.

# 18. Native Function Interface

The runtime must provide a controlled interface for implementing native functionality.

Native functions may provide:

- Console input and output.
- File operations.
- Networking.
- System information.
- Standard library operations.

Native function calls must follow documented calling conventions.

The interface must validate arguments and return values.

Native extensions must not silently bypass language safety guarantees.

# 19. Standard Library Integration

The runtime must provide the infrastructure required by the INNELI standard library.

Standard library modules may include:

- `std.io`
- `std.string`
- `std.math`
- `std.collections`
- `std.filesystem`
- `std.network`
- `std.time`
- `std.json`
- `std.process`

The standard library must use documented runtime interfaces.

# 20. Module Loading

The runtime must support loading compiled modules.

Module loading must validate:

- Module identity.
- Bytecode compatibility.
- Exported symbols.
- Imported symbols.
- Dependency availability.
- Initialization requirements.

The runtime must detect invalid module dependencies.

# 21. Program Entry Point

An executable INNELI program must have a documented entry point.

The initial convention will use:

```inneli
func main() {
    show("Hello, INNELI!")
}
```

The compiler must validate the entry-point signature.

The runtime must invoke the entry point according to the executable format.

The final rules for entry-point return values and process exit codes must be documented separately.

# 22. Runtime Configuration

The runtime may support configuration for:

- Stack limits.
- Heap limits.
- Execution limits.
- Garbage collection.
- Thread pool size.
- Debugging.
- Logging.
- Resource limits.

Configuration must have documented defaults and validation rules.

# 23. Platform Abstraction

INNELI must target:

- Windows.
- Linux.
- macOS.

The runtime must isolate platform-specific operations behind documented abstraction layers.

Platform-specific behavior must not unexpectedly change language-level semantics.

# 24. Debugging Support

The runtime should provide debugging information for:

- Function calls.
- Source locations.
- Local variables.
- Stack frames.
- Runtime errors.
- Breakpoints.
- Execution state.

The bytecode format should support optional source mapping and debugging metadata.

Release builds may omit unnecessary debugging information.

# 25. Performance Optimization

The initial VM will prioritize correctness and maintainability.

Future optimization opportunities include:

- Instruction specialization.
- Efficient value representation.
- Constant folding.
- Dead code elimination.
- Instruction fusion.
- Inline caching.
- Efficient memory allocation.
- Profile-guided optimization.

Optimizations must preserve language semantics.

Performance claims must be supported by reproducible benchmarks.

# 26. Future Execution Backends

The custom bytecode VM will be the initial execution backend.

Future versions may introduce:

- LLVM-based compilation.
- Native machine code generation.
- Ahead-of-time compilation.
- Just-in-time compilation.

Alternative backends must preserve the same language semantics and compatibility guarantees.

# 27. Security Requirements

The runtime must:

- Reject malformed bytecode.
- Validate instruction operands.
- Enforce documented execution limits.
- Prevent invalid memory access.
- Handle allocation failures safely.
- Validate native function boundaries.
- Avoid executing untrusted code outside appropriate isolation boundaries.

The INNELI VM must not be treated as a complete operating-system sandbox.

Untrusted programs must run inside an additional operating-system-level isolation boundary.

# 28. Testing Requirements

The runtime must include:

- Unit tests.
- Bytecode instruction tests.
- Bytecode verifier tests.
- VM execution tests.
- Runtime integration tests.
- Error-handling tests.
- Memory safety tests.
- Cross-platform tests.
- Performance benchmarks.
- Regression tests.

Malformed bytecode must be included in verifier testing.

# 29. Implementation Priorities

Initial implementation:

- Bytecode format prototype.
- Basic instruction set.
- Bytecode loader.
- Bytecode verifier.
- Operand stack.
- Local variables.
- Function frames.
- Arithmetic execution.
- Branching.
- Function calls.
- Return instructions.
- Runtime diagnostics.

Later implementation:

- Advanced runtime values.
- Module loading.
- Native function interface.
- Managed heap integration.
- Garbage collection.
- Asynchronous execution.
- Thread scheduling.
- Debugger integration.
- Execution optimization.
- Native compilation backend.

# 30. Compatibility

The bytecode format and runtime execution behavior must be versioned.

The runtime must reject unsupported bytecode versions.

Compiler and runtime compatibility must be explicitly documented.

Stable releases must provide a documented compatibility policy.

# 31. Status

This document defines the initial runtime and execution architecture for INNELI 0.1.0.

The specification is a draft.

The bytecode format, instruction set, runtime value representation, calling convention, verifier, and execution model must be validated through working prototypes and conformance tests before stable release.