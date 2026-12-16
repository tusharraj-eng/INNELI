use crate::{
    BYTECODE_VERSION, BytecodeBlock, BytecodeFunction, BytecodeInstruction, BytecodeModule,
    BytecodeOp, BytecodeTerminator,
};
use inl_ir::{InstructionKind, IrModule, Terminator, verify_module};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BytecodeEmitError {
    pub message: String,
}
impl std::fmt::Display for BytecodeEmitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for BytecodeEmitError {}

pub fn emit_bytecode(module: &IrModule) -> Result<BytecodeModule, BytecodeEmitError> {
    verify_module(module).map_err(|errors| BytecodeEmitError {
        message: format!(
            "cannot emit invalid IR: {}",
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        ),
    })?;
    let functions = module
        .functions
        .iter()
        .map(|function| {
            let blocks = function
                .blocks
                .iter()
                .map(|block| {
                    let instructions = block
                        .instructions
                        .iter()
                        .map(|instruction| BytecodeInstruction {
                            destination: instruction.result,
                            ty: instruction.ty.clone(),
                            operation: lower_operation(&instruction.kind),
                        })
                        .collect();
                    let terminator = match block
                        .terminator
                        .as_ref()
                        .expect("IR verifier guarantees terminators")
                    {
                        Terminator::Branch(target) => BytecodeTerminator::Jump(*target),
                        Terminator::ConditionalBranch {
                            condition,
                            then_block,
                            else_block,
                        } => BytecodeTerminator::JumpIf {
                            condition: *condition,
                            then_block: *then_block,
                            else_block: *else_block,
                        },
                        Terminator::Return(value) => BytecodeTerminator::Return(*value),
                        Terminator::Throw(value) => BytecodeTerminator::Throw(*value),
                        Terminator::Unreachable => BytecodeTerminator::Trap,
                    };
                    BytecodeBlock {
                        id: block.id,
                        name: block.name.clone(),
                        instructions,
                        terminator,
                    }
                })
                .collect();
            BytecodeFunction {
                name: function.name.clone(),
                parameters: function.parameters.clone(),
                return_type: function.return_type.clone(),
                blocks,
                entry: function.entry,
            }
        })
        .collect();
    Ok(BytecodeModule {
        name: module.name.clone(),
        version: BYTECODE_VERSION,
        globals: module.globals.clone(),
        type_declarations: module.type_declarations.clone(),
        functions,
    })
}

fn lower_operation(operation: &InstructionKind) -> BytecodeOp {
    match operation {
        InstructionKind::Constant(value) => BytecodeOp::LoadConstant(value.clone()),
        InstructionKind::Load { name } => BytecodeOp::LoadName(name.clone()),
        InstructionKind::Store { name, value } => BytecodeOp::StoreName {
            name: name.clone(),
            value: *value,
        },
        InstructionKind::Unary { op, operand } => BytecodeOp::Unary {
            op: *op,
            operand: *operand,
        },
        InstructionKind::Binary { op, left, right } => BytecodeOp::Binary {
            op: *op,
            left: *left,
            right: *right,
        },
        InstructionKind::Call { callee, arguments } => BytecodeOp::Call {
            callee: *callee,
            arguments: arguments.clone(),
        },
        InstructionKind::Member { object, name } => BytecodeOp::GetMember {
            object: *object,
            name: name.clone(),
        },
        InstructionKind::Index { object, index } => BytecodeOp::GetIndex {
            object: *object,
            index: *index,
        },
        InstructionKind::MakeArray(values) => BytecodeOp::BuildArray(values.clone()),
        InstructionKind::MakeTuple(values) => BytecodeOp::BuildTuple(values.clone()),
        InstructionKind::MakeStruct { name, fields } => BytecodeOp::BuildStruct {
            name: name.clone(),
            fields: fields.clone(),
        },
        InstructionKind::Cast { value, target } => BytecodeOp::Cast {
            value: *value,
            target: target.clone(),
        },
        InstructionKind::Propagate(value) => BytecodeOp::Propagate(*value),
        InstructionKind::Assign { name, op, value } => BytecodeOp::Assign {
            name: name.clone(),
            op: *op,
            value: *value,
        },
    }
}
