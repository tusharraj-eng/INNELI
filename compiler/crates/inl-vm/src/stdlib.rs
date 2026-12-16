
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
