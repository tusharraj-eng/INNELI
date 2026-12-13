# INNELI Language Specification
## 012 — Concurrency and Asynchronous Programming

**Specification ID:** INL-SPEC-012  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Architecture

---

# 1. Introduction

This specification defines the concurrency and asynchronous programming architecture of the INNELI programming language.

INNELI aims to provide safe and efficient mechanisms for concurrent and parallel execution.

The concurrency system must support scalable applications, non-blocking I/O, background processing, and controlled parallel computation.

The language must integrate concurrency with its type system, ownership model, borrowing rules, error handling, and runtime architecture.

# 2. Design Principles

The concurrency system must follow these principles:

1. Memory-safe concurrent execution.
2. Explicit task creation.
3. Predictable synchronization.
4. Efficient asynchronous I/O.
5. Controlled shared-state access.
6. Prevention of data races.
7. Structured task management.
8. Cancellation support.
9. Deadlock-aware synchronization.
10. Cross-platform execution.
11. Efficient resource utilization.
12. Integration with ownership and borrowing.

# 3. Concurrency and Parallelism

INNELI will distinguish between concurrency and parallelism.

## 3.1 Concurrency

Concurrency allows multiple tasks to make progress during overlapping periods.

A concurrent program may execute tasks through cooperative scheduling or operating-system threads.

## 3.2 Parallelism

Parallelism allows multiple operations to execute simultaneously on different processing resources.

The runtime may use multiple CPU cores to execute parallel tasks.

The language must not guarantee simultaneous execution merely because a program creates concurrent tasks.

# 4. Execution Models

INNELI will support two primary execution models.

## 4.1 Thread-Based Execution

Thread-based execution provides independent operating-system execution threads.

Threads may execute simultaneously on available CPU cores.

The runtime must manage thread creation, scheduling, and resource usage.

## 4.2 Asynchronous Execution

Asynchronous execution allows tasks to suspend while waiting for operations such as network or file I/O.

The runtime may schedule other ready tasks while a suspended task waits.

Asynchronous execution must avoid unnecessarily blocking worker threads.

# 5. Async Functions

INNELI will support asynchronous functions through the `async` keyword.

Proposed syntax:

```inneli
async func fetch_data() -> String {
    let response = await network.get("/users")

    return response.body
}
```

An async function represents an asynchronous computation.

The compiler must distinguish asynchronous functions from ordinary synchronous functions.

The exact return representation will be defined through the Future and runtime model.

# 6. Await Operator

The `await` keyword suspends the current asynchronous task until the awaited operation can provide its result.

Example:

```inneli
async func load_user() -> String {
    let user = await database.find_user(1)

    return user.name
}
```

Await must be valid only in permitted asynchronous contexts.

The compiler must reject invalid await expressions.

Awaiting an asynchronous operation must not automatically block the entire runtime worker.

# 7. Future Type

INNELI will provide an abstraction for computations that may complete in the future.

Proposed conceptual type:

```inneli
Future<T>
```

A Future represents a computation that may:

- Complete successfully.
- Produce an error.
- Remain pending.
- Be cancelled according to its cancellation contract.

Future polling and scheduling must be handled by the asynchronous runtime.

The initial implementation may use compiler-generated state machines.

# 8. Task Model

A task represents a unit of asynchronous execution.

Tasks may be created by calling asynchronous functions and submitting their resulting computations to the runtime.

The runtime must manage:

- Task creation.
- Task scheduling.
- Task suspension.
- Task resumption.
- Task completion.
- Task failure.
- Task cancellation.

Task execution must follow documented lifecycle rules.

# 9. Task Spawning

INNELI will investigate a task-spawning API.

Proposed syntax:

```inneli
async func main() {
    let first = spawn(task_one())
    let second = spawn(task_two())

    await first
    await second
}
```

The `spawn` operation submits an asynchronous computation for independent scheduling.

The language must define the lifetime and ownership requirements of values captured by spawned tasks.

Spawned tasks must not access invalid references.

# 10. Structured Concurrency

INNELI should prioritize structured concurrency.

