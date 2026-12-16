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
