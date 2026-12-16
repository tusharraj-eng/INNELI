use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Integer(i64),
    Float(f64),
    String(String),
    Character(char),
    Array(Vec<Value>),
    Tuple(Vec<Value>),
    Struct {
        name: String,
        fields: BTreeMap<String, Value>,
    },
    Function(String),
    Range {
        start: i64,
        end: i64,
        inclusive: bool,
    },
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "bool",
            Self::Integer(_) => "i64",
            Self::Float(_) => "f64",
            Self::String(_) => "string",
            Self::Character(_) => "char",
            Self::Array(_) => "array",
            Self::Tuple(_) => "tuple",
            Self::Struct { .. } => "struct",
            Self::Function(_) => "function",
            Self::Range { .. } => "range",
        }
    }

    pub fn display_string(&self) -> String {
        match self {
            Self::Null => "null".into(),
            Self::Bool(v) => v.to_string(),
            Self::Integer(v) => v.to_string(),
            Self::Float(v) => v.to_string(),
            Self::String(v) => v.clone(),
            Self::Character(v) => v.to_string(),
            Self::Array(v) => format!(
                "[{}]",
                v.iter()
                    .map(Self::display_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Tuple(v) => format!(
                "({})",
                v.iter()
                    .map(Self::display_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Struct { name, fields } => format!(
                "{name} {{ {} }}",
                fields
                    .iter()
                    .map(|(k, v)| format!("{k}: {}", v.display_string()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Function(name) => format!("<function {name}>"),
            Self::Range {
                start,
                end,
                inclusive,
            } => format!("{start}..{}{end}", if *inclusive { "=" } else { "" }),
        }
    }
}
