use inl_ir::{
    BasicBlock, BlockId, Constant, Instruction, InstructionKind, IrFunction, IrModule, IrType,
    Terminator, ValueId, verify_module,
};

fn instruction(result: u32, value: &str) -> Instruction {
    Instruction {
        result: Some(ValueId(result)),
        ty: IrType::I64,
        kind: InstructionKind::Constant(Constant::Integer(value.into())),
        span: None,
    }
}
fn function(blocks: Vec<BasicBlock>) -> IrModule {
    IrModule {
        name: "verify-tests".into(),
        globals: vec![],
        type_declarations: vec![],
        functions: vec![IrFunction {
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
        BasicBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: vec![],
            terminator: Some(Terminator::Return(None)),
        },
        BasicBlock {
            id: BlockId(0),
            name: "duplicate".into(),
            instructions: vec![],
            terminator: Some(Terminator::Return(None)),
        },
    ];
    assert!(
        verify_module(&function(blocks))
            .unwrap_err()
            .iter()
            .any(|e| e.message.contains("duplicate basic block"))
    );
}
#[test]
fn rejects_use_before_definition_in_same_block() {
    let block = BasicBlock {
        id: BlockId(0),
        name: "entry".into(),
        instructions: vec![
            Instruction {
                result: Some(ValueId(1)),
                ty: IrType::I64,
                kind: InstructionKind::Unary {
                    op: inl_ir::UnaryOp::Negative,
                    operand: ValueId(0),
                },
                span: None,
            },
            instruction(0, "1"),
        ],
        terminator: Some(Terminator::Return(Some(ValueId(1)))),
    };
    assert!(
        verify_module(&function(vec![block]))
            .unwrap_err()
            .iter()
            .any(|e| e.message.contains("used before its definition"))
    );
}
#[test]
fn rejects_value_defined_on_only_one_branch_used_after_merge() {
    let blocks = vec![
        BasicBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: vec![instruction(0, "1")],
            terminator: Some(Terminator::ConditionalBranch {
                condition: ValueId(0),
                then_block: BlockId(1),
                else_block: BlockId(2),
            }),
        },
        BasicBlock {
            id: BlockId(1),
            name: "then".into(),
            instructions: vec![instruction(1, "2")],
            terminator: Some(Terminator::Branch(BlockId(3))),
        },
        BasicBlock {
            id: BlockId(2),
            name: "else".into(),
            instructions: vec![],
            terminator: Some(Terminator::Branch(BlockId(3))),
        },
        BasicBlock {
            id: BlockId(3),
            name: "merge".into(),
            instructions: vec![],
            terminator: Some(Terminator::Return(Some(ValueId(1)))),
        },
    ];
    assert!(
        verify_module(&function(blocks))
            .unwrap_err()
            .iter()
            .any(|e| e.message.contains("dominance"))
    );
}
#[test]
fn accepts_definition_that_dominates_successor_block() {
    let blocks = vec![
        BasicBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: vec![instruction(0, "1")],
            terminator: Some(Terminator::Branch(BlockId(1))),
        },
        BasicBlock {
            id: BlockId(1),
            name: "next".into(),
            instructions: vec![],
            terminator: Some(Terminator::Return(Some(ValueId(0)))),
        },
    ];
    verify_module(&function(blocks)).expect("entry definition dominates successor");
}
