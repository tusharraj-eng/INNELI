use crate::{BytecodeModule, BytecodeOp, BytecodeTerminator};
use std::fmt::Write;

pub fn disassemble(module: &BytecodeModule) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "; INNELI bytecode v{} — module {}",
        module.version, module.name
    );
    for global in &module.globals {
        let _ = writeln!(
            out,
            ".global {}: {:?}{}{}",
            global.name,
            global.ty,
            if global.mutable { " mut" } else { "" },
            global
                .initializer
                .as_ref()
                .map(|v| format!(" = {v:?}"))
                .unwrap_or_default()
        );
    }
    for declaration in &module.type_declarations {
        let _ = writeln!(out, ".type {} = {}", declaration.name, declaration.kind);
    }
    for function in &module.functions {
        let params = function
            .parameters
            .iter()
            .map(|p| format!("{}: {:?}", p.name, p.ty))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            out,
            "\n.function {}({}) -> {:?}",
            function.name, params, function.return_type
        );
        let _ = writeln!(out, "  .entry bb{}", function.entry.0);
        for block in &function.blocks {
            let _ = writeln!(out, "bb{} ({}):", block.id.0, block.name);
            for instruction in &block.instructions {
                let dst = instruction
                    .destination
                    .map(|v| format!("%{} = ", v.0))
                    .unwrap_or_default();
                let _ = writeln!(
                    out,
                    "  {}{:?} : {:?}",
                    dst,
                    display_op(&instruction.operation),
                    instruction.ty
                );
            }
            let _ = writeln!(out, "  {:?}", display_terminator(&block.terminator));
        }
        let _ = writeln!(out, ".end");
    }
    out
}
fn display_op(op: &BytecodeOp) -> String {
    match op {
        BytecodeOp::LoadConstant(v) => format!("LOAD_CONST {v:?}"),
        BytecodeOp::LoadName(n) => format!("LOAD_NAME ${n}"),
        BytecodeOp::StoreName { name, value } => format!("STORE_NAME ${name}, %{}", value.0),
        BytecodeOp::Unary { op, operand } => format!("UNARY_{op:?} %{}", operand.0),
        BytecodeOp::Binary { op, left, right } => {
            format!("BINARY_{op:?} %{}, %{}", left.0, right.0)
        }
        BytecodeOp::Call { callee, arguments } => format!(
            "CALL %{} ({})",
            callee.0,
            arguments
                .iter()
                .map(|v| format!("%{}", v.0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        BytecodeOp::GetMember { object, name } => format!("GET_MEMBER %{}, {name}", object.0),
        BytecodeOp::GetIndex { object, index } => format!("GET_INDEX %{}, %{}", object.0, index.0),
        BytecodeOp::BuildArray(v) => format!("BUILD_ARRAY {}", values(v)),
        BytecodeOp::BuildTuple(v) => format!("BUILD_TUPLE {}", values(v)),
        BytecodeOp::BuildStruct { name, fields } => format!(
            "BUILD_STRUCT {name} {{{}}}",
            fields
                .iter()
                .map(|(n, v)| format!(" {n}=%{}", v.0))
                .collect::<Vec<_>>()
                .join(",")
        ),
        BytecodeOp::Cast { value, target } => format!("CAST %{} TO {target:?}", value.0),
        BytecodeOp::Propagate(v) => format!("PROPAGATE %{}", v.0),
        BytecodeOp::Assign { name, op, value } => format!("ASSIGN_{op:?} ${name}, %{}", value.0),
    }
}
fn values(v: &[inl_ir::ValueId]) -> String {
    format!(
        "[{}]",
        v.iter()
            .map(|x| format!("%{}", x.0))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
fn display_terminator(t: &BytecodeTerminator) -> String {
    match t {
        BytecodeTerminator::Jump(b) => format!("JUMP bb{}", b.0),
        BytecodeTerminator::JumpIf {
            condition,
            then_block,
            else_block,
        } => format!(
            "JUMP_IF %{} bb{} bb{}",
            condition.0, then_block.0, else_block.0
        ),
        BytecodeTerminator::Return(v) => v
            .map(|x| format!("RETURN %{}", x.0))
            .unwrap_or_else(|| "RETURN_VOID".into()),
        BytecodeTerminator::Throw(v) => format!("THROW %{}", v.0),
        BytecodeTerminator::Trap => "TRAP".into(),
    }
}
