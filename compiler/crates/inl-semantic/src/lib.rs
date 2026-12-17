pub mod analyzer;
pub mod control_flow;
pub mod diagnostics;
pub mod module_analysis;
pub mod object_model;
pub mod scope;
pub mod symbol;
pub mod symbol_table;
pub mod type_checker;
pub mod type_system;

pub use analyzer::{SemanticAnalyzer, SemanticResult};
pub use diagnostics::{DiagnosticSeverity, SemanticDiagnostic};
pub use scope::{Scope, ScopeId};
pub use symbol::{Symbol, SymbolKind};
pub use symbol_table::{SymbolTable, SymbolTableError};
pub use type_system::{GenericEnvironment, SemanticType};
