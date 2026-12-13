# INNELI Language Specification
## 009 — Modules and Packages

**Specification ID:** INL-SPEC-009  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Architecture

---

# 1. Introduction

This specification defines the module system, package structure, dependency management, and package resolution architecture of the INNELI programming language.

The module system allows developers to organize source code into reusable and independently maintainable components.

The package management system allows developers to distribute, install, update, and manage reusable software libraries.

INNELI aims to provide a consistent development experience for small applications, enterprise software, libraries, and large-scale projects.

# 2. Design Principles

The module and package system must follow these principles:

1. Clear code organization.
2. Explicit dependency declarations.
3. Predictable module resolution.
4. Controlled symbol visibility.
5. Reusable software components.
6. Versioned dependencies.
7. Reproducible builds.
8. Circular dependency detection.
9. Secure package distribution.
10. Cross-platform compatibility.

# 3. Module System

A module is a logical unit of source code.

Modules may contain:

- Functions.
- Variables.
- Constants.
- Structures.
- Classes.
- Interfaces.
- Enumerations.
- Nested modules.
- Type declarations.

Each module must have a well-defined namespace.

# 4. Module Declaration

INNELI will support module declarations.

Proposed syntax:

```inneli
module math
```

A module may be represented by a source file or a directory containing a module entry file.

The compiler must associate module declarations with their resolved source locations.

The exact relationship between file paths and module names must be deterministic.

# 5. Module Structure

A typical INNELI project may use the following structure:

```text
my-project/
│
├── src/
│   ├── main.inl
│   ├── math.inl
│   │
│   ├── auth/
│   │   └── mod.inl
│   │
│   └── database/
│       └── mod.inl
│
├── tests/
├── examples/
└── inl.toml
```

The `src` directory contains application source code.

The `tests` directory contains project tests.

The `examples` directory contains usage examples.

The `inl.toml` file defines package and project configuration.

# 6. Import System

INNELI will provide an explicit import mechanism.

Basic syntax:

```inneli
import math
```

A module may be imported using its qualified name.

Example:

```inneli
import database.connection
```

Imported symbols must be accessible according to their visibility rules.

# 7. Selective Imports

INNELI should support importing selected symbols from a module.

Proposed syntax:

```inneli
from math import sqrt, pow
```

This feature is planned for a future language revision unless validated and included in the initial grammar.

# 8. Aliased Imports

Developers may assign an alias to an imported module.

Proposed syntax:

```inneli
import database.connection as db
```

Usage:

```inneli
db.connect()
```

Aliases must not silently modify the original module identity.

# 9. Export System

INNELI will use explicit visibility declarations.

The `pub` keyword marks declarations as publicly accessible.

Example:

```inneli
pub func add(a: Int, b: Int) -> Int {
    return a + b
}
```

Declarations without public visibility will be private to their permitted module scope by default.

The compiler must enforce visibility during semantic analysis.

# 10. Visibility Rules

INNELI will initially define the following visibility categories:

## 10.1 Private

A private declaration is accessible only within its permitted declaring module or scope.

Example:

```inneli
func calculate_internal() {
    show("Internal function")
}
```

## 10.2 Public

A public declaration can be accessed by importing modules.

Example:

```inneli
pub func calculate() {
    show("Public function")
}
```

## 10.3 Restricted Visibility

Future versions may introduce package-level and parent-module visibility.

These rules must be explicitly defined before implementation.

# 11. Nested Modules

Modules may contain nested modules.

Example:

```text
src/
│
├── main.inl
│
└── network/
    ├── mod.inl
    ├── client.inl
    └── server.inl
```

Nested modules must have deterministic qualified names.

Example:

```inneli
import network.client
```

The compiler must detect invalid or unresolved module paths.

# 12. Module Resolution

The compiler must resolve imported modules using documented rules.

The initial resolution strategy will consider:

1. The current package.
2. The project's source directory.
3. Declared package dependencies.
4. Standard library modules.

The compiler must not silently select an ambiguous module.

Module resolution must be deterministic across supported operating systems.

# 13. Package System

A package is a distributable software unit containing source code, metadata, and optional resources.

Packages may provide:

- Libraries.
- Frameworks.
- Command-line tools.
- Development utilities.
- Reusable application components.

Each package must have a unique identity within its registry namespace.

# 14. Package Configuration

Every INNELI package will use an `inl.toml` configuration file.

Proposed structure:

```toml
[package]
name = "my-project"
version = "0.1.0"
description = "My INNELI application"
edition = "2027"

[dependencies]

[dev-dependencies]
```

The package manifest must define the package identity and its dependencies.

Additional metadata may include:

- Authors.
- License.
- Repository.
- Homepage.
- Documentation.
- Minimum compiler version.
- Supported platforms.

The exact manifest schema will be versioned.

# 15. Package Naming

Package names must follow registry naming rules.

