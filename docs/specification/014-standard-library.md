# INNELI Language Specification
## 014 — Standard Library Architecture

**Specification ID:** INL-SPEC-014  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Standard Library Architecture

---

# 1. Introduction

This specification defines the architecture, organization, design principles, and implementation requirements of the INNELI Standard Library.

The Standard Library provides essential functionality required for application development without requiring developers to install external packages for common operations.

It must offer consistent, safe, efficient, documented, and cross-platform APIs.

The Standard Library must integrate with the INNELI type system, module system, ownership model, error handling system, runtime, and concurrency architecture.

# 2. Design Principles

The Standard Library must follow these principles:

1. Consistent API design.
2. Strong type safety.
3. Memory safety.
4. Cross-platform compatibility.
5. Predictable behavior.
6. Efficient implementations.
7. Clear error reporting.
8. Minimal unnecessary dependencies.
9. Secure defaults.
10. Comprehensive documentation.
11. Backward compatibility.
12. Thorough testing.

# 3. Standard Library Namespace

The official Standard Library will use the `std` namespace.

Proposed import syntax:

```inneli
import std.io
import std.math
```

Modules must have unique qualified names.

The module resolver must distinguish standard library modules from project modules and external packages.

Standard Library module names and exports must be versioned and documented.

# 4. Standard Library Architecture

The Standard Library will be divided into logical modules.

Initial module categories:

- Core functionality.
- Input and output.
- Text processing.
- Mathematics.
- Collections.
- Filesystem.
- Networking.
- Serialization.
- Date and time.
- Process management.
- Cryptography.
- Concurrency.
- Testing.
- Logging.

Each module must have clearly defined responsibilities.

# 5. std.core

The `std.core` module provides fundamental language-level functionality.

Potential responsibilities:

- Core type utilities.
- Basic traits and interfaces.
- Common conversion operations.
- Fundamental error abstractions.
- Comparison utilities.
- Debug formatting.
- Basic runtime integration.

Core functionality required by the compiler may be implemented as compiler intrinsics or runtime primitives.

The distinction between language primitives and ordinary Standard Library APIs must be documented.

# 6. std.io

The `std.io` module provides input and output functionality.

Potential APIs:

```inneli
io.print("Hello")
io.println("Hello")
io.read_line()
```

Responsibilities include:

- Standard output.
- Standard error.
- Standard input.
- Formatted output.
- Buffered input.
- Buffered output.
- Stream abstractions.

I/O operations must define their error behavior.

Operations that may block must be clearly documented.

# 7. std.string

The `std.string` module provides string manipulation functionality.

Potential operations:

- String creation.
- String concatenation.
- String comparison.
- String searching.
- String replacement.
- String splitting.
- String trimming.
- Prefix checking.
- Suffix checking.
- Case conversion.
- Unicode-aware iteration.
- String formatting.

Strings must use a documented Unicode representation.

The Standard Library must clearly distinguish byte indexing from character-oriented operations.

# 8. std.math

The `std.math` module provides mathematical functionality.

Potential APIs:

- Square root.
- Power.
- Absolute value.
- Minimum.
- Maximum.
- Rounding.
- Floor.
- Ceiling.
- Trigonometric functions.
- Logarithmic functions.
- Constants.
- Numeric conversion utilities.

The module must support applicable integer and floating-point types.

Floating-point behavior must be compatible with the language's numeric specification.

# 9. std.collections

The `std.collections` module provides reusable data structures.

Initial collection types should include:

- Array.
- Vector.
- List.
- Map.
- Set.
- Queue.
- Stack.
- Deque.

Potential API:

```inneli
let numbers = Array<Int>()
```

Collection APIs must define:

- Element ownership.
- Mutability.
- Capacity.
- Indexing.
- Iteration.
- Allocation behavior.
- Error behavior.
- Complexity guarantees where appropriate.

The initial implementation should prioritize Array and Map.

# 10. std.iter

The `std.iter` module may provide iterator abstractions and operations.

