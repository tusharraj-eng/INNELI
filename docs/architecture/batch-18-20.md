# Batch 18–20 Architecture Notes

## Module graph
`inl_semantic::ModuleGraph` stores nodes in a `BTreeMap` and dependencies in `BTreeSet`s, giving deterministic traversal. `compilation_order` uses depth-first traversal and returns dependencies before dependants. Cycles and missing dependencies are errors. `resolve_path` rejects absolute and parent-traversal paths.

## Standard library
The VM builtin registry remains the runtime source of truth. The compiler's semantic allow-list is kept synchronized so builtin identifiers are not incorrectly diagnosed as undefined. New operations are implemented in the VM's builtin dispatcher with explicit arity/type checks.

## Ownership state machine
`OwnershipTracker` is a reusable semantic primitive. It models a single named value's state and exposes declaration, read, move, borrow and end-borrow transitions. It deliberately does not yet infer lifetimes, track field projections, or integrate with AST control-flow joins.
