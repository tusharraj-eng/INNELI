//! INNELI virtual machine for executing verified `.inbc` bytecode modules.

mod error;
mod value;
mod vm;

pub use error::{VmError, VmErrorKind};
pub use value::Value;
pub use vm::{Vm, VmConfig};