Names should:

- Be unique within their registry namespace.
- Use a documented character set.
- Avoid reserved names.
- Avoid impersonating official packages.
- Remain stable after publication.

The package registry must prevent unauthorized name conflicts.

# 16. Dependency Management

Packages may depend on other packages.

Example:

```toml
[dependencies]
database = "1.0.0"
http = "2.1.0"
```

The package manager must resolve compatible versions.

Dependency resolution must consider:

- Requested version constraints.
- Transitive dependencies.
- Platform requirements.
- Compiler compatibility.
- Dependency conflicts.

The resolver must report incompatible dependency requirements clearly.

# 17. Semantic Versioning

INNELI packages will follow Semantic Versioning.

Version format:

```text
MAJOR.MINOR.PATCH
```

Meaning:

- MAJOR: Incompatible API changes.
- MINOR: Backward-compatible functionality.
- PATCH: Backward-compatible bug fixes.

The package manager must support documented version constraints.

# 18. Lockfile

INNELI projects will use an `inl.lock` file.

The lockfile records the exact resolved dependency versions and integrity information.

Its purposes include:

- Reproducible builds.
- Dependency consistency.
- Supply-chain verification.
- Dependency auditing.

The lockfile should be generated and updated by the package manager rather than edited manually.

Applications and executable projects should commit their lockfiles to version control.

# 19. Package Manager CLI

The official package manager will be integrated into the `inl` command-line interface.

Proposed commands:

## Initialize a project

```powershell
inl init my-project
```

## Create a package

```powershell
inl new my-library
```

## Install dependencies

```powershell
inl install
```

## Add a dependency

```powershell
inl add database
```

## Remove a dependency

```powershell
inl remove database
```

## Update dependencies

```powershell
inl update
```

## Build a project

```powershell
inl build
```

## Run a project

```powershell
inl run
```

## Publish a package

```powershell
inl publish
```

The final command interface must remain consistent and documented.

# 20. Package Registry

INNELI will support an official package registry.

The registry will provide:

- Package publishing.
- Package downloads.
- Version management.
- Package metadata.
- Dependency information.
- Package ownership.
- Package search.
- Integrity verification.
- Security advisories.

The registry must provide authenticated publishing and prevent unauthorized package modifications.

# 21. Package Integrity and Security

Package installation must include integrity verification.

The package manager should support:

- Cryptographic checksums.
- Trusted package metadata.
- Secure transport.
- Dependency auditing.
- Package provenance.
- Registry authentication.
- Vulnerability reporting.

Installing a package must not automatically execute arbitrary package scripts without an explicit and documented security policy.

# 22. Circular Dependencies

Circular module dependencies must be detected.

Example:

```text
module_a imports module_b
module_b imports module_a
```

The compiler must reject unsupported circular dependencies with a clear diagnostic.

The language specification must distinguish between circular module references and circular runtime initialization.

# 23. Build System Integration

The module and package systems must integrate with the INNELI build system.

The build system must:

- Resolve project modules.
- Load package metadata.
- Resolve dependencies.
- Validate compiler compatibility.
- Track source changes.
- Support incremental compilation.
- Produce deterministic build outputs where possible.

# 24. Standard Library Integration

INNELI will provide an official standard library.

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

The standard library must have documented APIs and compatibility guarantees.

# 25. Workspace Support

Future versions may support multi-package workspaces.

A workspace may contain multiple related packages managed through one root configuration.

Example:

```text
workspace/
│
├── inl.toml
│
├── apps/
│   └── server/
│       └── inl.toml
│
└── libraries/
    └── common/
        └── inl.toml
```

Workspace support must allow local package dependencies and coordinated builds.

# 26. Diagnostics

The compiler and package manager must report:

- Unresolved imports.
- Missing packages.
- Invalid module paths.
- Visibility violations.
- Dependency conflicts.
- Version incompatibilities.
- Circular dependencies.
- Package integrity failures.
- Invalid package manifests.

Diagnostics must include actionable information whenever possible.

# 27. Implementation Priorities

Initial implementation:

- Single-package project structure.
- Source module discovery.
- Basic imports.
- Public and private visibility.
- Module resolution.
- Basic `inl.toml` parsing.
- Local module dependencies.

Later implementation:

- External package dependencies.
- Version resolution.
- Lockfile generation.
- Official package registry.
- Package publishing.
- Workspaces.
- Dependency auditing.
- Advanced incremental compilation.

# 28. Compatibility

Module names, import semantics, visibility rules, and package metadata are part of the language and tooling contract.

Breaking changes must be documented and versioned.

The package manager must preserve reproducibility across compatible compiler releases.

# 29. Status

This document defines the initial module and package architecture for INNELI 0.1.0.

The specification is a draft.

Import grammar, module resolution, package metadata, and dependency resolution must be validated through implementation prototypes and conformance tests before stable release.