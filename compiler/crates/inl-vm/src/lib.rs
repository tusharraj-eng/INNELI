//! INNELI virtual machine for executing verified `.inbc` bytecode modules.

mod error;
mod io;
mod stdlib;
mod value;
mod vm;

pub use error::{VmError, VmErrorKind};
pub use io::RuntimeIo;
pub use stdlib::builtin_names;
pub use value::Value;
pub use vm::{Vm, VmConfig};
