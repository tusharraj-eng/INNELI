use inl_bytecode::{
    BYTECODE_VERSION, BytecodeBlock, BytecodeFunction, BytecodeInstruction, BytecodeModule,
    BytecodeOp, BytecodeTerminator,
};
use inl_ir::{BlockId, Constant, IrType, ValueId};
use inl_vm::{Value, Vm, VmErrorKind, builtin_names};

fn make_module(
    instructions: Vec<BytecodeInstruction>,
    returned: Option<ValueId>,
) -> BytecodeModule {
    BytecodeModule {
        name: "stdlib-tests".into(),
        version: BYTECODE_VERSION,
        globals: vec![],
        type_declarations: vec![],
        functions: vec![BytecodeFunction {
            name: "main".into(),
            parameters: vec![],
            return_type: IrType::Unknown,
            entry: BlockId(0),
            blocks: vec![BytecodeBlock {
                id: BlockId(0),
                name: "entry".into(),
                instructions,
                terminator: BytecodeTerminator::Return(returned),
            }],
        }],
    }
}
fn load_name(id: u32, name: &str) -> BytecodeInstruction {
    BytecodeInstruction {
        destination: Some(ValueId(id)),
        ty: IrType::Unknown,
        operation: BytecodeOp::LoadName(name.into()),
    }
}
fn load_string(id: u32, text: &str) -> BytecodeInstruction {
    BytecodeInstruction {
        destination: Some(ValueId(id)),
        ty: IrType::String,
        operation: BytecodeOp::LoadConstant(Constant::String(text.into())),
    }
}
fn call(id: u32, callee: u32, args: &[u32]) -> BytecodeInstruction {
    BytecodeInstruction {
        destination: Some(ValueId(id)),
        ty: IrType::Unknown,
        operation: BytecodeOp::Call {
            callee: ValueId(callee),
            arguments: args.iter().copied().map(ValueId).collect(),
        },
    }
}

#[test]
fn exposes_core_builtin_catalog() {
    assert!(builtin_names().contains(&"print"));
    assert!(builtin_names().contains(&"input"));
    assert!(builtin_names().contains(&"split"));
}

#[test]
fn input_reads_from_host_provided_buffer() {
    let module = make_module(
        vec![load_name(0, "input"), call(1, 0, &[])],
        Some(ValueId(1)),
    );
    let mut vm = Vm::new(module).unwrap();
    vm.provide_input("Tushar");
    assert_eq!(vm.run_main().unwrap(), Value::String("Tushar".into()));
    assert_eq!(vm.pending_input(), 0);
}

#[test]
fn input_reports_empty_buffer() {
    let module = make_module(
        vec![load_name(0, "input"), call(1, 0, &[])],
        Some(ValueId(1)),
    );
    let mut vm = Vm::new(module).unwrap();
    assert_eq!(vm.run_main().unwrap_err().kind, VmErrorKind::InputExhausted);
}

#[test]
fn println_captures_output() {
    let module = make_module(
        vec![
            load_name(0, "println"),
            load_string(1, "hello"),
            call(2, 0, &[1]),
        ],
        None,
    );
    let mut vm = Vm::new(module).unwrap();
    vm.run_main().unwrap();
    assert_eq!(vm.output(), &["hello".to_owned()]);
}

#[test]
fn string_builtins_support_unicode_and_split() {
    let module = make_module(
        vec![
            load_name(0, "len"),
            load_string(1, "héllo"),
            call(2, 0, &[1]),
            load_name(3, "split"),
            load_string(4, "red,green"),
            load_string(5, ","),
            call(6, 3, &[4, 5]),
        ],
        Some(ValueId(6)),
    );
    let mut vm = Vm::new(module).unwrap();
    assert_eq!(
        vm.run_main().unwrap(),
        Value::Array(vec![
            Value::String("red".into()),
            Value::String("green".into())
        ])
    );
}

#[test]
fn collection_push_returns_a_new_array() {
    let module = make_module(
        vec![
            load_name(0, "push"),
            BytecodeInstruction {
                destination: Some(ValueId(1)),
                ty: IrType::Unknown,
                operation: BytecodeOp::BuildArray(vec![]),
            },
            BytecodeInstruction {
                destination: Some(ValueId(2)),
                ty: IrType::I64,
                operation: BytecodeOp::LoadConstant(Constant::Integer("7".into())),
            },
            call(3, 0, &[1, 2]),
        ],
        Some(ValueId(3)),
    );
    assert_eq!(
        Vm::new(module).unwrap().run_main().unwrap(),
        Value::Array(vec![Value::Integer(7)])
    );
}

#[test]
fn type_and_numeric_builtins_work() {
    let module = make_module(
        vec![
            load_name(0, "abs"),
            BytecodeInstruction {
                destination: Some(ValueId(1)),
                ty: IrType::I64,
                operation: BytecodeOp::LoadConstant(Constant::Integer("-9".into())),
            },
            call(2, 0, &[1]),
        ],
        Some(ValueId(2)),
    );
    assert_eq!(
        Vm::new(module).unwrap().run_main().unwrap(),
        Value::Integer(9)
    );
}

fn load_integer(id: u32, value: i64) -> BytecodeInstruction {
    BytecodeInstruction {
        destination: Some(ValueId(id)),
        ty: IrType::I64,
        operation: BytecodeOp::LoadConstant(Constant::Integer(value.to_string())),
    }
}

#[test]
fn expanded_math_builtins_are_registered_and_execute() {
    assert!(builtin_names().contains(&"sqrt"));
    assert!(builtin_names().contains(&"pow"));
    let module = make_module(
        vec![load_name(0, "sqrt"), load_integer(1, 81), call(2, 0, &[1])],
        Some(ValueId(2)),
    );
    let mut vm = Vm::new(module).unwrap();
    assert_eq!(vm.run_main().unwrap(), Value::Float(9.0));
}

#[test]
fn expanded_collection_builtins_are_registered_and_execute() {
    assert!(builtin_names().contains(&"sum"));
    assert!(builtin_names().contains(&"reverse"));
    let module = make_module(
        vec![
            load_name(0, "sum"),
            load_integer(1, 4),
            load_integer(2, 5),
            BytecodeInstruction {
                destination: Some(ValueId(3)),
                ty: IrType::Unknown,
                operation: BytecodeOp::BuildArray(vec![ValueId(1), ValueId(2)]),
            },
            call(4, 0, &[3]),
        ],
        Some(ValueId(4)),
    );
    let mut vm = Vm::new(module).unwrap();
    assert_eq!(vm.run_main().unwrap(), Value::Integer(9));
}