Potential operations:

- Map.
- Filter.
- Reduce.
- Enumerate.
- Zip.
- Take.
- Skip.
- Collect.

Iteration must integrate with the ownership and borrowing system.

The language must document whether each operation consumes, borrows, or mutates its input.

# 11. std.filesystem

The `std.filesystem` module provides filesystem operations.

Potential APIs:

```inneli
filesystem.exists("data.txt")
filesystem.read_text("data.txt")
filesystem.write_text("data.txt", "Hello")
filesystem.create_dir("data")
```

Responsibilities include:

- File creation.
- File reading.
- File writing.
- File deletion.
- Directory creation.
- Directory traversal.
- File metadata.
- File permissions.
- Directory metadata.

Filesystem operations must return documented errors.

Security-sensitive operations must not silently bypass operating-system permissions.

# 12. std.path

The `std.path` module provides platform-independent path manipulation.

Potential operations:

- Join paths.
- Normalize paths.
- Extract filenames.
- Extract extensions.
- Resolve parent directories.
- Compare paths.
- Convert path representations.

The implementation must account for platform-specific path conventions.

# 13. std.network

The `std.network` module provides networking primitives.

Potential functionality:

- TCP clients.
- TCP servers.
- UDP communication.
- Socket management.
- Address parsing.
- DNS resolution.
- Connection management.

Network operations must document blocking and asynchronous behavior.

Resource ownership and cleanup must follow the memory management model.

# 14. std.http

The `std.http` module provides HTTP functionality.

Potential capabilities:

- HTTP clients.
- HTTP servers.
- Request construction.
- Response parsing.
- Headers.
- Status codes.
- Cookies.
- Request bodies.
- Response bodies.
- Streaming.
- TLS integration.

Potential API:

```inneli
let response = await http.get("https://example.com")
```

The module must provide secure defaults for network communication.

Server-side APIs must support request limits, timeouts, and controlled resource consumption.

# 15. std.json

The `std.json` module provides JSON processing.

Potential functionality:

- JSON parsing.
- JSON serialization.
- JSON value representation.
- Object access.
- Array access.
- Number conversion.
- Validation.
- Error reporting.

Potential API:

```inneli
let value = json.parse(input)
let output = json.stringify(value)
```

Serialization must define how language types map to JSON values.

Unsupported conversions must produce clear errors.

# 16. std.time

The `std.time` module provides time-related functionality.

Potential types and operations:

- Date.
- Time.
- DateTime.
- Duration.
- Instant.
- Timezone.
- Clock access.
- Time measurement.
- Date formatting.

The module must distinguish wall-clock time from monotonic time.

Platform-dependent timezone behavior must be documented.

# 17. std.process

The `std.process` module provides process-management functionality.

Potential capabilities:

- Process creation.
- Process execution.
- Environment configuration.
- Standard stream redirection.
- Exit code inspection.
- Process termination.
- Working directory management.

Process execution must document security considerations.

Executing external commands must not silently interpolate untrusted input into shell commands.

# 18. std.env

The `std.env` module provides environment access.

Potential APIs:

- Read environment variables.
- Set environment variables where supported.
- Enumerate environment entries.
- Access process arguments.
- Retrieve current working directory.

Environment values must be treated as externally supplied data.

# 19. std.crypto

The `std.crypto` module provides cryptographic functionality.

Potential capabilities:

- Cryptographic hashing.
- Secure random number generation.
- Message authentication.
- Digital signatures.
- Key derivation.
- Authenticated encryption.
- Cryptographic encoding utilities.

Cryptographic APIs must use established and reviewed algorithms.

The Standard Library must not introduce custom cryptographic algorithms.

Secure random generation must use an appropriate operating-system or trusted runtime source.

Sensitive values must be handled carefully to minimize accidental exposure.

# 20. std.concurrent

The `std.concurrent` module provides concurrency utilities.

Potential functionality:

- Channels.
- Mutexes.
- Read-write locks.
- Atomic types.
- Task coordination.
- Thread utilities.
- Synchronization primitives.

