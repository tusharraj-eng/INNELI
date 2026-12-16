use crate::ir::*;
use std::fmt::Write;

pub fn format_module(module: &IrModule) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "module {}", module.name);
    for ty in &module.type_declarations {
        let _ = writeln!(out, "type {} = {}", ty.name, ty.kind);
    }
    for global in &module.globals {
        let _ = writeln!(
            out,
            "global {}: {}{}{}",
            global.name,
            display_type(&global.ty),
            if global.mutable { " mut" } else { "" },
            global
                .initializer
                .as_ref()
                .map(|v| format!(" = {}", display_constant(v)))
                .unwrap_or_default()
        );
    }
    for function in &module.functions {
        let params = function
            .parameters
            .iter()
            .map(|p| format!("{}: {}", p.name, display_type(&p.ty)))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            out,
            "\nfunc @{}({}) -> {} {{",
            function.name,
            params,
            display_type(&function.return_type)
        );
        for block in &function.blocks {
            let _ = writeln!(out, "{}:", block.name);
            for inst in &block.instructions {
                let lhs = inst
                    .result
                    .map(|v| format!("%{} = ", v.0))
                    .unwrap_or_default();
                let _ = writeln!(out, "  {}{}", lhs, display_instruction(&inst.kind));
            }
            if let Some(term) = &block.terminator {
                let _ = writeln!(out, "  {}", display_terminator(term));
            }
        }
        let _ = writeln!(out, "}}");
    }
    out
}
fn display_type(t: &IrType) -> String {
    match t {
        IrType::Unknown => "?".into(),
        IrType::Void => "void".into(),
        IrType::Bool => "bool".into(),
        IrType::I64 => "i64".into(),
        IrType::F64 => "f64".into(),
        IrType::String => "string".into(),
        IrType::Char => "char".into(),
        IrType::Named(n) => n.clone(),
        IrType::Array(v) => format!("[{}]", display_type(v)),
        IrType::Tuple(v) => format!(
            "({})",
            v.iter().map(display_type).collect::<Vec<_>>().join(", ")
        ),
        IrType::Function {
            parameters,
            return_type,
        } => format!(
            "fn({}) -> {}",
            parameters
                .iter()
                .map(display_type)
                .collect::<Vec<_>>()
                .join(", "),
            display_type(return_type)
        ),
    }
}
fn display_constant(c: &Constant) -> String {
    match c {
        Constant::Integer(v) | Constant::Float(v) => v.clone(),
        Constant::String(v) => format!("\"{}\"", v),
        Constant::Character(v) => format!("'{}'", v),
        Constant::Boolean(v) => v.to_string(),
        Constant::Null => "null".into(),
    }
}
fn display_instruction(i: &InstructionKind) -> String {
    match i {
        InstructionKind::Constant(c) => format!("const {}", display_constant(c)),
        InstructionKind::Load { name } => format!("load ${name}"),
        InstructionKind::Store { name, value } => format!("store ${name}, %{}", value.0),
        InstructionKind::Unary { op, operand } => format!("{:?} %{}", op, operand.0),
        InstructionKind::Binary { op, left, right } => {
            format!("{:?} %{}, %{}", op, left.0, right.0)
        }
        InstructionKind::Call { callee, arguments } => format!(
            "call %{}({})",
            callee.0,
            arguments
                .iter()
                .map(|v| format!("%{}", v.0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        InstructionKind::Member { object, name } => format!("member %{}, {name}", object.0),
        InstructionKind::Index { object, index } => format!("index %{}, %{}", object.0, index.0),
        InstructionKind::MakeArray(v) => format!(
            "array [{}]",
            v.iter()
                .map(|x| format!("%{}", x.0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        InstructionKind::MakeTuple(v) => format!(
            "tuple ({})",
            v.iter()
                .map(|x| format!("%{}", x.0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        InstructionKind::MakeStruct { name, fields } => format!(
            "struct {name} {{ {} }}",
            fields
                .iter()
                .map(|(n, v)| format!("{n}: %{}", v.0))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        InstructionKind::Cast { value, target } => {
            format!("cast %{} to {}", value.0, display_type(target))
        }
        InstructionKind::Propagate(v) => format!("propagate %{}", v.0),
        InstructionKind::Assign { name, op, value } => {
            format!("assign.{:?} ${name}, %{}", op, value.0)
        }
    }
}
fn display_terminator(t: &Terminator) -> String {
    match t {
        Terminator::Branch(b) => format!("br bb{}", b.0),
        Terminator::ConditionalBranch {
            condition,
            then_block,
            else_block,
        } => format!(
            "br_if %{}, bb{}, bb{}",
            condition.0, then_block.0, else_block.0
        ),
        Terminator::Return(v) => v
            .map(|x| format!("ret %{}", x.0))
            .unwrap_or_else(|| "ret void".into()),
        Terminator::Throw(v) => format!("throw %{}", v.0),
        Terminator::Unreachable => "unreachable".into(),
    }
}
