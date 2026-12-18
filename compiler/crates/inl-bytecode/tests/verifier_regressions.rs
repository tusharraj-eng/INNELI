use inl_bytecode::{
    BYTECODE_VERSION, BytecodeBlock, BytecodeFunction, BytecodeInstruction, BytecodeModule,
    BytecodeOp, BytecodeTerminator, verify_bytecode,
};
use inl_ir::{BlockId, Constant, IrType, ValueId};
fn constant(id: u32) -> BytecodeInstruction {
    BytecodeInstruction {
        destination: Some(ValueId(id)),
        ty: IrType::I64,
        operation: BytecodeOp::LoadConstant(Constant::Integer("1".into())),
    }
}
fn module(blocks: Vec<BytecodeBlock>) -> BytecodeModule {
    BytecodeModule {
        name: "verify-tests".into(),
        version: BYTECODE_VERSION,
        globals: vec![],
        type_declarations: vec![],
        functions: vec![BytecodeFunction {
            name: "f".into(),
            parameters: vec![],
            return_type: IrType::Void,
            blocks,
            entry: BlockId(0),
        }],
    }
}
#[test]
fn rejects_duplicate_block_ids() {
    let blocks = vec![
        BytecodeBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: vec![],
            terminator: BytecodeTerminator::Return(None),
        },
        BytecodeBlock {
            id: BlockId(0),
            name: "duplicate".into(),
            instructions: vec![],
            terminator: BytecodeTerminator::Return(None),
        },
    ];
    assert!(
        verify_bytecode(&module(blocks))
            .unwrap_err()
            .iter()
            .any(|e| e.message.contains("duplicate basic block"))
    );
}
#[test]
fn rejects_use_before_definition_in_same_block() {
    let use_first = BytecodeInstruction {
        destination: Some(ValueId(1)),
        ty: IrType::I64,
        operation: BytecodeOp::Unary {
            op: inl_ir::UnaryOp::Negative,
            operand: ValueId(0),
        },
    };
    let block = BytecodeBlock {
        id: BlockId(0),
        name: "entry".into(),
        instructions: vec![use_first, constant(0)],
        terminator: BytecodeTerminator::Return(Some(ValueId(1))),
    };
    assert!(
        verify_bytecode(&module(vec![block]))
            .unwrap_err()
            .iter()
            .any(|e| e.message.contains("used before its definition"))
    );
}
#[test]
fn rejects_non_dominating_branch_value_at_merge() {
    let blocks = vec![
        BytecodeBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: vec![constant(0)],
            terminator: BytecodeTerminator::JumpIf {
                condition: ValueId(0),
                then_block: BlockId(1),
                else_block: BlockId(2),
            },
        },
        BytecodeBlock {
            id: BlockId(1),
            name: "then".into(),
            instructions: vec![constant(1)],
            terminator: BytecodeTerminator::Jump(BlockId(3)),
        },
        BytecodeBlock {
            id: BlockId(2),
            name: "else".into(),
            instructions: vec![],
            terminator: BytecodeTerminator::Jump(BlockId(3)),
        },
        BytecodeBlock {
            id: BlockId(3),
            name: "merge".into(),
            instructions: vec![],
            terminator: BytecodeTerminator::Return(Some(ValueId(1))),
        },
    ];
    assert!(
        verify_bytecode(&module(blocks))
            .unwrap_err()
            .iter()
            .any(|e| e.message.contains("dominance"))
    );
}
#[test]
fn accepts_value_dominating_successor_block() {
    let blocks = vec![
        BytecodeBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: vec![constant(0)],
            terminator: BytecodeTerminator::Jump(BlockId(1)),
        },
        BytecodeBlock {
            id: BlockId(1),
            name: "next".into(),
            instructions: vec![],
            terminator: BytecodeTerminator::Return(Some(ValueId(0))),
        },
    ];
    verify_bytecode(&module(blocks)).expect("entry definition dominates successor");
}
