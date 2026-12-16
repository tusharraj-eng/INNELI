use crate::{BytecodeFunction, BytecodeModule, BytecodeOp, BytecodeTerminator};
use inl_ir::{BlockId, ValueId};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeValidationError {
    pub function: String,
    pub block: Option<String>,
    pub message: String,
}
impl std::fmt::Display for BytecodeValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "bytecode validation error in {}{}: {}",
            self.function,
            self.block
                .as_ref()
                .map(|b| format!("::{b}"))
                .unwrap_or_default(),
            self.message
        )
    }
}
impl std::error::Error for BytecodeValidationError {}

pub fn verify_bytecode(module: &BytecodeModule) -> Result<(), Vec<BytecodeValidationError>> {
    let mut errors = Vec::new();
    if module.version != crate::BYTECODE_VERSION {
        errors.push(BytecodeValidationError {
            function: "<module>".into(),
            block: None,
            message: format!("unsupported bytecode version {}", module.version),
        });
    }
    let mut function_names = HashSet::new();
    for function in &module.functions {
        if !function_names.insert(function.name.as_str()) {
            errors.push(err(function, None, "duplicate function name"));
        }
        verify_function(function, &mut errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn verify_function(function: &BytecodeFunction, errors: &mut Vec<BytecodeValidationError>) {
    let mut block_ids = HashSet::<BlockId>::new();
    for block in &function.blocks {
        if !block_ids.insert(block.id) {
            errors.push(err(
                function,
                Some(&block.name),
                "duplicate basic block identifier",
            ));
        }
    }
    if !block_ids.contains(&function.entry) {
        errors.push(err(function, None, "entry block does not exist"));
    }
    let mut values = HashSet::<ValueId>::new();
    for block in &function.blocks {
        for instruction in &block.instructions {
            if let Some(destination) = instruction.destination
                && !values.insert(destination)
            {
                errors.push(err(
                    function,
                    Some(&block.name),
                    "duplicate value identifier",
                ));
            }
        }
    }
    for block in &function.blocks {
        for instruction in &block.instructions {
            for operand in operands(&instruction.operation) {
                if !values.contains(&operand) {
                    errors.push(err(
                        function,
                        Some(&block.name),
                        &format!("instruction references undefined value %{}", operand.0),
                    ));
                }
            }
        }
        match &block.terminator {
            BytecodeTerminator::Jump(target) => {
                check_target(function, block, *target, &block_ids, errors)
            }
            BytecodeTerminator::JumpIf {
                condition,
                then_block,
                else_block,
            } => {
                if !values.contains(condition) {
                    errors.push(err(
                        function,
                        Some(&block.name),
                        "conditional jump references undefined condition value",
                    ));
                }
                check_target(function, block, *then_block, &block_ids, errors);
                check_target(function, block, *else_block, &block_ids, errors);
            }
            BytecodeTerminator::Return(Some(value)) | BytecodeTerminator::Throw(value) => {
                if !values.contains(value) {
                    errors.push(err(
                        function,
                        Some(&block.name),
                        "terminator references undefined value",
                    ));
                }
            }
            BytecodeTerminator::Return(None) | BytecodeTerminator::Trap => {}
        }
    }
}

fn check_target(
    function: &BytecodeFunction,
    block: &crate::BytecodeBlock,
    target: BlockId,
    ids: &HashSet<BlockId>,
    errors: &mut Vec<BytecodeValidationError>,
) {
    if !ids.contains(&target) {
        errors.push(err(
            function,
            Some(&block.name),
            &format!("branch target bb{} does not exist", target.0),
        ));
    }
}
fn err(function: &BytecodeFunction, block: Option<&str>, message: &str) -> BytecodeValidationError {
    BytecodeValidationError {
        function: function.name.clone(),
        block: block.map(str::to_owned),
        message: message.into(),
    }
}
fn operands(op: &BytecodeOp) -> Vec<ValueId> {
    match op {
        BytecodeOp::LoadConstant(_) | BytecodeOp::LoadName(_) => vec![],
        BytecodeOp::StoreName { value, .. }
        | BytecodeOp::Unary { operand: value, .. }
        | BytecodeOp::Propagate(value)
        | BytecodeOp::Cast { value, .. }
        | BytecodeOp::Assign { value, .. } => vec![*value],
        BytecodeOp::Binary { left, right, .. }
        | BytecodeOp::GetIndex {
            object: left,
            index: right,
        } => vec![*left, *right],
        BytecodeOp::Call { callee, arguments } => std::iter::once(*callee)
            .chain(arguments.iter().copied())
            .collect(),
        BytecodeOp::GetMember { object, .. } => vec![*object],
        BytecodeOp::BuildArray(values) | BytecodeOp::BuildTuple(values) => values.clone(),
        BytecodeOp::BuildStruct { fields, .. } => fields.iter().map(|(_, value)| *value).collect(),
    }
}
