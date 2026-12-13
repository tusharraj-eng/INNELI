# INNELI Language Specification
## 008 — Memory Management and Ownership

**Specification ID:** INL-SPEC-008  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Architecture

---

# 1. Introduction

This specification defines the memory management architecture of the INNELI programming language.

INNELI aims to provide memory safety, predictable resource management, efficient allocation, and automatic cleanup.

The initial memory architecture will combine ownership-based memory management, borrowing, and an explicitly managed garbage-collected heap.

The design must minimize memory-related errors without requiring developers to manually manage memory in ordinary application code.

# 2. Design Principles

INNELI memory management follows these principles:

1. Memory safety.
2. Predictable resource lifetimes.
3. Automatic cleanup.
4. Controlled memory allocation.
5. Safe references.
6. Prevention of dangling references.
7. Prevention of data races.
8. Efficient memory utilization.
9. Deterministic resource management where possible.
10. Explicit managed-memory behavior.

# 3. Memory Regions

INNELI will use multiple memory regions.

## 3.1 Stack Memory

Stack memory is used for function execution state and eligible local values.

The runtime stack will maintain function call frames.

A call frame may contain:

- Function parameters.
- Local variables.
- Temporary values.
- Return information.
- Execution metadata.

Example:

```inneli
func calculate() {
    let a = 10
    let b = 20

    let result = a + b
}
```

Function-local stack allocations must follow the lifetime of their execution frame where applicable.

## 3.2 Heap Memory

Heap memory is used for dynamically allocated values.

Examples include:

- Dynamically sized collections.
- Strings.
- Complex data structures.
- Managed objects.
- Runtime allocations.

Heap allocations must follow documented ownership or managed-memory rules.

# 4. Ownership Model

INNELI will use ownership-based memory management for ordinary owned values.

Every owned allocation must have a clearly defined ownership relationship.

The initial ownership principles are:

1. Each owned value has one primary owner.
2. Ownership may be transferred.
3. Ownership transfer invalidates the previous binding when applicable.
4. Ownership is released when its lifetime ends.
5. Borrowing allows temporary access without transferring ownership.

Example:

```inneli
let first = "INNELI"

let second = first
```

If String is a non-Copy owned type, ownership transfers to second.

Accessing first afterward must produce a compile-time diagnostic.

The compiler must distinguish Copy and non-Copy types.

# 5. Copy Types

Copy types are values that may be duplicated without transferring ownership.

Initial Copy candidates:

- Bool.
- Char.
- Int8.
- Int16.
- Int32.
- Int64.
- UInt8.
- UInt16.
- UInt32.
- UInt64.
- Float32.
- Float64.

Copy eligibility must be defined by the type system.

Composite types must not automatically become Copy unless all required conditions are satisfied.

# 6. Move Semantics

Move semantics transfer ownership from one binding to another.

Example:

```inneli
let first = "Hello"

let second = first
```

The previous binding must no longer be usable if ownership has moved.

The compiler must detect invalid use after move.

Expected diagnostic:

```text
Ownership Error: INL-MEM-001

Value used after ownership transfer.

The value was moved into another binding.
```

Move semantics must also apply consistently to function arguments, return values, and composite structures.

# 7. Borrowing

Borrowing provides temporary access to an owned value without transferring ownership.

INNELI supports:

- Immutable references.
- Mutable references.

## 7.1 Immutable Borrowing

Syntax:

```inneli
&value
```

Example:

```inneli
func display(name: &String) {
    show(name)
}
```

Immutable references permit reading but prohibit mutation through that reference.

Multiple compatible immutable references may coexist.

## 7.2 Mutable Borrowing

Syntax:

```inneli
&mut value
```

Example:

```inneli
func update(score: &mut Int) {
    *score = 100
}
```

Mutable references permit mutation.

The initial borrowing rules will enforce:

- At most one active mutable borrow for a given memory location.
- No conflicting active immutable borrows during mutable access.
- No use of invalidated references.
- No reference outliving its owner.

Exact aliasing rules must be validated through the compiler implementation.

# 8. Lifetimes

Lifetimes describe how long references remain valid.

INNELI will initially infer lifetimes wherever possible.

The compiler must ensure that references do not outlive their owners.

Example of an invalid conceptual operation:

```inneli
func invalid() -> &String {
    let name = "Tushar"

    return &name
}
```

Returning a reference to a local value that is destroyed at function exit must be rejected unless the ownership model proves the value remains valid.

Advanced explicit lifetime annotations may be introduced later.

# 9. Resource Management