All shared-state APIs must follow the language's concurrency safety guarantees.

# 21. std.testing

The `std.testing` module provides testing functionality.

Potential capabilities:

- Test declarations.
- Assertions.
- Test discovery.
- Test execution.
- Test filtering.
- Test reporting.
- Test fixtures.
- Test lifecycle hooks.

Potential syntax:

```inneli
test "addition works" {
    assert(10 + 20 == 30)
}
```

The final testing syntax and command-line integration will be defined in the tooling specification.

# 22. std.logging

The `std.logging` module provides structured logging functionality.

Potential capabilities:

- Log levels.
- Structured fields.
- Console output.
- File output.
- Log formatting.
- Contextual metadata.
- Filtering.
- Configurable output destinations.

Initial log levels:

- TRACE.
- DEBUG.
- INFO.
- WARN.
- ERROR.

Logging APIs must support efficient operation in production environments.

# 23. std.regex

The `std.regex` module provides regular-expression functionality.

Potential operations:

- Pattern compilation.
- Pattern matching.
- Searching.
- Replacement.
- Capture groups.
- Validation.

The implementation must document supported syntax and performance characteristics.

Patterns must be handled with appropriate resource limits to reduce denial-of-service risks.

# 24. Error Handling

Standard Library functions must use documented error-handling conventions.

Recoverable failures should generally use typed result values.

Potential conceptual signature:

```inneli
func read_text(path: String) -> Result<String, FileError>
```

Functions returning optional values should use the `Option<T>` abstraction where appropriate.

The library must not silently discard operational errors.

# 25. Memory Management

Standard Library types must follow INNELI ownership and borrowing rules.

The library must define:

- Allocation behavior.
- Ownership transfer.
- Borrowing behavior.
- Mutation rules.
- Cleanup behavior.
- Managed-memory requirements.

Resource-owning types must provide predictable cleanup.

# 26. Async APIs

The Standard Library should provide asynchronous alternatives for operations where non-blocking execution is valuable.

Potential areas include:

- Networking.
- HTTP.
- Timers.
- Database integrations.
- Asynchronous streams.
- File operations where supported.

Async APIs must integrate with the official runtime and task model.

# 27. Platform Compatibility

The Standard Library must target:

- Windows.
- Linux.
- macOS.

Portable APIs should provide consistent semantics across supported platforms.

Platform-specific capabilities must be explicitly documented.

Unsupported operations must return meaningful errors rather than silently producing incorrect results.

# 28. API Documentation

Every public Standard Library API must document:

- Purpose.
- Parameters.
- Return type.
- Error behavior.
- Ownership behavior.
- Thread-safety guarantees.
- Platform compatibility.
- Usage examples.

Documentation must be versioned alongside the library.

# 29. Testing Requirements

The Standard Library must include:

- Unit tests.
- Integration tests.
- API conformance tests.
- Cross-platform tests.
- Error-path tests.
- Memory-safety tests.
- Concurrency stress tests.
- Performance benchmarks.
- Regression tests.

Security-sensitive modules must receive additional review and testing.

# 30. Versioning and Compatibility

The Standard Library must have a documented versioning policy.

Public API changes must follow the language's compatibility policy.

Deprecated APIs must provide migration guidance.

Compiler and Standard Library compatibility must be validated during builds.

# 31. Implementation Priorities

Initial implementation:

- std.core.
- std.io.
- std.string.
- std.math.
- std.collections.Array.
- Basic error utilities.
- Basic testing support.

Later implementation:

- std.filesystem.
- std.path.
- std.json.
- std.time.
- std.process.
- std.network.
- std.http.
- std.crypto.
- std.concurrent.
- std.logging.
- std.regex.

# 32. Status

This document defines the initial Standard Library architecture for INNELI 0.1.0.

The specification is a draft.

Module boundaries, API signatures, ownership behavior, error conventions, and platform-specific implementations must be validated through working prototypes and conformance tests before stable release.