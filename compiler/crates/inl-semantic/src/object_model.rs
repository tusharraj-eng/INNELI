use std::collections::{HashMap, HashSet};

use inl_parser::{Declaration, Program, TopLevelItem};

use crate::diagnostics::SemanticDiagnostic;

/// Checks relationships expressible by the current class/interface AST:
/// unknown bases, unknown implemented interfaces, inheritance cycles and duplicate members.
pub fn analyze_object_model(program: &Program) -> Vec<SemanticDiagnostic> {
    let mut diagnostics = Vec::new();
    let mut classes = HashMap::new();
    let mut interfaces = HashSet::new();
    for item in &program.items {
        if let TopLevelItem::Declaration(Declaration::Class(c)) = item {
            classes.insert(c.name.clone(), c);
        }
        if let TopLevelItem::Declaration(Declaration::Interface(i)) = item {
            interfaces.insert(i.name.clone());
        }
    }

    for item in &program.items {
        match item {
            TopLevelItem::Declaration(Declaration::Class(class)) => {
                if let Some(parent) = &class.superclass
                    && !classes.contains_key(parent)
                {
                    diagnostics.push(SemanticDiagnostic::error(
                        "INL-E4001",
                        format!("Unknown superclass '{}'", parent),
                        class.span,
                    ));
                }
                for interface in &class.interfaces {
                    if !interfaces.contains(interface) {
                        diagnostics.push(SemanticDiagnostic::error(
                            "INL-E4002",
                            format!("Unknown interface '{}'", interface),
                            class.span,
                        ));
                    }
                }
                let mut names = HashSet::new();
                for member in &class.members {
                    let (name, span) = match member {
                        inl_parser::ClassMember::Property(p) => (&p.name, p.span),
                        inl_parser::ClassMember::Method(m) => (&m.function.name, m.span),
                    };
                    if !names.insert(name.clone()) {
                        diagnostics.push(SemanticDiagnostic::error(
                            "INL-E4003",
                            format!("Duplicate class member '{}'", name),
                            span,
                        ));
                    }
                }
                if class.is_abstract && class.is_final {
                    diagnostics.push(SemanticDiagnostic::error(
                        "INL-E4004",
                        "A class cannot be both abstract and final",
                        class.span,
                    ));
                }
            }
            TopLevelItem::Declaration(Declaration::Interface(interface)) => {
                let mut names = HashSet::new();
                for method in &interface.methods {
                    if !names.insert(method.name.clone()) {
                        diagnostics.push(SemanticDiagnostic::error(
                            "INL-E4005",
                            format!("Duplicate interface method '{}'", method.name),
                            method.span,
                        ));
                    }
                    for parent in &interface.parents {
                        if !interfaces.contains(parent) {
                            diagnostics.push(SemanticDiagnostic::error(
                                "INL-E4002",
                                format!("Unknown parent interface '{}'", parent),
                                interface.span,
                            ));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    for name in classes.keys() {
        let mut visited = HashSet::new();
        let mut cursor = name.as_str();
        while let Some(class) = classes.get(cursor) {
            if !visited.insert(cursor.to_owned()) {
                diagnostics.push(SemanticDiagnostic::error(
                    "INL-E4006",
                    format!("Inheritance cycle detected involving '{}'", cursor),
                    class.span,
                ));
                break;
            }
            match class.superclass.as_deref() {
                Some(parent) => cursor = parent,
                None => break,
            }
        }
    }
    diagnostics
}
