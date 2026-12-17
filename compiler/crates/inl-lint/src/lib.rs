//! Static analysis and configurable lint rules for INNELI source files.
use inl_lexer::{Lexer, TokenKind};
use inl_parser::{Declaration, Parser, Statement, StatementKind, TopLevelItem};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Off,
    Allow,
    Warning,
    Error,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintDiagnostic {
    pub rule: &'static str,
    pub severity: Severity,
    pub message: String,
    pub line: usize,
    pub column: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LintConfig {
    pub unused_variables: Severity,
    pub naming: Severity,
    pub unreachable_code: Severity,
    pub suspicious_syntax: Severity,
}
impl Default for LintConfig {
    fn default() -> Self {
        Self {
            unused_variables: Severity::Warning,
            naming: Severity::Warning,
            unreachable_code: Severity::Warning,
            suspicious_syntax: Severity::Warning,
        }
    }
}
impl LintConfig {
    pub fn strict() -> Self {
        Self {
            unused_variables: Severity::Error,
            naming: Severity::Error,
            unreachable_code: Severity::Error,
            suspicious_syntax: Severity::Error,
        }
    }
}

pub fn lint_source(source: &str) -> Vec<LintDiagnostic> {
    lint_with_config(source, LintConfig::default())
}
pub fn lint_with_config(source: &str, config: LintConfig) -> Vec<LintDiagnostic> {
    let (tokens, lex_errors) = Lexer::new(source).tokenize();
    let mut out = Vec::new();
    for error in lex_errors {
        push(
            &mut out,
            "INL-L000",
            Severity::Error,
            error.message,
            error.span.line,
            error.span.column,
        );
    }
    if out.iter().any(|d| d.severity == Severity::Error) {
        return out;
    }
    let mut counts: HashMap<String, usize> = HashMap::new();
    for t in &tokens {
        if t.kind == TokenKind::Identifier {
            *counts.entry(t.lexeme.clone()).or_default() += 1;
        }
    }
    for (i, t) in tokens.iter().enumerate() {
        if matches!(t.kind, TokenKind::Let | TokenKind::Mut | TokenKind::Const)
            && let Some(name) = tokens
                .get(i + 1)
                .filter(|n| n.kind == TokenKind::Identifier)
        {
            if counts.get(&name.lexeme).copied().unwrap_or(0) <= 1 {
                push(
                    &mut out,
                    "INL-L001",
                    config.unused_variables,
                    format!("Variable '{}' is never used", name.lexeme),
                    name.span.line,
                    name.span.column,
                );
            }
            if !is_snake_case(&name.lexeme) {
                push(
                    &mut out,
                    "INL-L002",
                    config.naming,
                    format!("Variable '{}' should use snake_case", name.lexeme),
                    name.span.line,
                    name.span.column,
                );
            }
        }

        if t.kind == TokenKind::Func
            && let Some(name) = tokens
                .get(i + 1)
                .filter(|n| n.kind == TokenKind::Identifier)
            && !is_snake_case(&name.lexeme)
        {
            push(
                &mut out,
                "INL-L002",
                config.naming,
                format!("Function '{}' should use snake_case", name.lexeme),
                name.span.line,
                name.span.column,
            );
        }

        if t.kind == TokenKind::Equal
            && tokens
                .get(i.wrapping_sub(1))
                .is_some_and(|p| p.kind == TokenKind::Equal)
        {
            push(
                &mut out,
                "INL-L004",
                config.suspicious_syntax,
                "Suspicious repeated equality operator".into(),
                t.span.line,
                t.span.column,
            );
        }
    }
    let mut parser = Parser::new(source);
    if let Ok(program) = parser.parse() {
        for item in &program.items {
            if let TopLevelItem::Declaration(Declaration::Function(f)) = item {
                lint_statement(&f.body, config, &mut out);
            } else if let TopLevelItem::Statement(s) = item {
                lint_statement(s, config, &mut out);
            }
        }
    }
    out.sort_by_key(|d| (d.line, d.column, d.rule));
    out
}
fn lint_statement(s: &Statement, c: LintConfig, out: &mut Vec<LintDiagnostic>) {
    match &s.kind {
        StatementKind::Block { statements } => {
            let mut terminal = false;
            for st in statements {
                if terminal {
                    push(
                        out,
                        "INL-L003",
                        c.unreachable_code,
                        "Unreachable statement".into(),
                        st.span.line,
                        st.span.column,
                    );
                }
                lint_statement(st, c, out);
                terminal |= matches!(
                    st.kind,
                    StatementKind::Return(_)
                        | StatementKind::Throw(_)
                        | StatementKind::Break
                        | StatementKind::Continue
                );
            }
        }
        StatementKind::If {
            then_branch,
            else_branch,
            ..
        } => {
            lint_statement(then_branch, c, out);
            if let Some(e) = else_branch {
                lint_statement(e, c, out);
            }
        }
        StatementKind::While { body, .. } | StatementKind::For { body, .. } => {
            lint_statement(body, c, out)
        }
        _ => {}
    }
}
fn is_snake_case(s: &str) -> bool {
    !s.is_empty() && !s.chars().any(|c| c.is_uppercase()) && !s.starts_with('_')
}
fn push(
    out: &mut Vec<LintDiagnostic>,
    rule: &'static str,
    severity: Severity,
    message: String,
    line: usize,
    column: usize,
) {
    if severity != Severity::Off && severity != Severity::Allow {
        out.push(LintDiagnostic {
            rule,
            severity,
            message,
            line,
            column,
        });
    }
}
impl std::fmt::Display for LintDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}[{}] {}:{}: {}",
            if self.severity == Severity::Error {
                "error"
            } else {
                "warning"
            },
            self.rule,
            self.line,
            self.column,
            self.message
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_unused_and_naming() {
        let d = lint_source("func main() { let UserName = 1; }");
        assert!(d.iter().any(|x| x.rule == "INL-L001"));
        assert!(d.iter().any(|x| x.rule == "INL-L002"));
    }
    #[test]
    fn detects_unreachable() {
        let d = lint_source("func main() { return; let x = 1; }");
        assert!(d.iter().any(|x| x.rule == "INL-L003"));
    }
    #[test]
    fn strict_severity_is_error() {
        let d = lint_with_config("func main() { let unused = 1; }", LintConfig::strict());
        assert!(d.iter().any(|x| x.severity == Severity::Error));
    }
}