INNELI will support deterministic cleanup for owned resources.

Resources may include:

- Files.
- Network connections.
- Database connections.
- Locks.
- Native handles.

A future language feature may provide explicit resource scopes.

Proposed syntax:

```inneli
using file = File.open("data.txt") {
    show(file.read())
}
```

The exact syntax and cleanup guarantees will be defined in the resource-management specification.

# 10. Managed Heap

INNELI will provide an explicitly managed heap for objects requiring garbage collection.

The proposed managed type constructor is:

```inneli
Gc<T>
```

Example:

```inneli
let user = Gc::new(User {
    name: "Tushar"
})
```

Managed values must follow a separate allocation and reference-management model.

Ordinary references must not silently become managed references.

# 11. Garbage Collection

INNELI will investigate a tracing garbage collector for explicitly managed objects.

The collector must identify reachable managed objects and reclaim unreachable allocations.

The initial design will evaluate:

- Mark-and-sweep collection.
- Generational collection.
- Allocation thresholds.
- Collection scheduling.
- Root tracking.
- Object graph traversal.

The first implementation will prioritize correctness over sophisticated optimization.

# 12. Circular References

Circular references must be handled safely.

The tracing garbage collector must be capable of identifying unreachable cycles within its managed heap.

Ordinary ownership-based values must not rely on garbage collection for their cleanup.

# 13. Memory Allocation

The runtime must provide well-defined allocation mechanisms.

Initial allocation categories:

- Stack allocation.
- Heap allocation.
- Managed heap allocation.
- Temporary allocation.

The allocator must detect allocation failures and report them through documented runtime behavior.

# 14. Memory Deallocation

Owned allocations must be released when their ownership and lifetime end.

Managed allocations must be reclaimed by the garbage collector when they become unreachable.

Resource cleanup must not depend exclusively on garbage collection.

# 15. Memory Safety

INNELI must prevent or safely handle:

- Use-after-free.
- Double free.
- Dangling references.
- Invalid memory access.
- Buffer overflows.
- Unsafe aliasing.
- Data races.
- Invalid pointer dereferencing.

Any future unsafe programming features must require explicit syntax and documented safety contracts.

# 16. Concurrency Safety

The ownership and borrowing model must integrate with the concurrency system.

The language must prevent unsynchronized concurrent mutable access to ordinary memory.

Thread-safe shared data structures must use explicitly defined synchronization mechanisms.

The exact Send and Sync equivalents will be defined in the concurrency specification.

# 17. Memory Representation

The runtime must define memory representations for:

- Primitive values.
- Strings.
- Arrays.
- Tuples.
- Structures.
- Classes.
- References.
- Managed objects.
- Function values.

Representation decisions must consider:

- Alignment.
- Allocation overhead.
- Pointer size.
- Platform compatibility.
- Runtime metadata.

# 18. Stack Overflow

The runtime must detect or safely handle stack exhaustion.

Recursive function calls must follow documented stack limits and error behavior.

The runtime must avoid silently corrupting memory when stack limits are exceeded.

# 19. Memory Diagnostics

The development environment should provide diagnostics for:

- Use after move.
- Borrow conflicts.
- Invalid references.
- Lifetime violations.
- Allocation failures.
- Managed heap statistics.

The debugger and profiler should expose useful memory information.

# 20. Unsafe Operations

INNELI may introduce an explicit unsafe programming mechanism in a future version.

Unsafe operations must:

- Be clearly marked.
- Have documented preconditions.
- Be isolated from safe language guarantees.
- Be testable.
- Avoid silently weakening the entire language.

The initial language release will prioritize safe programming.

# 21. Implementation Priorities

Memory management will be implemented incrementally.

Initial implementation:

- Stack-based execution frames.
- Ownership tracking.
- Move semantics.
- Immutable borrowing.
- Mutable borrowing.
- Basic lifetime validation.
- Deterministic cleanup.

Later implementation:

- Managed heap.
- Tracing garbage collector.
- Advanced allocation strategies.
- Memory profiler.
- Advanced lifetime features.
- Concurrency integration.

# 22. Compatibility

Memory semantics are part of the language contract.

Changes to ownership, borrowing, or managed-memory behavior must be carefully reviewed.

The compiler and runtime must include memory-safety regression tests.

# 23. Status

This document defines the initial memory management architecture for INNELI 0.1.0.

The specification is a draft.

Ownership rules, managed heap boundaries, and garbage collection behavior must be validated through implementation prototypes and safety tests before the model is frozen for a stable release.