use crate::{BytecodeBlock, BytecodeFunction, BytecodeModule, BytecodeOp, BytecodeTerminator};
use inl_ir::{BlockId, ValueId};
use std::collections::{HashMap, HashSet};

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

/// Verify bytecode version, function/CFG structure, value definitions, and SSA dominance.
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
    let block_map: HashMap<BlockId, &BytecodeBlock> =
        function
            .blocks
            .iter()
            .fold(HashMap::new(), |mut map, block| {
                map.entry(block.id).or_insert(block);
                map
            });
    let mut predecessors: HashMap<BlockId, HashSet<BlockId>> =
        block_ids.iter().map(|id| (*id, HashSet::new())).collect();
    for block in &function.blocks {
        match &block.terminator {
            BytecodeTerminator::Jump(target) => check_target_and_add(
                function,
                block,
                *target,
                &block_ids,
                &mut predecessors,
                errors,
            ),
            BytecodeTerminator::JumpIf {
                then_block,
                else_block,
                ..
            } => {
                check_target_and_add(
                    function,
                    block,
                    *then_block,
                    &block_ids,
                    &mut predecessors,
                    errors,
                );
                check_target_and_add(
                    function,
                    block,
                    *else_block,
                    &block_ids,
                    &mut predecessors,
                    errors,
                );
            }
            _ => {}
        }
    }

    let mut definitions: HashMap<ValueId, (BlockId, usize)> = HashMap::new();
    for block in &function.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            if let Some(destination) = instruction.destination {
                if let std::collections::hash_map::Entry::Vacant(entry) =
                    definitions.entry(destination)
                {
                    entry.insert((block.id, index));
                } else {
                    errors.push(err(
                        function,
                        Some(&block.name),
                        "duplicate value identifier",
                    ));
                }
            }
        }
    }
    let dominators = compute_dominators(function, &block_ids, &block_map, &predecessors);
    for block in &function.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            for operand in operands(&instruction.operation) {
                verify_use(
                    function,
                    block,
                    index,
                    operand,
                    &definitions,
                    &dominators,
                    errors,
                );
            }
        }
        let term_operands = match &block.terminator {
            BytecodeTerminator::JumpIf { condition, .. } => vec![*condition],
            BytecodeTerminator::Return(Some(value)) | BytecodeTerminator::Throw(value) => {
                vec![*value]
            }
            _ => vec![],
        };
        for operand in term_operands {
            verify_use(
                function,
                block,
                block.instructions.len(),
                operand,
                &definitions,
                &dominators,
                errors,
            );
        }
    }
}

fn compute_dominators(
    function: &BytecodeFunction,
    block_ids: &HashSet<BlockId>,
    block_map: &HashMap<BlockId, &BytecodeBlock>,
    predecessors: &HashMap<BlockId, HashSet<BlockId>>,
) -> HashMap<BlockId, HashSet<BlockId>> {
    let mut reachable = HashSet::new();
    let mut stack = vec![function.entry];
    while let Some(id) = stack.pop() {
        if !block_ids.contains(&id) || !reachable.insert(id) {
            continue;
        }
        if let Some(block) = block_map.get(&id) {
            match &block.terminator {
                BytecodeTerminator::Jump(target) => stack.push(*target),
                BytecodeTerminator::JumpIf {
                    then_block,
                    else_block,
                    ..
                } => {
                    stack.push(*then_block);
                    stack.push(*else_block);
                }
                _ => {}
            }
        }
    }
    let mut dominators = HashMap::new();
    for id in block_ids {
        dominators.insert(
            *id,
            if *id == function.entry || !reachable.contains(id) {
                HashSet::from([*id])
            } else {
                reachable.clone()
            },
        );
    }
    let mut changed = true;
    while changed {
        changed = false;
        for id in reachable.iter().copied().filter(|id| *id != function.entry) {
            let preds: Vec<BlockId> = predecessors
                .get(&id)
                .into_iter()
                .flatten()
                .copied()
                .filter(|p| reachable.contains(p))
                .collect();
            let mut next = if let Some(first) = preds.first() {
                dominators.get(first).cloned().unwrap_or_default()
            } else {
                HashSet::new()
            };
            for pred in preds.iter().skip(1) {
                if let Some(doms) = dominators.get(pred) {
                    next.retain(|item| doms.contains(item));
                }
            }
            next.insert(id);
            if dominators.get(&id) != Some(&next) {
                dominators.insert(id, next);
                changed = true;
            }
        }
    }
    dominators
}

fn verify_use(
    function: &BytecodeFunction,
    block: &BytecodeBlock,
    index: usize,
    value: ValueId,
    definitions: &HashMap<ValueId, (BlockId, usize)>,
    dominators: &HashMap<BlockId, HashSet<BlockId>>,
    errors: &mut Vec<BytecodeValidationError>,
) {
    let Some((def_block, def_index)) = definitions.get(&value).copied() else {
        errors.push(err(
            function,
            Some(&block.name),
            &format!("instruction references undefined value %{}", value.0),
        ));
        return;
    };
    let valid = if def_block == block.id {
        def_index < index
    } else {
        dominators
            .get(&block.id)
            .is_some_and(|set| set.contains(&def_block))
    };
    if !valid {
        errors.push(err(
            function,
            Some(&block.name),
            &format!(
                "value %{} is used before its definition or outside its defining block's dominance",
                value.0
            ),
        ));
    }
}

fn check_target_and_add(
    function: &BytecodeFunction,
    block: &BytecodeBlock,
    target: BlockId,
    ids: &HashSet<BlockId>,
    predecessors: &mut HashMap<BlockId, HashSet<BlockId>>,
    errors: &mut Vec<BytecodeValidationError>,
) {
    if !ids.contains(&target) {
        errors.push(err(
            function,
            Some(&block.name),
            &format!("branch target bb{} does not exist", target.0),
        ));
    } else {
        predecessors.entry(target).or_default().insert(block.id);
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
