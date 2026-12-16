use inl_bytecode::{
    BYTECODE_VERSION, BytecodeBlock, BytecodeFunction, BytecodeInstruction, BytecodeModule,
    BytecodeOp, BytecodeTerminator,
};
use inl_ir::{BlockId, IrParameter, IrType, ValueId};
use inl_vm::{Value, Vm, VmConfig, VmErrorKind};

fn module_with(
    instructions: Vec<BytecodeInstruction>,
    terminator: BytecodeTerminator,
) -> BytecodeModule {
    BytecodeModule {
        name: "vm-tests".into(),
        version: BYTECODE_VERSION,
        globals: vec![],
        type_declarations: vec![],
        functions: vec![BytecodeFunction {
            name: "main".into(),
            parameters: vec![],
            return_type: IrType::I64,
            entry: BlockId(0),
            blocks: vec![BytecodeBlock {
                id: BlockId(0),
                name: "entry".into(),
                instructions,
                terminator,
            }],
        }],
    }
}
fn constant(id: u32, value: &str) -> BytecodeInstruction {
    BytecodeInstruction {
        destination: Some(ValueId(id)),
        ty: IrType::I64,
        operation: BytecodeOp::LoadConstant(inl_ir::Constant::Integer(value.into())),
    }
}

#[test]
fn executes_integer_arithmetic() {
    let module = module_with(
        vec![
            constant(0, "20"),
            constant(1, "22"),
            BytecodeInstruction {
                destination: Some(ValueId(2)),
                ty: IrType::I64,
                operation: BytecodeOp::Binary {
                    op: inl_ir::BinaryOp::Add,
                    left: ValueId(0),
                    right: ValueId(1),
                },
            },
        ],
        BytecodeTerminator::Return(Some(ValueId(2))),
    );
    assert_eq!(
        Vm::new(module).unwrap().run_main().unwrap(),
        Value::Integer(42)
    );
}

#[test]
fn executes_conditional_control_flow() {
    let module = BytecodeModule {
        name: "branch".into(),
        version: BYTECODE_VERSION,
        globals: vec![],
        type_declarations: vec![],
        functions: vec![BytecodeFunction {
            name: "main".into(),
            parameters: vec![],
            return_type: IrType::I64,
            entry: BlockId(0),
            blocks: vec![
                BytecodeBlock {
                    id: BlockId(0),
                    name: "entry".into(),
                    instructions: vec![BytecodeInstruction {
                        destination: Some(ValueId(0)),
                        ty: IrType::Bool,
                        operation: BytecodeOp::LoadConstant(inl_ir::Constant::Boolean(true)),
                    }],
                    terminator: BytecodeTerminator::JumpIf {
                        condition: ValueId(0),
                        then_block: BlockId(1),
                        else_block: BlockId(2),
                    },
                },
                BytecodeBlock {
                    id: BlockId(1),
                    name: "yes".into(),
                    instructions: vec![constant(1, "7")],
                    terminator: BytecodeTerminator::Return(Some(ValueId(1))),
                },
                BytecodeBlock {
                    id: BlockId(2),
                    name: "no".into(),
                    instructions: vec![constant(2, "9")],
                    terminator: BytecodeTerminator::Return(Some(ValueId(2))),
                },
            ],
        }],
    };
    assert_eq!(
        Vm::new(module).unwrap().run_main().unwrap(),
        Value::Integer(7)
    );
}

#[test]
fn executes_user_function_calls() {
    let main = BytecodeFunction {
        name: "main".into(),
        parameters: vec![],
        return_type: IrType::I64,
        entry: BlockId(0),
        blocks: vec![BytecodeBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: vec![
                BytecodeInstruction {
                    destination: Some(ValueId(0)),
                    ty: IrType::Function {
                        parameters: vec![IrType::I64],
                        return_type: Box::new(IrType::I64),
                    },
                    operation: BytecodeOp::LoadName("double".into()),
                },
                constant(1, "21"),
                BytecodeInstruction {
                    destination: Some(ValueId(2)),
                    ty: IrType::I64,
                    operation: BytecodeOp::Call {
                        callee: ValueId(0),
                        arguments: vec![ValueId(1)],
                    },
                },
            ],
            terminator: BytecodeTerminator::Return(Some(ValueId(2))),
        }],
    };
    let double = BytecodeFunction {
        name: "double".into(),
        parameters: vec![IrParameter {
            name: "x".into(),
            ty: IrType::I64,
        }],
        return_type: IrType::I64,
        entry: BlockId(0),
        blocks: vec![BytecodeBlock {
            id: BlockId(0),
            name: "entry".into(),
            instructions: vec![
                BytecodeInstruction {
                    destination: Some(ValueId(0)),
                    ty: IrType::I64,
                    operation: BytecodeOp::LoadName("x".into()),
                },
                constant(1, "2"),
                BytecodeInstruction {
                    destination: Some(ValueId(2)),
                    ty: IrType::I64,
                    operation: BytecodeOp::Binary {
                        op: inl_ir::BinaryOp::Multiply,
                        left: ValueId(0),
                        right: ValueId(1),
                    },
                },
            ],
            terminator: BytecodeTerminator::Return(Some(ValueId(2))),
        }],
    };
    let module = BytecodeModule {
        name: "calls".into(),
        version: BYTECODE_VERSION,
        globals: vec![],
        type_declarations: vec![],
        functions: vec![main, double],
    };
    assert_eq!(
        Vm::new(module).unwrap().run_main().unwrap(),
        Value::Integer(42)
    );
}

#[test]
fn enforces_step_limit_on_loops() {
    let module = BytecodeModule {
        name: "loop".into(),
        version: BYTECODE_VERSION,
        globals: vec![],
        type_declarations: vec![],
        functions: vec![BytecodeFunction {
            name: "main".into(),
            parameters: vec![],
            return_type: IrType::Void,
            entry: BlockId(0),
            blocks: vec![BytecodeBlock {
                id: BlockId(0),
                name: "again".into(),
                instructions: vec![],
                terminator: BytecodeTerminator::Jump(BlockId(0)),
            }],
        }],
    };
    let mut vm = Vm::with_config(
        module,
        VmConfig {
            max_steps: 5,
            max_call_depth: 8,
        },
    )
    .unwrap();
    assert_eq!(
        vm.run_main().unwrap_err().kind,
        VmErrorKind::StepLimitExceeded
    );
}

#[test]
fn rejects_wrong_argument_count() {
    let module = BytecodeModule {
        name: "arity".into(),
        version: BYTECODE_VERSION,
        globals: vec![],
        type_declarations: vec![],
        functions: vec![BytecodeFunction {
            name: "main".into(),
            parameters: vec![IrParameter {
                name: "x".into(),
                ty: IrType::I64,
            }],
            return_type: IrType::Void,
            entry: BlockId(0),
            blocks: vec![BytecodeBlock {
                id: BlockId(0),
                name: "entry".into(),
                instructions: vec![],
                terminator: BytecodeTerminator::Return(None),
            }],
        }],
    };
    assert_eq!(
        Vm::new(module).unwrap().run_main().unwrap_err().kind,
        VmErrorKind::ArityMismatch
    );
}
