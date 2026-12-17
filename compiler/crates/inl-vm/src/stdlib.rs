use crate::{Value, VmError, VmErrorKind, io::RuntimeIo};

const BUILTINS: &[&str] = &[
    "print",
    "println",
    "input",
    "len",
    "type_of",
    "to_string",
    "abs",
    "min",
    "max",
    "is_empty",
    "contains",
    "push",
    "pop",
    "first",
    "last",
    "upper",
    "lower",
    "trim",
    "split",
    "join",
    "sqrt",
    "floor",
    "ceil",
    "round",
    "pow",
    "sum",
    "reverse",
    "sort",
];

pub(crate) fn is_builtin(name: &str) -> bool {
    BUILTINS.contains(&name)
}

pub(crate) fn invoke(name: &str, args: Vec<Value>, io: &mut RuntimeIo) -> Result<Value, VmError> {
    match name {
        "print" | "println" => {
            io.write_line(
                args.iter()
                    .map(Value::display_string)
                    .collect::<Vec<_>>()
                    .join(" "),
            );
            Ok(Value::Null)
        }
        "input" => {
            arity_range(name, &args, 0, 1)?;
            if let Some(prompt) = args.first() {
                io.write_line(prompt.display_string());
            }
            io.read_line().map(Value::String).ok_or_else(|| {
                err(
                    VmErrorKind::InputExhausted,
                    "input buffer is empty; provide input through Vm::provide_input",
                )
            })
        }
        "len" => {
            arity(name, &args, 1)?;
            let n = match &args[0] {
                Value::String(s) => s.chars().count(),
                Value::Array(v) | Value::Tuple(v) => v.len(),
                other => {
                    return Err(type_error(format!(
                        "len does not support {}",
                        other.type_name()
                    )));
                }
            };
            Ok(Value::Integer(n as i64))
        }
        "type_of" => {
            arity(name, &args, 1)?;
            Ok(Value::String(args[0].type_name().into()))
        }
        "to_string" => {
            arity(name, &args, 1)?;
            Ok(Value::String(args[0].display_string()))
        }
        "abs" => {
            arity(name, &args, 1)?;
            match &args[0] {
                Value::Integer(v) => v
                    .checked_abs()
                    .map(Value::Integer)
                    .ok_or_else(|| type_error("abs overflow for minimum i64 value")),
                Value::Float(v) => Ok(Value::Float(v.abs())),
                other => Err(type_error(format!(
                    "abs expects a number, found {}",
                    other.type_name()
                ))),
            }
        }
        "min" | "max" => {
            arity(name, &args, 2)?;
            match (&args[0], &args[1]) {
                (Value::Integer(a), Value::Integer(b)) => {
                    Ok(Value::Integer(if (name == "min") == (a <= b) {
                        *a
                    } else {
                        *b
                    }))
                }
                (Value::Float(a), Value::Float(b)) => {
                    Ok(Value::Float(if (name == "min") == (a <= b) {
                        *a
                    } else {
                        *b
                    }))
                }
                _ => Err(type_error(format!(
                    "{name} expects two numbers of the same type"
                ))),
            }
        }
        "is_empty" => {
            arity(name, &args, 1)?;
            let empty = match &args[0] {
                Value::String(s) => s.is_empty(),
                Value::Array(v) | Value::Tuple(v) => v.is_empty(),
                other => {
                    return Err(type_error(format!(
                        "is_empty does not support {}",
                        other.type_name()
                    )));
                }
            };
            Ok(Value::Bool(empty))
        }
        "contains" => {
            arity(name, &args, 2)?;
            let found = match (&args[0], &args[1]) {
                (Value::String(s), Value::String(needle)) => s.contains(needle),
                (Value::Array(v), needle) | (Value::Tuple(v), needle) => v.contains(needle),
                (other, _) => {
                    return Err(type_error(format!(
                        "contains does not support {}",
                        other.type_name()
                    )));
                }
            };
            Ok(Value::Bool(found))
        }
        "push" => {
            arity(name, &args, 2)?;
            match &args[0] {
                Value::Array(items) => {
                    let mut result = items.clone();
                    result.push(args[1].clone());
                    Ok(Value::Array(result))
                }
                other => Err(type_error(format!(
                    "push expects an array, found {}",
                    other.type_name()
                ))),
            }
        }
        "pop" => {
            arity(name, &args, 1)?;
            match &args[0] {
                Value::Array(items) => Ok(items.last().cloned().unwrap_or(Value::Null)),
                Value::Tuple(items) => Ok(items.last().cloned().unwrap_or(Value::Null)),
                other => Err(type_error(format!(
                    "pop expects an array or tuple, found {}",
                    other.type_name()
                ))),
            }
        }
        "first" | "last" => {
            arity(name, &args, 1)?;
            match &args[0] {
                Value::Array(items) | Value::Tuple(items) => {
                    let item = if name == "first" {
                        items.first()
                    } else {
                        items.last()
                    };
                    Ok(item.cloned().unwrap_or(Value::Null))
                }
                Value::String(s) => {
                    let ch = if name == "first" {
                        s.chars().next()
                    } else {
                        s.chars().next_back()
                    };
                    Ok(ch.map(Value::Character).unwrap_or(Value::Null))
                }
                other => Err(type_error(format!(
                    "{name} does not support {}",
                    other.type_name()
                ))),
            }
        }
        "upper" | "lower" | "trim" => {
            arity(name, &args, 1)?;
            let text = match &args[0] {
                Value::String(s) => s,
                other => {
                    return Err(type_error(format!(
                        "{name} expects a string, found {}",
                        other.type_name()
                    )));
                }
            };
            let result = match name {
                "upper" => text.to_uppercase(),
                "lower" => text.to_lowercase(),
                _ => text.trim().to_owned(),
            };
            Ok(Value::String(result))
        }
        "split" => {
            arity(name, &args, 2)?;
            let text = expect_string(&args[0], "split")?;
            let delimiter = expect_string(&args[1], "split")?;
            if delimiter.is_empty() {
                return Err(type_error("split delimiter cannot be empty"));
            }
            Ok(Value::Array(
                text.split(delimiter)
                    .map(|part| Value::String(part.to_owned()))
                    .collect(),
            ))
        }
        "join" => {
            arity(name, &args, 2)?;
            let items = match &args[0] {
                Value::Array(items) | Value::Tuple(items) => items,
                other => {
                    return Err(type_error(format!(
                        "join expects an array or tuple, found {}",
                        other.type_name()
                    )));
                }
            };
            let delimiter = expect_string(&args[1], "join")?;
            Ok(Value::String(
                items
                    .iter()
                    .map(Value::display_string)
                    .collect::<Vec<_>>()
                    .join(delimiter),
            ))
        }
        "sqrt" | "floor" | "ceil" | "round" => {
            arity(name, &args, 1)?;
            let number = match &args[0] {
                Value::Integer(value) => *value as f64,
                Value::Float(value) => *value,
                other => {
                    return Err(type_error(format!(
                        "{name} expects a number, found {}",
                        other.type_name()
                    )));
                }
            };
            if name == "sqrt" && number < 0.0 {
                return Err(type_error("sqrt expects a non-negative number"));
            }
            let result = match name {
                "sqrt" => number.sqrt(),
                "floor" => number.floor(),
                "ceil" => number.ceil(),
                _ => number.round(),
            };
            if matches!(&args[0], Value::Integer(_)) && name != "sqrt" {
                Ok(Value::Integer(result as i64))
            } else {
                Ok(Value::Float(result))
            }
        }
        "pow" => {
            arity(name, &args, 2)?;
            match (&args[0], &args[1]) {
                (Value::Integer(base), Value::Integer(exp))
                    if *exp >= 0 && *exp <= u32::MAX as i64 =>
                {
                    base.checked_pow(*exp as u32)
                        .map(Value::Integer)
                        .ok_or_else(|| type_error("pow integer overflow"))
                }
                (Value::Integer(base), Value::Integer(exp)) => {
                    Ok(Value::Float((*base as f64).powf(*exp as f64)))
                }
                (Value::Float(base), Value::Float(exp)) => Ok(Value::Float(base.powf(*exp))),
                (Value::Integer(base), Value::Float(exp)) => {
                    Ok(Value::Float((*base as f64).powf(*exp)))
                }
                (Value::Float(base), Value::Integer(exp)) => {
                    Ok(Value::Float(base.powf(*exp as f64)))
                }
                _ => Err(type_error("pow expects two numeric arguments")),
            }
        }
        "sum" => {
            arity(name, &args, 1)?;
            let items = match &args[0] {
                Value::Array(items) | Value::Tuple(items) => items,
                other => {
                    return Err(type_error(format!(
                        "sum expects an array or tuple, found {}",
                        other.type_name()
                    )));
                }
            };
            let mut integer_total = 0_i64;
            let mut float_total = 0.0_f64;
            let mut has_float = false;
            for item in items {
                match item {
                    Value::Integer(value) => {
                        integer_total = integer_total
                            .checked_add(*value)
                            .ok_or_else(|| type_error("sum integer overflow"))?;
                        float_total += *value as f64;
                    }
                    Value::Float(value) => {
                        has_float = true;
                        float_total += value;
                    }
                    other => {
                        return Err(type_error(format!(
                            "sum does not support {} elements",
                            other.type_name()
                        )));
                    }
                }
            }
            if has_float {
                Ok(Value::Float(float_total))
            } else {
                Ok(Value::Integer(integer_total))
            }
        }
        "reverse" => {
            arity(name, &args, 1)?;
            match &args[0] {
                Value::Array(items) => Ok(Value::Array(items.iter().rev().cloned().collect())),
                Value::Tuple(items) => Ok(Value::Tuple(items.iter().rev().cloned().collect())),
                Value::String(text) => Ok(Value::String(text.chars().rev().collect())),
                other => Err(type_error(format!(
                    "reverse does not support {}",
                    other.type_name()
                ))),
            }
        }
        "sort" => {
            arity(name, &args, 1)?;
            match &args[0] {
                Value::Array(items)
                    if items.iter().all(|item| matches!(item, Value::Integer(_))) =>
                {
                    let mut values = items
                        .iter()
                        .map(|item| {
                            if let Value::Integer(value) = item {
                                *value
                            } else {
                                0
                            }
                        })
                        .collect::<Vec<_>>();
                    values.sort_unstable();
                    Ok(Value::Array(
                        values.into_iter().map(Value::Integer).collect(),
                    ))
                }
                Value::Array(items)
                    if items.iter().all(|item| matches!(item, Value::String(_))) =>
                {
                    let mut values = items
                        .iter()
                        .map(|item| {
                            if let Value::String(value) = item {
                                value.clone()
                            } else {
                                String::new()
                            }
                        })
                        .collect::<Vec<_>>();
                    values.sort();
                    Ok(Value::Array(
                        values.into_iter().map(Value::String).collect(),
                    ))
                }
                Value::Array(items) if items.is_empty() => Ok(Value::Array(Vec::new())),
                Value::Array(_) => Err(type_error("sort supports arrays of integers or strings")),
                other => Err(type_error(format!(
                    "sort expects an array, found {}",
                    other.type_name()
                ))),
            }
        }
        _ => Err(VmError::new(
            VmErrorKind::UndefinedName,
            format!("unknown builtin '{name}'"),
        )),
    }
}

