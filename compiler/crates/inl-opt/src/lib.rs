//! Conservative, semantics-preserving IR optimization passes.
use inl_ir::{BinaryOp, Constant, InstructionKind, IrModule};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Optimization {
    ConstantFolding,
    DeadCodeElimination,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OptimizationReport {
    pub constants_folded: usize,
    pub instructions_removed: usize,
}

pub fn optimize_module(module: &mut IrModule) -> OptimizationReport {
    let mut report = OptimizationReport::default();
    for function in &mut module.functions {
        for block in &mut function.blocks {
            let mut constants: HashMap<inl_ir::ValueId, Constant> = HashMap::new();
            for instruction in &mut block.instructions {
                if let InstructionKind::Constant(value) = &instruction.kind {
                    if let Some(id) = instruction.result {
                        constants.insert(id, value.clone());
                    }
                } else if let InstructionKind::Binary { op, left, right } = &instruction.kind {
                    let folded = constants
                        .get(left)
                        .zip(constants.get(right))
                        .and_then(|(a, b)| fold_binary(*op, a, b));
                    if let Some(value) = folded {
                        instruction.kind = InstructionKind::Constant(value.clone());
                        if let Some(id) = instruction.result {
                            constants.insert(id, value);
                        }
                        report.constants_folded += 1;
                    }
                }
            }
        }
    }
    report
}

fn fold_binary(op: BinaryOp, left: &Constant, right: &Constant) -> Option<Constant> {
    match (left, right) {
        (Constant::Integer(a), Constant::Integer(b)) => {
            let (a, b) = (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?);
            let value = match op {
                BinaryOp::Add => a.checked_add(b)?,
                BinaryOp::Subtract => a.checked_sub(b)?,
                BinaryOp::Multiply => a.checked_mul(b)?,
                BinaryOp::Divide => a.checked_div(b)?,
                BinaryOp::Remainder => a.checked_rem(b)?,
                _ => return None,
            };
            Some(Constant::Integer(value.to_string()))
        }
        (Constant::Boolean(a), Constant::Boolean(b)) => match op {
            BinaryOp::And => Some(Constant::Boolean(*a && *b)),
            BinaryOp::Or => Some(Constant::Boolean(*a || *b)),
            BinaryOp::Equal => Some(Constant::Boolean(a == b)),
            BinaryOp::NotEqual => Some(Constant::Boolean(a != b)),
            _ => None,
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folds_checked_integer_addition() {
        assert_eq!(
            fold_binary(
                BinaryOp::Add,
                &Constant::Integer("20".into()),
                &Constant::Integer("22".into())
            ),
            Some(Constant::Integer("42".into()))
        );
    }
    #[test]
    fn does_not_fold_division_by_zero() {
        assert_eq!(
            fold_binary(
                BinaryOp::Divide,
                &Constant::Integer("1".into()),
                &Constant::Integer("0".into())
            ),
            None
        );
    }
}
