//! INNELI compiler driver: source loading, frontend, IR, bytecode and VM execution.

use std::fs;
use std::path::{Path, PathBuf};

use inl_bytecode::{BytecodeModule, deserialize, emit_bytecode, serialize};
use inl_ir::{IrModule, lower_program};
use inl_parser::Parser;
use inl_semantic::{DiagnosticSeverity, SemanticAnalyzer};
use inl_vm::{Value, Vm};

const BUILTINS: &[&str] = &[
    "print",
    "println",
    "input",
    "len",
    "type_of",
    "to_string",
    "abs",
    "min",
    "max",
    "is_empty",
    "contains",
    "push",
    "pop",
    "first",
    "last",
    "upper",
    "lower",
    "trim",
    "split",
    "join",
    "sqrt",
    "floor",
    "ceil",
    "round",
    "pow",
    "sum",
    "reverse",
    "sort",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub phase: &'static str,
    pub message: String,
    pub line: Option<usize>,
    pub column: Option<usize>,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let (Some(line), Some(column)) = (self.line, self.column) {
            write!(f, "{}:{}: {}: {}", line, column, self.phase, self.message)
        } else {
            write!(f, "{}: {}", self.phase, self.message)
        }
    }
}

#[derive(Debug)]
pub enum CompilerError {
    Io(std::io::Error),
    Diagnostics(Vec<Diagnostic>),
    Lowering(String),
    Bytecode(String),
    Runtime(String),
    MissingMain,
}

impl std::fmt::Display for CompilerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "I/O error: {error}"),
            Self::Diagnostics(items) => {
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        writeln!(f)?;
                    }
                    write!(f, "{item}")?;
                }
                Ok(())
            }
            Self::Lowering(message) => write!(f, "IR lowering error: {message}"),
            Self::Bytecode(message) => write!(f, "bytecode error: {message}"),
            Self::Runtime(message) => write!(f, "runtime error: {message}"),
            Self::MissingMain => write!(f, "entry function 'main' was not found"),
        }
    }
}
impl std::error::Error for CompilerError {}
impl From<std::io::Error> for CompilerError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

#[derive(Debug, Clone)]
pub struct Compilation {
    pub source_name: String,
    pub ir: IrModule,
    pub bytecode: BytecodeModule,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Execution {
    pub value: Value,
    pub output: Vec<String>,
}

/// Compile source text through parsing, semantic analysis, IR lowering and bytecode emission.
pub fn compile_source(
    source: &str,
    module_name: impl Into<String>,
) -> Result<Compilation, CompilerError> {
    let module_name = module_name.into();
    let mut parser = Parser::new(source);
    let program = parser.parse().map_err(|errors| {
        CompilerError::Diagnostics(
            errors
                .into_iter()
                .map(|error| Diagnostic {
                    phase: "parse error",
                    message: error.message,
                    line: Some(error.span.line),
                    column: Some(error.span.column),
                })
                .collect(),
        )
    })?;

    let semantic = SemanticAnalyzer::analyze_program(&program);
    let diagnostics: Vec<Diagnostic> = semantic
        .diagnostics
        .into_iter()
        .filter(|diagnostic| {
            // The VM already owns the authoritative builtin registry. Until the semantic
            // crate exposes that registry, allow these names through semantic name resolution.
            !(diagnostic.code == "INL-E1002"
                && BUILTINS
                    .iter()
                    .any(|name| diagnostic.message == format!("Undefined identifier '{name}'")))
        })
        .filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
        .map(|diagnostic| Diagnostic {
            phase: "semantic error",
            message: format!("{} [{}]", diagnostic.message, diagnostic.code),
            line: Some(diagnostic.span.line),
            column: Some(diagnostic.span.column),
        })
        .collect();
    if !diagnostics.is_empty() {
        return Err(CompilerError::Diagnostics(diagnostics));
    }

    let ir = lower_program(&program, module_name.clone())
        .map_err(|error| CompilerError::Lowering(error.to_string()))?;
    let bytecode =
        emit_bytecode(&ir).map_err(|error| CompilerError::Bytecode(error.to_string()))?;

    Ok(Compilation {
        source_name: module_name,
        ir,
        bytecode,
    })
}

/// Load and compile an `.inl` file.
pub fn compile_file(path: impl AsRef<Path>) -> Result<Compilation, CompilerError> {
    let path = path.as_ref();
    let source = fs::read_to_string(path)?;
    let module_name = path
        .file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or("module");
    compile_source(&source, module_name)
}

/// Serialize a compiled module using the stable `.inbc` v1 container.
pub fn write_bytecode(
    compilation: &Compilation,
    output: impl AsRef<Path>,
) -> Result<PathBuf, CompilerError> {
    let bytes = serialize(&compilation.bytecode)
        .map_err(|error| CompilerError::Bytecode(error.to_string()))?;
    let output = output.as_ref();
    fs::write(output, bytes)?;
    Ok(output.to_path_buf())
}

/// Execute an already compiled bytecode module by invoking `main`.
pub fn execute_bytecode(module: BytecodeModule) -> Result<Execution, CompilerError> {
    if !module
        .functions
        .iter()
        .any(|function| function.name == "main")
    {
        return Err(CompilerError::MissingMain);
    }
    let mut vm = Vm::new(module).map_err(|error| CompilerError::Runtime(error.to_string()))?;
    let value = vm
        .run_main()
        .map_err(|error| CompilerError::Runtime(error.to_string()))?;
    Ok(Execution {
        value,
        output: vm.take_output(),
    })
}

/// Compile and execute source text in one end-to-end operation.
pub fn run_source(
    source: &str,
    module_name: impl Into<String>,
) -> Result<Execution, CompilerError> {
    let compilation = compile_source(source, module_name)?;
    execute_bytecode(compilation.bytecode)
}

/// Compile and execute an `.inl` file.
pub fn run_file(path: impl AsRef<Path>) -> Result<Execution, CompilerError> {
    let compilation = compile_file(path)?;
    execute_bytecode(compilation.bytecode)
}

/// Load and execute a serialized `.inbc` file.
pub fn run_bytecode_file(path: impl AsRef<Path>) -> Result<Execution, CompilerError> {
    let bytes = fs::read(path)?;
    let module = deserialize(&bytes).map_err(|error| CompilerError::Bytecode(error.to_string()))?;
    execute_bytecode(module)
}