Structured concurrency ensures that related child tasks have clearly defined parent scopes.

A parent task should have a documented responsibility for its child tasks.

The runtime must define:

- Child task completion.
- Parent task cancellation.
- Child task failure propagation.
- Scope exit behavior.
- Resource cleanup.

Detached tasks may be supported separately with explicit lifecycle management.

# 11. Task Cancellation

INNELI will provide cancellation support.

Cancellation must be cooperative unless a specific runtime operation documents otherwise.

The runtime must provide cancellation state or equivalent mechanisms.

Example conceptual API:

```inneli
let task = spawn(background_work())

task.cancel()
```

Cancellation must not forcibly interrupt arbitrary code in a way that violates memory safety.

Tasks must be able to release resources safely during cancellation.

# 12. Thread Creation

INNELI will provide an API for creating operating-system threads.

Proposed syntax:

```inneli
let worker = Thread.spawn {
    perform_work()
}

worker.join()
```

Thread creation must follow the ownership and thread-safety rules.

The runtime must report thread creation failures.

# 13. Thread Joining

Joining waits for a thread to finish execution.

The join operation must provide a defined mechanism for retrieving the thread's result.

Thread failures must be reported through a documented result or panic-handling mechanism.

# 14. Thread Pool

The runtime should provide a configurable thread pool.

The thread pool will manage a collection of reusable worker threads.

It should support:

- Task submission.
- Worker scheduling.
- Queue management.
- Graceful shutdown.
- Resource limits.
- Work distribution.

The default worker count may depend on available system resources.

Applications should be able to configure the runtime where necessary.

# 15. Channels

Channels provide communication between independent tasks.

INNELI will investigate typed channels.

Proposed API:

```inneli
let channel = Channel<Int>()

spawn {
    channel.send(100)
}

let value = channel.receive()
```

Channels must define:

- Message type.
- Sending behavior.
- Receiving behavior.
- Buffering policy.
- Closure behavior.
- Error behavior.
- Cancellation behavior.

The initial channel implementation should prioritize safe message transfer.

# 16. Channel Types

Future versions may support:

- Bounded channels.
- Unbounded channels.
- Single-producer single-consumer channels.
- Multiple-producer multiple-consumer channels.

The runtime must document buffering and backpressure behavior.

# 17. Shared Memory

INNELI may support shared memory between concurrent execution contexts.

Shared mutable state must require appropriate synchronization.

The compiler must prevent unsafe concurrent access through its ownership and borrowing rules.

Shared memory must not silently bypass the language's memory safety guarantees.

# 18. Mutex

A mutex provides exclusive access to protected data.

Proposed API:

```inneli
let counter = Mutex<Int>(0)

counter.lock() {
    counter.value = counter.value + 1
}
```

The actual API must define lock acquisition, guard lifetime, and release behavior.

Mutex guards should release their locks deterministically when their protected scope ends.

# 19. Read-Write Locks

INNELI may provide read-write synchronization primitives.

A read-write lock permits multiple compatible readers or exclusive mutable access.

The runtime must document fairness and lock acquisition behavior.

# 20. Atomic Operations

INNELI will investigate atomic primitives for concurrent programming.

Potential operations include:

- Atomic load.
- Atomic store.
- Atomic exchange.
- Compare-and-swap.
- Atomic addition.
- Atomic subtraction.

The language must define supported memory ordering semantics.

Unsafe or incorrectly synchronized atomic usage must not silently weaken memory safety guarantees.

# 21. Ownership and Concurrency

The concurrency model must integrate with the ownership specification.

The compiler must validate values transferred into concurrent tasks.

A task must not retain references beyond their valid lifetimes.

Shared mutable state must use documented synchronization mechanisms.

The language must distinguish:

- Owned values.
- Borrowed values.
- Shared immutable values.
- Synchronized mutable values.

# 22. Send and Sync Concepts

INNELI will investigate type-level capabilities equivalent to thread-transfer and thread-sharing guarantees.

Conceptual responsibilities:

- Send: A value may safely transfer between execution threads.
- Sync: A value may safely be shared across execution threads through permitted references.

