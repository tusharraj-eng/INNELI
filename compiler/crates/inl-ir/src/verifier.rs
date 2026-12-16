use std::collections::HashSet;

use crate::ir::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrValidationError {
    pub function: String,
    pub block: Option<String>,
    pub message: String,
}

impl std::fmt::Display for IrValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "IR validation error in {}{}: {}",
            self.function,
            self.block
                .as_ref()
                .map(|b| format!("::{b}"))
                .unwrap_or_default(),
            self.message
        )
    }
}

impl std::error::Error for IrValidationError {}

pub fn verify_module(module: &IrModule) -> Result<(), Vec<IrValidationError>> {
    let mut errors = Vec::new();
    let mut function_names = HashSet::new();

    for function in &module.functions {
        if !function_names.insert(function.name.as_str()) {
            errors.push(err(function, None, "duplicate function name"));
        }

        let block_ids: HashSet<_> = function.blocks.iter().map(|block| block.id).collect();
        if !block_ids.contains(&function.entry) {
            errors.push(err(function, None, "entry block does not exist"));
        }

        let mut value_ids = HashSet::new();
        for block in &function.blocks {
            for instruction in &block.instructions {
                if let Some(id) = instruction.result
                    && !value_ids.insert(id)
                {
                    errors.push(err(
                        function,
                        Some(&block.name),
                        "duplicate SSA value identifier",
                    ));
                }
            }

            if block.terminator.is_none() {
                errors.push(err(
                    function,
                    Some(&block.name),
                    "basic block has no terminator",
                ));
            }

            if let Some(term) = &block.terminator {
                match term {
                    Terminator::Branch(target) if !block_ids.contains(target) => {
                        errors.push(err(
                            function,
                            Some(&block.name),
                            "branch target does not exist",
                        ));
                    }
                    Terminator::ConditionalBranch {
                        then_block,
                        else_block,
                        ..
                    } if !block_ids.contains(then_block) || !block_ids.contains(else_block) => {
                        errors.push(err(
                            function,
                            Some(&block.name),
                            "conditional branch target does not exist",
                        ));
                    }
                    _ => {}
                }
            }
        }

        for block in &function.blocks {
            for instruction in &block.instructions {
                for operand in operands(&instruction.kind) {
                    if !value_ids.contains(&operand) {
                        errors.push(err(
                            function,
                            Some(&block.name),
                            &format!("instruction references undefined value %{}", operand.0),
                        ));
                    }
                }
            }

            if let Some(Terminator::ConditionalBranch { condition, .. }) = &block.terminator
                && !value_ids.contains(condition)
            {
                errors.push(err(
                    function,
                    Some(&block.name),
                    "conditional branch references undefined condition value",
                ));
            }

            if let Some(Terminator::Return(Some(value)) | Terminator::Throw(value)) =
                &block.terminator
                && !value_ids.contains(value)
            {
                errors.push(err(
                    function,
                    Some(&block.name),
                    "terminator references undefined value",
                ));
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn err(function: &IrFunction, block: Option<&str>, message: &str) -> IrValidationError {
    IrValidationError {
        function: function.name.clone(),
        block: block.map(str::to_owned),
        message: message.into(),
    }
}

fn operands(kind: &InstructionKind) -> Vec<ValueId> {
    match kind {
        InstructionKind::Constant(_) | InstructionKind::Load { .. } => vec![],
        InstructionKind::Store { value, .. }
        | InstructionKind::Unary { operand: value, .. }
        | InstructionKind::Propagate(value)
        | InstructionKind::Cast { value, .. }
        | InstructionKind::Assign { value, .. } => vec![*value],
        InstructionKind::Binary { left, right, .. }
        | InstructionKind::Index {
            object: left,
            index: right,
        } => vec![*left, *right],
        InstructionKind::Call { callee, arguments } => std::iter::once(*callee)
            .chain(arguments.iter().copied())
            .collect(),
        InstructionKind::Member { object, .. } => vec![*object],
        InstructionKind::MakeArray(values) | InstructionKind::MakeTuple(values) => values.clone(),
        InstructionKind::MakeStruct { fields, .. } => {
            fields.iter().map(|(_, value)| *value).collect()
        }
    }
}
