# INNELI Language Specification
## 016 — Developer Toolchain

**Specification ID:** INL-SPEC-016  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Developer Tools Architecture

---

# 1. Introduction

This specification defines the architecture and requirements of the INNELI developer toolchain.

The INNELI ecosystem will provide professional development tools that improve productivity, code quality, debugging, performance analysis, and editor integration.

The toolchain must integrate with the INNELI compiler, runtime, CLI, module system, and debugging metadata.

The primary implementation language for compiler-related tools will be Rust.

Editor extensions will use the technologies appropriate to their target platforms.

# 2. Design Principles

The developer toolchain must follow these principles:

1. Consistent developer experience.
2. Accurate diagnostics.
3. Fast feedback.
4. Cross-platform compatibility.
5. Editor independence.
6. Reusable compiler infrastructure.
7. Extensible architecture.
8. Low resource overhead.
9. Secure execution.
10. Comprehensive testing.
11. Stable tool interfaces.
12. Clear documentation.

# 3. Toolchain Components

The INNELI developer toolchain will include:

- Formatter.
- Linter.
- Language Server.
- Debugger.
- Profiler.
- REPL.
- Static Analyzer.
- Test Runner.
- Documentation Generator.
- Editor Extensions.

Each component must have a defined responsibility and interface.

# 4. INNELI Formatter

The official formatter will automatically format INNELI source code.

Proposed command:

```powershell
inl fmt
```

The formatter must support:

- Indentation.
- Whitespace normalization.
- Line wrapping.
- Consistent brace placement.
- Function formatting.
- Class formatting.
- Import organization where applicable.
- Expression formatting.
- Configuration-based formatting.

The formatter must preserve program semantics.

It should support a check-only mode for CI environments.

The formatter must produce deterministic output for identical input and configuration.

# 5. INNELI Linter

The official linter will identify potential code-quality issues.

Proposed command:

```powershell
inl lint
```

Initial lint categories:

- Unused variables.
- Unused imports.
- Unreachable code.
- Unnecessary mutability.
- Suspicious expressions.
- Deprecated features.
- Naming conventions.
- Redundant operations.
- Potentially unsafe patterns.
- Poor coding practices.

The linter must distinguish warnings from errors.

Lint rules should support configuration and documented severity levels.

# 6. INNELI Static Analyzer

The static analyzer will inspect source code without executing the program.

Its responsibilities may include:

- Type analysis.
- Control-flow analysis.
- Data-flow analysis.
- Unreachable-code detection.
- Ownership-related analysis.
- Suspicious API usage.
- Resource-lifetime analysis.
- Potential error-path analysis.

The analyzer should reuse compiler semantic information instead of implementing conflicting language rules.

# 7. Language Server Protocol

INNELI will provide an official Language Server implementing the Language Server Protocol (LSP).

The language server will enable editor-independent language intelligence.

The server must communicate with compatible editors using documented LSP messages.

The initial implementation will prioritize:

- Document synchronization.
- Diagnostics.
- Hover.
- Completion.
- Go to Definition.
- Find References.
- Document Symbols.
- Rename.
- Formatting.

# 8. Code Completion

The language server should provide context-aware completion.

Completion candidates may include:

- Keywords.
- Variables.
- Functions.
- Parameters.
- Types.
- Classes.
- Methods.
- Properties.
- Imported symbols.
- Standard Library APIs.

Suggestions must respect scope, visibility, and type information.

# 9. Diagnostics

The language server must report compiler and analyzer diagnostics while developers edit source files.

Diagnostics should include:

- Error severity.
- Warning severity.
- Source location.
- Diagnostic code.
- Description.
- Related information where available.
- Suggested corrections where appropriate.

Diagnostics must update when source documents change.

The language server must avoid excessive repeated compilation when incremental analysis is possible.

# 10. Hover Documentation

Hover functionality should display relevant information when the developer points to a symbol.

Potential information includes:

- Symbol name.
- Type.
- Function signature.
- Parameter information.
- Documentation.
- Visibility.
- Module location.

Documentation should come from compiler symbol information and source documentation.

# 11. Go to Definition and References

The language server should support navigation between declarations and their usages.

Features include:

- Go to Definition.
- Go to Declaration where applicable.
- Find References.
- Find Implementations.
- Document Symbols.
- Workspace Symbols.

Navigation must account for module resolution and imported declarations.

# 12. Rename Symbol

The language server should support safe symbol renaming.

Rename operations must:

- Identify the correct symbol.
- Update valid references.
- Respect scope and shadowing.
- Avoid unrelated textual replacements.
- Report unsupported cases.

The operation must preserve program correctness wherever possible.

# 13. INNELI Debugger

INNELI will provide an official debugging solution.

The debugger should integrate with the Debug Adapter Protocol (DAP).

It must support:

- Launching programs.
- Attaching where supported.
- Setting breakpoints.
- Removing breakpoints.
- Step Over.
- Step Into.
- Step Out.
- Continue.
- Pause.
- Stack inspection.
- Variable inspection.
- Exception inspection.

Debugger functionality must use reliable source mapping information.

# 14. Breakpoints

Breakpoints must be associated with source locations.

The debugger must validate breakpoint locations.

It should support conditional breakpoints in a future version.

The runtime must provide the execution hooks required for breakpoint handling.

# 15. Variable Inspection

The debugger should allow inspection of:

