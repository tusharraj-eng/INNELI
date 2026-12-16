//! INNELI bytecode format, IR lowering, verification, serialization and disassembly.
//!
//! Format v1 is a portable, deterministic container. It preserves basic-block
//! boundaries and symbolic block IDs; the VM may map these to instruction offsets.

pub mod bytecode;
pub mod disassembler;
pub mod emitter;
pub mod serializer;
pub mod verifier;

pub use bytecode::*;
pub use disassembler::disassemble;
pub use emitter::{BytecodeEmitError, emit_bytecode};
pub use serializer::{
    BYTECODE_MAGIC, BYTECODE_VERSION, BytecodeFormatError, deserialize, serialize,
};
pub use verifier::{BytecodeValidationError, verify_bytecode};
