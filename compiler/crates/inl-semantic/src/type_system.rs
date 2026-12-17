use std::fmt;

use inl_parser::{TypeExpression, TypeKind};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SemanticType {
    Int,
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    Float,
    F32,
    F64,
    Bool,
    String,
    Char,
    Void,
    Unit,
    Any,
    Never,
    Null,
    Array(Box<SemanticType>),
    Tuple(Vec<SemanticType>),
    Function {
        parameters: Vec<SemanticType>,
        return_type: Box<SemanticType>,
    },
    Named(String),
    Generic {
        name: String,
        arguments: Vec<SemanticType>,
    },
    Unknown,
}

impl SemanticType {
    pub fn from_ast(ty: &TypeExpression) -> Self {
        match &ty.kind {
            TypeKind::Named(name) => Self::from_name(name),
            TypeKind::Generic { name, arguments } => Self::Generic {
                name: name.clone(),
                arguments: arguments.iter().map(Self::from_ast).collect(),
            },
            TypeKind::Array(inner) => Self::Array(Box::new(Self::from_ast(inner))),
            TypeKind::Tuple(items) => Self::Tuple(items.iter().map(Self::from_ast).collect()),
            TypeKind::Function {
                parameters,
                return_type,
            } => Self::Function {
                parameters: parameters.iter().map(Self::from_ast).collect(),
                return_type: Box::new(Self::from_ast(return_type)),
            },
        }
    }

    pub fn from_name(name: &str) -> Self {
        match name {
            "Int" => Self::Int,
            "I8" => Self::I8,
            "I16" => Self::I16,
            "I32" => Self::I32,
            "I64" => Self::I64,
            "U8" => Self::U8,
            "U16" => Self::U16,
            "U32" => Self::U32,
            "U64" => Self::U64,
            "Float" => Self::Float,
            "F32" => Self::F32,
            "F64" => Self::F64,
            "Bool" => Self::Bool,
            "String" => Self::String,
            "Char" => Self::Char,
            "Void" => Self::Void,
            "Unit" => Self::Unit,
            "Any" => Self::Any,
            "Never" => Self::Never,
            "Null" => Self::Null,
            _ => Self::Named(name.to_owned()),
        }
    }

    /// Construct the standard `Option<T>` type.
    pub fn option(inner: SemanticType) -> Self {
        Self::Generic {
            name: "Option".into(),
            arguments: vec![inner],
        }
    }
    /// Construct the standard `Result<T, E>` type.
    pub fn result(ok: SemanticType, error: SemanticType) -> Self {
        Self::Generic {
            name: "Result".into(),
            arguments: vec![ok, error],
        }
    }
    pub fn is_option(&self) -> bool {
        matches!(self, Self::Generic { name, arguments } if name == "Option" && arguments.len() == 1)
    }
    pub fn is_result(&self) -> bool {
        matches!(self, Self::Generic { name, arguments } if name == "Result" && arguments.len() == 2)
    }
    pub fn success_type(&self) -> Option<&SemanticType> {
        match self {
            Self::Generic { name, arguments } if name == "Option" && arguments.len() == 1 => {
                arguments.first()
            }
            Self::Generic { name, arguments } if name == "Result" && arguments.len() == 2 => {
                arguments.first()
            }
            _ => None,
        }
    }
    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Self::Int
                | Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
                | Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::Float
                | Self::F32
                | Self::F64
        )
    }

    pub fn is_integer(&self) -> bool {
        matches!(
            self,
            Self::Int
                | Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
                | Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
        )
    }

    pub fn compatible_with(&self, expected: &Self) -> bool {
        self == expected
            || matches!(expected, Self::Any | Self::Unknown)
            || matches!(self, Self::Never | Self::Unknown)
            || (self.is_integer() && matches!(expected, Self::Float | Self::F32 | Self::F64))
            || (matches!(self, Self::Null)
                && matches!(
                    expected,
                    Self::Named(_) | Self::Array(_) | Self::Generic { .. }
                ))
    }

    pub fn promote_numeric(left: &Self, right: &Self) -> Self {
        if !left.is_numeric() || !right.is_numeric() {
            return Self::Unknown;
        }
        if matches!(left, Self::Float | Self::F64) || matches!(right, Self::Float | Self::F64) {
            Self::Float
        } else if matches!(left, Self::F32) || matches!(right, Self::F32) {
            Self::F32
        } else {
            Self::Int
        }
    }
}

impl fmt::Display for SemanticType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Array(inner) => write!(f, "[{}]", inner),
            Self::Tuple(items) => {
                let values = items
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "({})", values)
            }
            Self::Function {
                parameters,
                return_type,
            } => {
                let values = parameters
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "func({}) -> {}", values, return_type)
            }
            Self::Generic { name, arguments } => {
                let values = arguments
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "{}<{}>", name, values)
            }
            Self::Named(name) => write!(f, "{}", name),
            other => write!(f, "{:?}", other),
        }
    }
}