- Local variables.
- Function parameters.
- Global variables.
- Composite values.
- Collection contents.
- Object fields.
- Relevant runtime state.

Inspection must not unexpectedly mutate program state.

Sensitive runtime values should be displayed according to documented debugging policies.

# 16. Call Stack Inspection

The debugger must expose function call information.

The call stack should include:

- Function names.
- Source locations.
- Execution frames.
- Relevant argument information.

The debugger must clearly identify unavailable information in optimized builds.

# 17. INNELI Profiler

The profiler will help developers identify performance bottlenecks.

It should investigate:

- CPU usage.
- Function execution time.
- Call frequency.
- Memory allocation.
- Heap usage.
- Garbage collection activity.
- Task scheduling.
- Runtime overhead.

Profiling output should support structured export formats.

The profiler must minimize measurement overhead where practical.

# 18. Performance Reports

The profiler should generate reports containing:

- Frequently executed functions.
- Expensive operations.
- Allocation statistics.
- Memory usage summaries.
- Execution duration.
- Relevant runtime events.

Reports should support comparison between compatible runs.

Profiling measurements must document their limitations.

# 19. INNELI REPL

INNELI will provide an interactive Read-Eval-Print Loop.

Proposed command:

```powershell
inl repl
```

The REPL should support:

- Interactive expression evaluation.
- Variable declarations.
- Function definitions where supported.
- Multiline input.
- Diagnostic reporting.
- Previous command history.
- Graceful error recovery.
- Runtime inspection where practical.

REPL execution must use the same language semantics as ordinary compiled programs.

# 20. Test Runner

The official test runner will integrate with the Standard Library testing framework.

Proposed command:

```powershell
inl test
```

It should provide:

- Test discovery.
- Test execution.
- Test filtering.
- Failure reporting.
- Test summaries.
- Optional parallel execution.
- Machine-readable reports.

Test execution must have documented isolation and resource-management behavior.

# 21. Documentation Generator

The official documentation generator will extract documentation from source code.

Proposed command:

```powershell
inl doc
```

Generated documentation may include:

- Modules.
- Functions.
- Classes.
- Structures.
- Interfaces.
- Enumerations.
- Methods.
- Examples.
- Cross-references.

Documentation output should support HTML and other useful formats.

The generator must respect public API visibility.

# 22. VS Code Extension

INNELI will provide an official Visual Studio Code extension.

The extension should support:

- INNELI syntax highlighting.
- Language Server integration.
- Code completion.
- Diagnostics.
- Hover information.
- Go to Definition.
- Code formatting.
- Debugger integration.
- Project commands.
- Documentation links.

The extension must communicate with the compiler and language server through documented interfaces.

The extension will initially be developed using TypeScript.

# 23. Editor Independence

The language server and debugging interfaces must not depend exclusively on Visual Studio Code.

Other compatible editors should be able to integrate through standard protocols.

The compiler must remain usable through the CLI without an editor extension.

# 24. Shared Compiler Infrastructure

Developer tools should reuse compiler components wherever practical.

Potential shared components include:

- Lexer.
- Parser.
- AST.
- Symbol table.
- Type system.
- Semantic analyzer.
- Diagnostics.
- Source maps.
- Module resolver.

The architecture must prevent separate tools from implementing contradictory language behavior.

# 25. Performance Requirements

The developer toolchain should minimize unnecessary work.

Potential improvements include:

- Incremental analysis.
- Cached symbol information.
- Reusable syntax trees.
- Efficient document synchronization.
- Background processing.
- Cancellation of obsolete analysis requests.

The tools must remain responsive on realistically sized projects.

# 26. Security Requirements

The developer toolchain must:

- Avoid executing source code during static analysis.
- Validate external tool inputs.
- Protect sensitive debugging information.
- Avoid exposing package credentials.
- Safely handle malformed source files.
- Avoid unsafe automatic code transformations.
- Respect runtime isolation boundaries.

# 27. Cross-Platform Compatibility

The toolchain must support:

- Windows.
- Linux.
- macOS.

Editor integration and executable distribution must be documented for supported platforms.

Platform-specific behavior must be isolated and tested.

# 28. Testing Requirements

Each tool must include:

- Unit tests.
- Integration tests.
- Protocol conformance tests where applicable.
- Cross-platform tests.
- Performance tests.
- Regression tests.
- Malformed-input tests.

The language server must include LSP compatibility tests.

The debugger must include DAP integration tests.

# 29. Implementation Priorities

Initial implementation:

- Basic formatter.
- Basic linter.
- Compiler diagnostics.
- Basic REPL.
- Language Server initialization.
- Document synchronization.
- Diagnostics.
- VS Code syntax highlighting.
- Basic code completion.

Later implementation:

- Advanced formatting.
- Advanced lint rules.
- Full LSP functionality.
- Debugger and DAP integration.
- Profiler.
- Documentation generator.
- Advanced REPL features.
- Additional editor integrations.

# 30. Compatibility

Tool interfaces, LSP behavior, DAP behavior, configuration formats, and generated documentation conventions must be documented.

Breaking changes must include migration guidance.

The toolchain must remain compatible with supported compiler versions.

# 31. Status

This document defines the initial developer toolchain architecture for INNELI 0.1.0.

The specification is a draft.

Formatter behavior, lint rules, language server capabilities, debugging interfaces, and profiler architecture must be validated through working prototypes and automated tests before stable release.