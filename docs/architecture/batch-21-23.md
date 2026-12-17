# INNELI Batches 21–23 Architecture

## Batch 21 — Concurrency foundations
`inl-concurrency` provides a thread-safe FIFO task scheduler, task identifiers, and queued/running lifecycle primitives. It is a runtime foundation; INNELI source-level `async`/`await`, VM suspension, worker execution, cancellation, and I/O integration are not yet implemented.

## Batch 22 — Optimization foundations
`inl-opt` provides a conservative IR constant-folding pass for checked integer arithmetic and boolean operations. Overflow and division-by-zero are left unchanged. Dead-code elimination and optimizer integration into the compiler driver remain future work.

## Batch 23 — Debugger foundations
`inl-debug` provides code locations, breakpoint management, single-step state, and debug event recording. The VM does not yet emit these events automatically; bytecode source maps, variable inspection, call-stack control, and CLI debugger commands remain future work.

## Validation
Run `cargo fmt --all`, `cargo check --workspace --all-targets`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` in CI.