fn expect_string<'a>(value: &'a Value, function: &str) -> Result<&'a str, VmError> {
    match value {
        Value::String(s) => Ok(s),
        other => Err(type_error(format!(
            "{function} expects strings, found {}",
            other.type_name()
        ))),
    }
}
fn arity(name: &str, args: &[Value], expected: usize) -> Result<(), VmError> {
    if args.len() == expected {
        Ok(())
    } else {
        Err(VmError::new(
            VmErrorKind::ArityMismatch,
            format!(
                "{name} expects {expected} argument(s), received {}",
                args.len()
            ),
        ))
    }
}
fn arity_range(name: &str, args: &[Value], min: usize, max: usize) -> Result<(), VmError> {
    if (min..=max).contains(&args.len()) {
        Ok(())
    } else {
        Err(VmError::new(
            VmErrorKind::ArityMismatch,
            format!(
                "{name} expects {min} to {max} argument(s), received {}",
                args.len()
            ),
        ))
    }
}
fn type_error(message: impl Into<String>) -> VmError {
    VmError::new(VmErrorKind::TypeError, message)
}
fn err(kind: VmErrorKind, message: impl Into<String>) -> VmError {
    VmError::new(kind, message)
}

/// Names exposed by the core standard library.
pub fn builtin_names() -> &'static [&'static str] {
    BUILTINS
}