These concepts must be represented through the language's type or trait system.

Exact names and implementation rules remain open.

# 23. Deadlocks

The runtime and development tools should help developers identify deadlocks.

A deadlock may occur when multiple execution contexts wait indefinitely for resources held by one another.

INNELI must document synchronization behavior and lock-ordering considerations.

The debugger may provide thread and lock inspection.

The language must not promise that every possible deadlock can be detected automatically.

# 24. Race Conditions

The language must prevent data races involving ordinary safe shared memory.

A data race occurs when concurrent accesses conflict and are not properly synchronized.

The compiler and runtime must enforce the memory safety rules applicable to concurrent execution.

Logical race conditions that do not violate memory safety must still be considered application-level correctness issues.

# 25. Async Error Handling

Asynchronous operations must integrate with the Result and error-handling system.

Proposed syntax:

```inneli
async func fetch_data() -> Result<String, NetworkError> {
    let response = await network.get("/data")?

    return Ok(response.body)
}
```

The runtime must preserve errors across task suspension and resumption.

Task failures must be observable by their parent or supervising scope.

# 26. Async Resource Management

Asynchronous tasks may hold resources across suspension points.

The compiler must ensure that references and resources remain valid throughout their permitted lifetimes.

The runtime must provide defined cleanup behavior when:

- A task completes.
- A task fails.
- A task is cancelled.
- A parent task exits.
- An asynchronous operation is interrupted.

# 27. Select and Multiple Task Coordination

Future versions may support waiting for multiple asynchronous operations.

Possible operations include:

- Wait for all tasks.
- Wait for the first completed task.
- Select among channel operations.
- Timeout an operation.
- Race independent computations.

The API must provide deterministic result and cancellation semantics.

# 28. Runtime Scheduling

The asynchronous runtime must manage task scheduling.

Scheduling responsibilities include:

- Ready-task queues.
- Suspended tasks.
- Task wake-up notifications.
- Worker coordination.
- I/O readiness.
- Task completion.
- Shutdown.

The initial runtime should prioritize correctness and predictable behavior before advanced scheduling optimization.

# 29. I/O Integration

The asynchronous runtime should support non-blocking I/O.

Potential integrations include:

- TCP networking.
- HTTP operations.
- File operations.
- Timers.
- Database communication.
- Operating-system events.

Blocking operations must not unexpectedly block the entire asynchronous executor.

The runtime may provide a separate blocking-work pool for operations that cannot be made asynchronous.

# 30. Performance Considerations

The concurrency system should minimize:

- Unnecessary thread creation.
- Excessive task allocation.
- Scheduler contention.
- Lock contention.
- Unnecessary context switching.
- Excessive memory consumption.

Performance decisions must be supported by benchmarks.

# 31. Diagnostics

The development environment should provide information about:

- Task failures.
- Thread failures.
- Deadlocks.
- Invalid thread transfers.
- Unsafe shared access.
- Cancelled tasks.
- Unhandled asynchronous errors.
- Runtime scheduling problems.

The debugger should support task and thread inspection.

# 32. Implementation Priorities

Initial implementation:

- Basic async functions.
- Compiler-generated async state machines.
- Future abstraction.
- Basic task executor.
- Await support.
- Asynchronous error propagation.

Later implementation:

- Task spawning.
- Structured concurrency.
- Thread creation.
- Thread pools.
- Channels.
- Mutex and read-write locks.
- Atomic operations.
- Cancellation.
- Advanced asynchronous I/O.
- Runtime profiling.

# 33. Compatibility

Concurrency semantics are part of the language and runtime contract.

Changes to task lifetimes, cancellation, scheduling guarantees, synchronization, or thread-safety rules must be documented.

The compiler and runtime must include concurrency conformance tests and stress tests.

# 34. Status

This document defines the initial concurrency and asynchronous programming architecture for INNELI 0.1.0.

The specification is a draft.

The Future model, task lifecycle, structured concurrency, thread-safety rules, cancellation behavior, and scheduler architecture must be validated through implementation prototypes before stable release.