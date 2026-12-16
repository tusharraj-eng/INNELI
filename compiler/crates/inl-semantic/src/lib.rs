pub mod analyzer;
pub mod diagnostics;
pub mod scope;
pub mod symbol;
pub mod symbol_table;

pub use analyzer::{SemanticAnalyzer, SemanticResult};
pub use diagnostics::{DiagnosticSeverity, SemanticDiagnostic};
pub use scope::{Scope, ScopeId};
pub use symbol::{Symbol, SymbolKind};
pub use symbol_table::{SymbolTable, SymbolTableError};
