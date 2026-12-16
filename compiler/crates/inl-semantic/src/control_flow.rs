use inl_parser::{Declaration, Program, Statement, StatementKind, TopLevelItem};

use crate::diagnostics::SemanticDiagnostic;

/// Lightweight structural control-flow validation over the currently available AST.
/// Full CFG construction is intentionally kept separate until break/continue targets
/// and match/pattern nodes are represented explicitly in the parser AST.
pub fn analyze_control_flow(program: &Program) -> Vec<SemanticDiagnostic> {
    let mut diagnostics = Vec::new();
    for item in &program.items {
        match item {
            TopLevelItem::Declaration(Declaration::Function(function)) => {
                inspect(&function.body, 0, &mut diagnostics)
            }
            TopLevelItem::Declaration(Declaration::Class(class)) => {
                for member in &class.members {
                    if let inl_parser::ClassMember::Method(method) = member {
                        inspect(&method.function.body, 0, &mut diagnostics);
                    }
                }
            }
            TopLevelItem::Statement(statement) => inspect(statement, 0, &mut diagnostics),
            _ => {}
        }
    }
    diagnostics
}

fn inspect(statement: &Statement, loop_depth: usize, diagnostics: &mut Vec<SemanticDiagnostic>) {
    match &statement.kind {
        StatementKind::Block { statements } => {
            let mut terminated = false;
            for child in statements {
                if terminated {
                    diagnostics.push(SemanticDiagnostic::warning(
                        "INL-W3001",
                        "Unreachable statement",
                        child.span,
                    ));
                }
                inspect(child, loop_depth, diagnostics);
                terminated |= terminates(child);
            }
        }
        StatementKind::If {
            then_branch,
            else_branch,
            ..
        } => {
            inspect(then_branch, loop_depth, diagnostics);
            if let Some(branch) = else_branch {
                inspect(branch, loop_depth, diagnostics);
            }
        }
        StatementKind::While { body, .. } | StatementKind::For { body, .. } => {
            inspect(body, loop_depth + 1, diagnostics)
        }
        StatementKind::Return(_) | StatementKind::Throw(_) => {}
        StatementKind::Break | StatementKind::Continue if loop_depth == 0 => {
            diagnostics.push(SemanticDiagnostic::error(
                "INL-E3001",
                "Loop control statement used outside a loop",
                statement.span,
            ));
        }
        _ => {}
    }
}

fn terminates(statement: &Statement) -> bool {
    match &statement.kind {
        StatementKind::Return(_)
        | StatementKind::Throw(_)
        | StatementKind::Break
        | StatementKind::Continue => true,
        StatementKind::Block { statements } => statements.last().is_some_and(terminates),
        _ => false,
    }
}
