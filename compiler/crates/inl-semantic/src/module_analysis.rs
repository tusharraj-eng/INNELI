use inl_parser::Program;

use crate::diagnostics::SemanticDiagnostic;

/// The parser AST in this compiler revision does not yet expose import/export/module
/// declarations. This pass is an integration seam so module resolution can be added
/// without changing the semantic analyzer's public entry point.
pub fn analyze_modules(_program: &Program) -> Vec<SemanticDiagnostic> {
    Vec::new()
}
