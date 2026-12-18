use std::collections::{HashMap, HashSet};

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

/// Verify module/function structure, CFG targets, SSA definitions, and SSA dominance.
pub fn verify_module(module: &IrModule) -> Result<(), Vec<IrValidationError>> {
    let mut errors = Vec::new();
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

fn verify_function(function: &IrFunction, errors: &mut Vec<IrValidationError>) {
    let mut block_ids = HashSet::new();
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

    let block_map: HashMap<BlockId, &BasicBlock> =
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
            None => errors.push(err(
                function,
                Some(&block.name),
                "basic block has no terminator",
            )),
            Some(Terminator::Branch(target)) => {
                if !block_ids.contains(target) {
                    errors.push(err(
                        function,
                        Some(&block.name),
                        "branch target does not exist",
                    ));
                } else {
                    predecessors.entry(*target).or_default().insert(block.id);
                }
            }
            Some(Terminator::ConditionalBranch {
                then_block,
                else_block,
                ..
            }) => {
                for target in [then_block, else_block] {
                    if !block_ids.contains(target) {
                        errors.push(err(
                            function,
                            Some(&block.name),
                            "conditional branch target does not exist",
                        ));
                    } else {
                        predecessors.entry(*target).or_default().insert(block.id);
                    }
                }
            }
            Some(Terminator::Return(_) | Terminator::Throw(_) | Terminator::Unreachable) => {}
        }
    }

    // Record the first definition so duplicate identifiers are diagnosed once and
    // subsequent operand checks remain deterministic.
    let mut definitions: HashMap<ValueId, (BlockId, usize)> = HashMap::new();
    for block in &function.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            if let Some(id) = instruction.result {
                if let std::collections::hash_map::Entry::Vacant(entry) = definitions.entry(id) {
                    entry.insert((block.id, index));
                } else {
                    errors.push(err(
                        function,
                        Some(&block.name),
                        "duplicate SSA value identifier",
                    ));
                }
            }
        }
    }

    let dominators = compute_dominators(function, &block_ids, &block_map, &predecessors);
    for block in &function.blocks {
        for (index, instruction) in block.instructions.iter().enumerate() {
            for operand in operands(&instruction.kind) {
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
        if let Some(term) = &block.terminator {
            let term_operands: Vec<ValueId> = match term {
                Terminator::ConditionalBranch { condition, .. } => vec![*condition],
                Terminator::Return(Some(value)) | Terminator::Throw(value) => vec![*value],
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
}

fn compute_dominators(
    function: &IrFunction,
    block_ids: &HashSet<BlockId>,
    block_map: &HashMap<BlockId, &BasicBlock>,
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
                Some(Terminator::Branch(target)) => stack.push(*target),
                Some(Terminator::ConditionalBranch {
                    then_block,
                    else_block,
                    ..
                }) => {
                    stack.push(*then_block);
                    stack.push(*else_block);
                }
                _ => {}
            }
        }
    }

    let mut dominators = HashMap::new();
    for id in block_ids {
        let initial = if *id == function.entry || !reachable.contains(id) {
            HashSet::from([*id])
        } else {
            reachable.clone()
        };
        dominators.insert(*id, initial);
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
                .filter(|pred| reachable.contains(pred))
                .collect();
            let mut next = if let Some(first) = preds.first() {
                dominators.get(first).cloned().unwrap_or_default()
            } else {
                HashSet::new()
            };
            for pred in preds.iter().skip(1) {
                if let Some(pred_doms) = dominators.get(pred) {
                    next.retain(|item| pred_doms.contains(item));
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
    function: &IrFunction,
    use_block: &BasicBlock,
    use_index: usize,
    value: ValueId,
    definitions: &HashMap<ValueId, (BlockId, usize)>,
    dominators: &HashMap<BlockId, HashSet<BlockId>>,
    errors: &mut Vec<IrValidationError>,
) {
    let Some((def_block, def_index)) = definitions.get(&value).copied() else {
        errors.push(err(
            function,
            Some(&use_block.name),
            &format!("instruction references undefined value %{}", value.0),
        ));
        return;
    };
    let valid = if def_block == use_block.id {
        def_index < use_index
    } else {
        dominators
            .get(&use_block.id)
            .is_some_and(|set| set.contains(&def_block))
    };
    if !valid {
        errors.push(err(function, Some(&use_block.name), &format!("SSA value %{} is used before its definition or outside its defining block's dominance", value.0)));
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