/// A small generic substitution environment used by generic declarations and inference.
#[derive(Debug, Clone, Default)]
pub struct GenericEnvironment {
    bindings: std::collections::HashMap<String, SemanticType>,
}
impl GenericEnvironment {
    pub fn bind(&mut self, parameter: impl Into<String>, ty: SemanticType) -> Result<(), String> {
        let name = parameter.into();
        if let Some(existing) = self.bindings.get(&name) {
            if existing != &ty {
                return Err(format!(
                    "generic parameter {name} was already bound to {existing}, not {ty}"
                ));
            }
        } else {
            self.bindings.insert(name, ty);
        }
        Ok(())
    }
    pub fn get(&self, parameter: &str) -> Option<&SemanticType> {
        self.bindings.get(parameter)
    }
    pub fn substitute(&self, ty: &SemanticType) -> SemanticType {
        match ty {
            SemanticType::Named(n) if self.bindings.contains_key(n) => self.bindings[n].clone(),
            SemanticType::Array(t) => SemanticType::Array(Box::new(self.substitute(t))),
            SemanticType::Tuple(ts) => {
                SemanticType::Tuple(ts.iter().map(|t| self.substitute(t)).collect())
            }
            SemanticType::Generic { name, arguments } => SemanticType::Generic {
                name: name.clone(),
                arguments: arguments.iter().map(|t| self.substitute(t)).collect(),
            },
            SemanticType::Function {
                parameters,
                return_type,
            } => SemanticType::Function {
                parameters: parameters.iter().map(|t| self.substitute(t)).collect(),
                return_type: Box::new(self.substitute(return_type)),
            },
            other => other.clone(),
        }
    }
    pub fn infer(&mut self, pattern: &SemanticType, actual: &SemanticType) -> Result<(), String> {
        match pattern {
            SemanticType::Named(n)
                if n.chars().count() == 1 && n.chars().next().is_some_and(char::is_uppercase) =>
            {
                self.bind(n.clone(), actual.clone())
            }
            SemanticType::Array(p) => {
                if let SemanticType::Array(a) = actual {
                    self.infer(p, a)
                } else {
                    Err(format!("expected {pattern}, found {actual}"))
                }
            }
            SemanticType::Tuple(ps) => {
                if let SemanticType::Tuple(as_) = actual {
                    if ps.len() != as_.len() {
                        return Err(format!(
                            "tuple arity mismatch: expected {pattern}, found {actual}"
                        ));
                    }
                    for (p, a) in ps.iter().zip(as_) {
                        self.infer(p, a)?;
                    }
                    Ok(())
                } else {
                    Err(format!("expected {pattern}, found {actual}"))
                }
            }
            SemanticType::Function {
                parameters: ps,
                return_type: pr,
            } => {
                if let SemanticType::Function {
                    parameters: as_,
                    return_type: ar,
                } = actual
                {
                    if ps.len() != as_.len() {
                        return Err(format!(
                            "function arity mismatch: expected {pattern}, found {actual}"
                        ));
                    }
                    for (p, a) in ps.iter().zip(as_) {
                        self.infer(p, a)?;
                    }
                    self.infer(pr, ar)
                } else {
                    Err(format!("expected {pattern}, found {actual}"))
                }
            }
            SemanticType::Generic { name, arguments } => {
                if let SemanticType::Generic {
                    name: an,
                    arguments: aa,
                } = actual
                {
                    if name != an || arguments.len() != aa.len() {
                        return Err(format!(
                            "generic mismatch: expected {pattern}, found {actual}"
                        ));
                    }
                    for (p, a) in arguments.iter().zip(aa) {
                        self.infer(p, a)?;
                    }
                    Ok(())
                } else {
                    Err(format!("expected {pattern}, found {actual}"))
                }
            }
            _ if pattern.compatible_with(actual) => Ok(()),
            _ => Err(format!("expected {pattern}, found {actual}")),
        }
    }
}

#[cfg(test)]
mod generic_tests {
    use super::*;
    #[test]
    fn option_and_result_helpers() {
        let o = SemanticType::option(SemanticType::Int);
        assert!(o.is_option());
        assert_eq!(o.success_type(), Some(&SemanticType::Int));
        let r = SemanticType::result(SemanticType::String, SemanticType::Named("Error".into()));
        assert!(r.is_result());
        assert_eq!(r.success_type(), Some(&SemanticType::String));
    }
    #[test]
    fn generic_inference_and_substitution() {
        let mut env = GenericEnvironment::default();
        let pattern = SemanticType::Array(Box::new(SemanticType::Named("T".into())));
        env.infer(&pattern, &SemanticType::Array(Box::new(SemanticType::Int)))
            .unwrap();
        assert_eq!(
            env.substitute(&pattern),
            SemanticType::Array(Box::new(SemanticType::Int))
        );
    }
    #[test]
    fn conflicting_generic_binding_is_rejected() {
        let mut env = GenericEnvironment::default();
        env.bind("T", SemanticType::Int).unwrap();
        assert!(env.bind("T", SemanticType::String).is_err());
    }
}
