INNELI Batch 10 — Virtual Machine (VM)
======================================

Crate: inl-vm

Implemented:
10.1 VM architecture and runtime context
10.2 Bytecode instruction dispatcher
10.3 Runtime values, local/global environments and value storage
10.4 Function calls, parameters, returns, recursion guard and stack trace type
10.5 Basic-block jumps, conditional branches and loop execution
10.6 Runtime errors, checked arithmetic, step limit and configurable call-depth limit

Built-in functions:
- print(args...): appends a space-separated line to Vm::output(); returns null.
- len(value): supports string, array and tuple.

Public API:
let mut vm = inl_vm::Vm::new(bytecode_module)?;
let result = vm.run_main()?;
let output = vm.output();

Or use vm.run("function_name", vec![Value::Integer(10)]) for an explicit entry function.

Install:
1. Extract inl-vm into compiler/crates/inl-vm.
2. Add "crates/inl-vm" to compiler/Cargo.toml workspace members.
3. Keep existing workspace settings and members.

Verification:
cargo fmt --all
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --no-run --workspace

Scope and limitations:
- This is the first executable VM implementation for bytecode format v1.
- Values use a safe Rust enum and per-function ValueId map; this is not a physical register allocator or compacting GC heap.
- Struct field reads, arrays/tuples, integer/float arithmetic, casts, branches, calls and basic built-ins are supported.
- Bytecode StoreName/Assign operate on the current local environment (or globals for Assign when no local exists).
- Propagate currently passes its operand through; option/result early-return semantics require dedicated language-level runtime representation.
- Throw terminators currently surface as uncaught runtime errors; try/catch execution is not implemented.
- `print` captures output in Vm::output() rather than writing directly to stdout, keeping the VM deterministic and embeddable.
- Type checking is not repeated at runtime for every IR type annotation; runtime operations perform dynamic checks.
- VM tests are supplied but must be executed by CI. `cargo test --no-run` only compiles tests.
