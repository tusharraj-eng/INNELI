use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VmError {
    pub kind: VmErrorKind,
    pub message: String,
    pub stack_trace: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VmErrorKind {
    FunctionNotFound,
    ArityMismatch,
    UndefinedName,
    UndefinedValue,
    TypeError,
    DivisionByZero,
    InvalidInstruction,
    InvalidControlFlow,
    StepLimitExceeded,
    CallDepthExceeded,
    IndexOutOfBounds,
    MissingMember,
    ParseConstant,
    InputExhausted,
    Runtime,
}

impl VmError {
    pub(crate) fn new(kind: VmErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            stack_trace: Vec::new(),
        }
    }

    pub(crate) fn with_frame(mut self, frame: String) -> Self {
        self.stack_trace.push(frame);
        self
    }
}

impl fmt::Display for VmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VM {:?}: {}", self.kind, self.message)?;
        for frame in self.stack_trace.iter().rev() {
            write!(f, "\n  at {frame}")?;
        }
        Ok(())
    }
}
impl std::error::Error for VmError {}
