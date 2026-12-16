use std::collections::{BTreeMap, HashMap};

use inl_bytecode::{BytecodeModule, BytecodeOp, BytecodeTerminator, verify_bytecode};
use inl_ir::{AssignOp, BinaryOp, Constant, IrType, UnaryOp, ValueId};

use crate::{Value, VmError, VmErrorKind};

#[derive(Debug, Clone)]
pub struct VmConfig {
    pub max_steps: u64,
    pub max_call_depth: usize,
}
impl Default for VmConfig {
    fn default() -> Self {
        Self {
            max_steps: 1_000_000,
            max_call_depth: 256,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Vm {
    module: BytecodeModule,
    config: VmConfig,
    globals: HashMap<String, Value>,
    steps: u64,
    output: Vec<String>,
}

impl Vm {
    pub fn new(module: BytecodeModule) -> Result<Self, VmError> {
        Self::with_config(module, VmConfig::default())
    }

    pub fn with_config(module: BytecodeModule, config: VmConfig) -> Result<Self, VmError> {
        verify_bytecode(&module).map_err(|errors| {
            VmError::new(
                VmErrorKind::InvalidInstruction,
                errors
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("; "),
            )
        })?;
        let mut globals = HashMap::new();
        for global in &module.globals {
            let value = match &global.initializer {
                Some(c) => constant_value(c)?,
                None => Value::Null,
            };
            globals.insert(global.name.clone(), value);
        }
        Ok(Self {
            module,
            config,
            globals,
            steps: 0,
            output: Vec::new(),
        })
    }

    pub fn run(&mut self, function_name: &str, arguments: Vec<Value>) -> Result<Value, VmError> {
        self.steps = 0;
        self.output.clear();
        self.call_function(function_name, arguments, 0)
    }

    pub fn run_main(&mut self) -> Result<Value, VmError> {
        self.run("main", Vec::new())
    }
    pub fn output(&self) -> &[String] {
        &self.output
    }
    pub fn steps_executed(&self) -> u64 {
        self.steps
    }

    fn call_function(
        &mut self,
        name: &str,
        arguments: Vec<Value>,
        depth: usize,
    ) -> Result<Value, VmError> {
        if depth >= self.config.max_call_depth {
            return Err(VmError::new(
                VmErrorKind::CallDepthExceeded,
                "maximum call depth exceeded",
            ));
        }
        let function = self
            .module
            .functions
            .iter()
            .find(|f| f.name == name)
            .cloned()
            .ok_or_else(|| {
                VmError::new(
                    VmErrorKind::FunctionNotFound,
                    format!("function '{name}' was not found"),
                )
            })?;
        if arguments.len() != function.parameters.len() {
            return Err(VmError::new(
                VmErrorKind::ArityMismatch,
                format!(
                    "function '{}' expects {} argument(s), received {}",
                    name,
                    function.parameters.len(),
                    arguments.len()
                ),
            ));
        }
        let mut locals = HashMap::new();
        for (parameter, value) in function.parameters.iter().zip(arguments) {
            locals.insert(parameter.name.clone(), value);
        }
        let mut values = HashMap::<ValueId, Value>::new();
        let mut current = function.entry;
        loop {
            self.tick()?;
            let block = function
                .blocks
                .iter()
                .find(|b| b.id == current)
                .ok_or_else(|| {
                    VmError::new(
                        VmErrorKind::InvalidControlFlow,
                        format!("block bb{} does not exist", current.0),
                    )
                })?;
            for instruction in &block.instructions {
                self.tick()?;
                let result = self.execute_operation(
                    &instruction.operation,
                    &mut values,
                    &mut locals,
                    depth,
                )?;
                if let Some(destination) = instruction.destination {
                    values.insert(destination, result);
                }
            }
            match &block.terminator {
                BytecodeTerminator::Jump(target) => current = *target,
                BytecodeTerminator::JumpIf {
                    condition,
                    then_block,
                    else_block,
                } => {
                    current = if truthy(get_value(&values, *condition)?)? {
                        *then_block
                    } else {
                        *else_block
                    };
                }
                BytecodeTerminator::Return(value) => {
                    return value
                        .map(|id| get_value(&values, id).cloned())
                        .transpose()
                        .map(|v| v.unwrap_or(Value::Null));
                }
                BytecodeTerminator::Throw(value) => {
                    let thrown = get_value(&values, *value)?;
                    return Err(VmError::new(
                        VmErrorKind::Runtime,
                        format!("uncaught exception: {}", thrown.display_string()),
                    ));
                }
                BytecodeTerminator::Trap => {
                    return Err(VmError::new(
                        VmErrorKind::InvalidControlFlow,
                        "execution reached a trap terminator",
                    ));
                }
            }
        }
    }

    fn execute_operation(
        &mut self,
        op: &BytecodeOp,
        values: &mut HashMap<ValueId, Value>,
        locals: &mut HashMap<String, Value>,
        depth: usize,
    ) -> Result<Value, VmError> {
        match op {
            BytecodeOp::LoadConstant(c) => constant_value(c),
            BytecodeOp::LoadName(name) => {
                if let Some(v) = locals.get(name) {
                    return Ok(v.clone());
                }
                if let Some(v) = self.globals.get(name) {
                    return Ok(v.clone());
                }
                if self.module.functions.iter().any(|f| f.name == *name)
                    || matches!(name.as_str(), "print" | "len")
                {
                    return Ok(Value::Function(name.clone()));
                }
                Err(VmError::new(
                    VmErrorKind::UndefinedName,
                    format!("name '{name}' is not defined"),
                ))
            }
            BytecodeOp::StoreName { name, value } => {
                let v = get_value(values, *value)?.clone();
                locals.insert(name.clone(), v.clone());
                Ok(v)
            }
            BytecodeOp::Unary { op, operand } => unary(*op, get_value(values, *operand)?),
            BytecodeOp::Binary { op, left, right } => {
                binary(*op, get_value(values, *left)?, get_value(values, *right)?)
            }
            BytecodeOp::Call { callee, arguments } => {
                let callable = get_value(values, *callee)?.clone();
                let args = arguments
                    .iter()
                    .map(|id| get_value(values, *id).cloned())
                    .collect::<Result<Vec<_>, _>>()?;
                match callable {
                    Value::Function(name) if name == "print" => {
                        self.output.push(
                            args.iter()
                                .map(Value::display_string)
                                .collect::<Vec<_>>()
                                .join(" "),
                        );
                        Ok(Value::Null)
                    }
                    Value::Function(name) if name == "len" => {
                        if args.len() != 1 {
                            return Err(VmError::new(
                                VmErrorKind::ArityMismatch,
                                "len expects exactly one argument",
                            ));
                        }
                        let n = match &args[0] {
                            Value::String(s) => s.chars().count(),
                            Value::Array(a) => a.len(),
                            Value::Tuple(t) => t.len(),
                            _ => return Err(type_error("len expects a string, array, or tuple")),
                        };
                        Ok(Value::Integer(n as i64))
                    }
                    Value::Function(name) => self
                        .call_function(&name, args, depth + 1)
                        .map_err(|error| error.with_frame(name.clone())),
                    other => Err(type_error(format!("{} is not callable", other.type_name()))),
                }
            }
            BytecodeOp::GetMember { object, name } => match get_value(values, *object)? {
                Value::Struct { fields, .. } => fields.get(name).cloned().ok_or_else(|| {
                    VmError::new(
                        VmErrorKind::MissingMember,
                        format!("member '{name}' does not exist"),
                    )
                }),
                Value::String(s) if name == "length" => {
                    Ok(Value::Integer(s.chars().count() as i64))
                }
                other => Err(type_error(format!(
                    "cannot access member '{name}' on {}",
                    other.type_name()
                ))),
            },
            BytecodeOp::GetIndex { object, index } => {
                let idx = as_index(get_value(values, *index)?)?;
                match get_value(values, *object)? {
                    Value::Array(items) | Value::Tuple(items) => {
                        items.get(idx).cloned().ok_or_else(|| {
                            VmError::new(
                                VmErrorKind::IndexOutOfBounds,
                                format!("index {idx} is out of bounds"),
                            )
                        })
                    }
                    Value::String(s) => s.chars().nth(idx).map(Value::Character).ok_or_else(|| {
                        VmError::new(
                            VmErrorKind::IndexOutOfBounds,
                            format!("string index {idx} is out of bounds"),
                        )
                    }),
                    other => Err(type_error(format!("cannot index {}", other.type_name()))),
                }
            }
            BytecodeOp::BuildArray(ids) => Ok(Value::Array(
                ids.iter()
                    .map(|id| get_value(values, *id).cloned())
                    .collect::<Result<Vec<_>, _>>()?,
            )),
            BytecodeOp::BuildTuple(ids) => Ok(Value::Tuple(
                ids.iter()
                    .map(|id| get_value(values, *id).cloned())
                    .collect::<Result<Vec<_>, _>>()?,
            )),
            BytecodeOp::BuildStruct { name, fields } => {
                let mut result = BTreeMap::new();
                for (field, id) in fields {
                    result.insert(field.clone(), get_value(values, *id)?.clone());
                }
                Ok(Value::Struct {
                    name: name.clone(),
                    fields: result,
                })
            }
            BytecodeOp::Cast { value, target } => cast(get_value(values, *value)?.clone(), target),
            BytecodeOp::Propagate(value) => Ok(get_value(values, *value)?.clone()),
            BytecodeOp::Assign { name, op, value } => {
                let rhs = get_value(values, *value)?.clone();
                let old = locals
                    .get(name)
                    .or_else(|| self.globals.get(name))
                    .cloned()
                    .ok_or_else(|| {
                        VmError::new(
                            VmErrorKind::UndefinedName,
                            format!("cannot assign undefined name '{name}'"),
                        )
                    })?;
                let updated = if *op == AssignOp::Assign {
                    rhs
                } else {
                    binary(assign_to_binary(*op), &old, &rhs)?
                };
                if locals.contains_key(name) {
                    locals.insert(name.clone(), updated.clone());
                } else {
                    self.globals.insert(name.clone(), updated.clone());
                }
                Ok(updated)
            }
        }
    }

    fn tick(&mut self) -> Result<(), VmError> {
        self.steps = self.steps.saturating_add(1);
        if self.steps > self.config.max_steps {
            Err(VmError::new(
                VmErrorKind::StepLimitExceeded,
                "instruction step limit exceeded",
            ))
        } else {
            Ok(())
        }
    }
}

fn get_value(values: &HashMap<ValueId, Value>, id: ValueId) -> Result<&Value, VmError> {
    values.get(&id).ok_or_else(|| {
        VmError::new(
            VmErrorKind::UndefinedValue,
            format!("runtime value %{} is unavailable", id.0),
        )
    })
}
fn constant_value(c: &Constant) -> Result<Value, VmError> {
    match c {
        Constant::Integer(s) => parse_integer(s).map(Value::Integer).ok_or_else(|| {
            VmError::new(
                VmErrorKind::ParseConstant,
                format!("invalid integer constant '{s}'"),
            )
        }),
        Constant::Float(s) => s
            .replace('_', "")
            .parse::<f64>()
            .map(Value::Float)
            .map_err(|_| {
                VmError::new(
                    VmErrorKind::ParseConstant,
                    format!("invalid float constant '{s}'"),
                )
            }),
        Constant::String(s) => Ok(Value::String(s.clone())),
        Constant::Character(s) => {
            let mut chars = s.chars();
            let first = chars.next().ok_or_else(|| {
                VmError::new(VmErrorKind::ParseConstant, "empty character constant")
            })?;
            if chars.next().is_some() {
                Err(VmError::new(
                    VmErrorKind::ParseConstant,
                    "character constant contains more than one scalar",
                ))
            } else {
                Ok(Value::Character(first))
            }
        }
        Constant::Boolean(v) => Ok(Value::Bool(*v)),
        Constant::Null => Ok(Value::Null),
    }
}
fn parse_integer(s: &str) -> Option<i64> {
    let clean = s.replace('_', "");
    if let Some(v) = clean.strip_prefix("0x") {
        i64::from_str_radix(v, 16).ok()
    } else if let Some(v) = clean.strip_prefix("0b") {
        i64::from_str_radix(v, 2).ok()
    } else if let Some(v) = clean.strip_prefix("0o") {
        i64::from_str_radix(v, 8).ok()
    } else {
        clean.parse().ok()
    }
}
fn truthy(v: &Value) -> Result<bool, VmError> {
    match v {
        Value::Bool(b) => Ok(*b),
        _ => Err(type_error(format!(
            "condition must be bool, found {}",
            v.type_name()
        ))),
    }
}
fn as_index(v: &Value) -> Result<usize, VmError> {
    match v {
        Value::Integer(i) if *i >= 0 => Ok(*i as usize),
        Value::Integer(_) => Err(type_error("index cannot be negative")),
        _ => Err(type_error("index must be an integer")),
    }
}
fn type_error(message: impl Into<String>) -> VmError {
    VmError::new(VmErrorKind::TypeError, message)
}
fn unary(op: UnaryOp, v: &Value) -> Result<Value, VmError> {
    match (op, v) {
        (UnaryOp::Positive, Value::Integer(_)) => Ok(v.clone()),
        (UnaryOp::Positive, Value::Float(_)) => Ok(v.clone()),
        (UnaryOp::Negative, Value::Integer(i)) => i
            .checked_neg()
            .map(Value::Integer)
            .ok_or_else(|| type_error("integer negation overflow")),
        (UnaryOp::Negative, Value::Float(f)) => Ok(Value::Float(-f)),
        (UnaryOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
        (UnaryOp::BitwiseNot, Value::Integer(i)) => Ok(Value::Integer(!i)),
        _ => Err(type_error(format!(
            "invalid unary operation on {}",
            v.type_name()
        ))),
    }
}
fn binary(op: BinaryOp, a: &Value, b: &Value) -> Result<Value, VmError> {
    use BinaryOp::*;
    if matches!(op, Equal | NotEqual) {
        let equal = a == b;
        return Ok(Value::Bool(if op == Equal { equal } else { !equal }));
    }
    if let (Value::String(x), Value::String(y)) = (a, b)
        && op == Add
    {
        return Ok(Value::String(format!("{x}{y}")));
    }
    if let (Value::Integer(x), Value::Integer(y)) = (a, b) {
        let v = match op {
            Add => Value::Integer(
                x.checked_add(*y)
                    .ok_or_else(|| type_error("integer addition overflow"))?,
            ),
            Subtract => Value::Integer(
                x.checked_sub(*y)
                    .ok_or_else(|| type_error("integer subtraction overflow"))?,
            ),
            Multiply => Value::Integer(
                x.checked_mul(*y)
                    .ok_or_else(|| type_error("integer multiplication overflow"))?,
            ),
            Divide => {
                if *y == 0 {
                    return Err(VmError::new(
                        VmErrorKind::DivisionByZero,
                        "division by zero",
                    ));
                }
                Value::Integer(
                    x.checked_div(*y)
                        .ok_or_else(|| type_error("integer division overflow"))?,
                )
            }
            Remainder => {
                if *y == 0 {
                    return Err(VmError::new(
                        VmErrorKind::DivisionByZero,
                        "remainder by zero",
                    ));
                }
                Value::Integer(
                    x.checked_rem(*y)
                        .ok_or_else(|| type_error("integer remainder overflow"))?,
                )
            }
            Less => Value::Bool(x < y),
            Greater => Value::Bool(x > y),
            LessEqual => Value::Bool(x <= y),
            GreaterEqual => Value::Bool(x >= y),
            BitwiseAnd => Value::Integer(x & y),
            BitwiseOr => Value::Integer(x | y),
            BitwiseXor => Value::Integer(x ^ y),
            ShiftLeft => Value::Integer(
                x.checked_shl(*y as u32)
                    .ok_or_else(|| type_error("invalid left shift"))?,
            ),
            ShiftRight => Value::Integer(
                x.checked_shr(*y as u32)
                    .ok_or_else(|| type_error("invalid right shift"))?,
            ),
            Range => Value::Range {
                start: *x,
                end: *y,
                inclusive: false,
            },
            RangeInclusive => Value::Range {
                start: *x,
                end: *y,
                inclusive: true,
            },
            And | Or => return Err(type_error("logical operators require bool operands")),
            Equal | NotEqual => unreachable!(),
        };
        return Ok(v);
    }
    if let (Value::Float(x), Value::Float(y)) = (a, b) {
        return Ok(match op {
            Add => Value::Float(x + y),
            Subtract => Value::Float(x - y),
            Multiply => Value::Float(x * y),
            Divide => {
                if *y == 0.0 {
                    return Err(VmError::new(
                        VmErrorKind::DivisionByZero,
                        "division by zero",
                    ));
                }
                Value::Float(x / y)
            }
            Remainder => Value::Float(x % y),
            Less => Value::Bool(x < y),
            Greater => Value::Bool(x > y),
            LessEqual => Value::Bool(x <= y),
            GreaterEqual => Value::Bool(x >= y),
            _ => return Err(type_error("unsupported floating-point operation")),
        });
    }
    if let (Value::Bool(x), Value::Bool(y)) = (a, b) {
        return match op {
            And => Ok(Value::Bool(*x && *y)),
            Or => Ok(Value::Bool(*x || *y)),
            _ => Err(type_error("unsupported boolean operation")),
        };
    }
    Err(type_error(format!(
        "operator {op:?} is not supported for {} and {}",
        a.type_name(),
        b.type_name()
    )))
}
fn assign_to_binary(op: AssignOp) -> BinaryOp {
    match op {
        AssignOp::Assign => BinaryOp::Add,
        AssignOp::Add => BinaryOp::Add,
        AssignOp::Subtract => BinaryOp::Subtract,
        AssignOp::Multiply => BinaryOp::Multiply,
        AssignOp::Divide => BinaryOp::Divide,
        AssignOp::Remainder => BinaryOp::Remainder,
    }
}
fn cast(value: Value, target: &IrType) -> Result<Value, VmError> {
    match target {
        IrType::I64 => match value {
            Value::Integer(_) => Ok(value),
            Value::Float(f) if f.is_finite() && f >= i64::MIN as f64 && f <= i64::MAX as f64 => {
                Ok(Value::Integer(f as i64))
            }
            Value::String(s) => s
                .parse()
                .map(Value::Integer)
                .map_err(|_| type_error("cannot cast string to i64")),
            _ => Err(type_error("unsupported cast to i64")),
        },
        IrType::F64 => match value {
            Value::Float(_) => Ok(value),
            Value::Integer(i) => Ok(Value::Float(i as f64)),
            Value::String(s) => s
                .parse()
                .map(Value::Float)
                .map_err(|_| type_error("cannot cast string to f64")),
            _ => Err(type_error("unsupported cast to f64")),
        },
        IrType::String => Ok(Value::String(value.display_string())),
        IrType::Bool => match value {
            Value::Bool(_) => Ok(value),
            _ => Err(type_error("only bool can be cast to bool")),
        },
        IrType::Char => match value {
            Value::Character(_) => Ok(value),
            _ => Err(type_error("unsupported cast to char")),
        },
        _ => Ok(value),
    }
}
