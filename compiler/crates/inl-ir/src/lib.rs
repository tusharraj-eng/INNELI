//! INNELI Intermediate Representation (IR) layer.
//!
//! The crate lowers the currently implemented parser AST into a deterministic,
//! inspectable, register-based IR. It intentionally does not emit machine code.

pub mod ir;
pub mod lower;
pub mod printer;
pub mod verifier;

pub use ir::*;
pub use lower::{LowerError, Lowerer, lower_program};
pub use printer::format_module;
pub use verifier::{IrValidationError, verify_module};
