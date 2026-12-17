use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use inl_compiler::{
    CompilerError, Diagnostic, compile_file, run_bytecode_file, run_file, write_bytecode,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    match run_cli(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err((code, message)) => {
            eprintln!("{message}");
            ExitCode::from(code)
        }
    }
}

fn run_cli(args: Vec<String>) -> Result<(), (u8, String)> {
    if args.is_empty() || args[0] == "help" || args[0] == "--help" || args[0] == "-h" {
        println!("{}", usage());
        return Ok(());
    }

    let command = args[0].as_str();
    if args
        .iter()
        .skip(1)
        .any(|arg| arg == "--help" || arg == "-h")
    {
        println!("{}", usage());
        return Ok(());
    }
    if command == "version" || command == "--version" || command == "-V" {
        println!("INNELI {VERSION}");
        return Ok(());
    }

    if command == "fmt" {
        return command_fmt(&args[1..]);
    }
    if command == "lint" {
        return command_lint(&args[1..]);
    }
    if command == "lsp" {
        return inl_lsp::run_stdio().map_err(|e| (1, format!("LSP server error: {e}")));
    }
    if command == "pkg" {
        return command_pkg(&args[1..]);
    }
    if command == "new" {
        return command_new(&args[1..]);
    }
    if !matches!(command, "build" | "compile" | "check" | "run") {
        return Err((2, format!("unknown command '{command}'\n\n{}", usage())));
    }

    let parsed = parse_options(&args[1..]).map_err(|message| (2, message))?;
    let input = parsed.input.ok_or_else(|| (2, usage().to_owned()))?;
    let path = PathBuf::from(&input);
    if !matches!(command, "build" | "compile") && (parsed.output.is_some() || parsed.release) {
        return Err((
            2,
            "--output and --release are only valid with build/compile".into(),
        ));
    }

    match command {
        "build" | "compile" => {
            ensure_extension(&path, "inl").map_err(|m| (2, m))?;
            let compilation =
                compile_file(&path).map_err(|error| render_compiler_error(&error, Some(&path)))?;
            let output = parsed.output.unwrap_or_else(|| path.with_extension("inbc"));
            if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent)
                    .map_err(|e| (1, format!("cannot create output directory: {e}")))?;
            }
            write_bytecode(&compilation, &output)
                .map_err(|error| render_compiler_error(&error, Some(&path)))?;
            if parsed.release {
                eprintln!(
                    "note: --release is accepted, but optimization passes are not implemented yet"
                );
            }
            if parsed.verbose {
                eprintln!(
                    "compiled {} function(s)",
                    compilation.bytecode.functions.len()
                );
            }
            if !parsed.quiet {
                println!("Built {} -> {}", path.display(), output.display());
            }
            Ok(())
        }
        "check" => {
            ensure_extension(&path, "inl").map_err(|m| (2, m))?;
            compile_file(&path).map_err(|error| render_compiler_error(&error, Some(&path)))?;
            if !parsed.quiet {
                println!("No errors found in {}", path.display());
            }
            Ok(())
        }
        "run" => {
            let execution = match path.extension().and_then(|value| value.to_str()) {
                Some("inl") => run_file(&path),
                Some("inbc") => run_bytecode_file(&path),
                _ => return Err((2, "run expects an .inl or .inbc file".into())),
            }
            .map_err(|error| render_compiler_error(&error, Some(&path)))?;
            for line in execution.output {
                println!("{line}");
            }
            Ok(())
        }
        _ => Err((2, format!("unknown command '{command}'\n\n{}", usage()))),
    }
}

#[derive(Default)]
struct Options {
    input: Option<String>,
    output: Option<PathBuf>,
    verbose: bool,
    quiet: bool,
    release: bool,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--output" | "-o" => {
                index += 1;
                let value = args.get(index).ok_or("--output requires a path")?;
                options.output = Some(PathBuf::from(value));
            }
            "--verbose" | "-v" => options.verbose = true,
            "--quiet" | "-q" => options.quiet = true,
            "--release" => options.release = true,
            value if value.starts_with('-') => {
                return Err(format!("unknown option '{value}'\n\n{}", usage()));
            }
            value => {
                if options.input.replace(value.to_owned()).is_some() {
                    return Err(format!(
                        "unexpected extra argument '{value}'\n\n{}",
                        usage()
                    ));
                }
            }
        }
        index += 1;
    }
    if options.quiet && options.verbose {
        return Err("--quiet and --verbose cannot be used together".into());
    }
    Ok(options)
}

fn command_lint(args: &[String]) -> Result<(), (u8, String)> {
    let mut strict = false;
    let mut input: Option<&str> = None;
    for arg in args {
        match arg.as_str() {
            "--strict" => strict = true,
            value if value.starts_with('-') => {
                return Err((2, format!("unknown lint option '{value}'")));
            }
            value => {
                if input.replace(value).is_some() {
                    return Err((2, "lint accepts exactly one input file".into()));
                }
            }
        }
    }
    let input = input.ok_or_else(|| (2, "usage: inneli lint <file.inl> [--strict]".into()))?;
    let path = PathBuf::from(input);
    ensure_extension(&path, "inl").map_err(|m| (2, m))?;
    let source = fs::read_to_string(&path)
        .map_err(|e| (1, format!("cannot read '{}': {e}", path.display())))?;
    let config = if strict {
        inl_lint::LintConfig::strict()
    } else {
        inl_lint::LintConfig::default()
    };
    let diagnostics = inl_lint::lint_with_config(&source, config);
    for diagnostic in &diagnostics {
        eprintln!("{}", diagnostic);
    }
    let errors = diagnostics
        .iter()
        .filter(|d| d.severity == inl_lint::Severity::Error)
        .count();
    let warnings = diagnostics
        .iter()
        .filter(|d| d.severity == inl_lint::Severity::Warning)
        .count();
    println!("INNELI lint: {errors} error(s), {warnings} warning(s)");
    if errors > 0 {
        Err((1, "lint failed".into()))
    } else {
        Ok(())
    }
}

fn command_fmt(args: &[String]) -> Result<(), (u8, String)> {
    let mut check = false;
    let mut write = false;
    let mut indent = 4usize;
    let mut input: Option<&str> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => check = true,
            "--write" | "-w" => write = true,
            "--indent" => {
                index += 1;
                indent = args
                    .get(index)
                    .ok_or_else(|| (2, "--indent requires a positive integer".to_owned()))?
                    .parse::<usize>()
                    .map_err(|_| (2, "--indent requires a positive integer".to_owned()))?;
                if !(1..=8).contains(&indent) {
                    return Err((2, "--indent must be between 1 and 8".into()));
                }
            }
            value if value.starts_with('-') => {
                return Err((2, format!("unknown fmt option '{value}'")));
            }
            value => {
                if input.replace(value).is_some() {
                    return Err((2, "fmt accepts exactly one input file".into()));
                }
            }
        }
        index += 1;
    }
    if check && write {
        return Err((2, "--check and --write cannot be used together".into()));
    }
    let input = input.ok_or_else(|| {
        (
            2,
            "usage: inneli fmt <file.inl> [--check|--write] [--indent N]".into(),
        )
    })?;
    let path = PathBuf::from(input);
    ensure_extension(&path, "inl").map_err(|message| (2, message))?;
    let source = fs::read_to_string(&path)
        .map_err(|error| (1, format!("cannot read '{}': {error}", path.display())))?;
    let formatted = inl_fmt::format_with_config(
        &source,
        inl_fmt::FormatConfig {
            indent_width: indent,
            ..Default::default()
        },
    )
    .map_err(|error| (1, format!("format error: {error}")))?;
    if check {
        if source == formatted {
            println!("{} is formatted", path.display());
            Ok(())
        } else {
            Err((
                1,
                format!(
                    "{} is not formatted; run 'inneli fmt {} --write'",
                    path.display(),
                    path.display()
                ),
            ))
        }
    } else if write {
        if source != formatted {
            fs::write(&path, formatted)
                .map_err(|error| (1, format!("cannot write '{}': {error}", path.display())))?;
        }
        println!("Formatted {}", path.display());
        Ok(())
    } else {
        print!("{formatted}");
        Ok(())
    }
}

fn command_pkg(args: &[String]) -> Result<(), (u8, String)> {
    match args.first().map(String::as_str) {
        Some("init") => {
            let name = args.get(1).cloned().unwrap_or_else(|| {
                std::env::current_dir()
                    .ok()
                    .and_then(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_owned))
                    .unwrap_or_else(|| "inneli-project".into())
            });
            inl_pkg::init(".", &name).map_err(|e| (1, format!("package init failed: {e}")))?;
            println!("Initialized INNELI package '{name}'");
            Ok(())
        }
        Some("add") if args.len() == 3 => {
            inl_pkg::add(".", &args[1], &args[2]).map_err(|e| (1, e))?;
            println!("Added dependency {} = {}", args[1], args[2]);
            Ok(())
        }
        Some("list") => {
            let m = inl_pkg::list(".").map_err(|e| (1, e))?;
            println!("{} v{}", m.name, m.version);
            for (n, v) in m.dependencies {
                println!("  {n} = {v}");
            }
            Ok(())
        }
        Some("lock") => {
            let m = inl_pkg::list(".").map_err(|e| (1, e))?;
            inl_pkg::write_lock(".", &m).map_err(|e| (1, e.to_string()))?;
            println!(
                "Wrote inneli.lock (dependencies are metadata-only; no registry fetch performed)"
            );
            Ok(())
        }
        _ => Err((
            2,
            "usage: inneli pkg <init [name]|add <name> <version>|list|lock>".into(),
        )),
    }
}

fn command_new(args: &[String]) -> Result<(), (u8, String)> {
    if args.len() != 1 || args[0].starts_with('-') {
        return Err((2, "usage: inneli new <project-name>".into()));
    }
    let root = PathBuf::from(&args[0]);
    if root.exists()
        && fs::read_dir(&root)
            .map_err(|e| (1, e.to_string()))?
            .next()
            .is_some()
    {
        return Err((
            1,
            format!(
                "directory '{}' already exists and is not empty",
                root.display()
            ),
        ));
    }
    fs::create_dir_all(root.join("src")).map_err(|e| (1, format!("cannot create project: {e}")))?;
    write_new_file(
        &root.join("src/main.inl"),
        "func main() {\n    println(\"Hello, INNELI!\");\n}\n",
    )?;
    write_new_file(
        &root.join("README.md"),
        &format!(
            "# {}\n\nA starter project for the INNELI programming language.\n\nRun with `inneli run src/main.inl`.\n",
            root.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("INNELI project")
        ),
    )?;
    write_new_file(&root.join(".gitignore"), "*.inbc\n/build/\n")?;
    println!("Created INNELI project at {}", root.display());
    println!("Next: cd {} && inneli run src/main.inl", root.display());
    Ok(())
}

fn write_new_file(path: &Path, contents: &str) -> Result<(), (u8, String)> {
    if path.exists() {
        return Err((1, format!("refusing to overwrite '{}'", path.display())));
    }
    fs::write(path, contents).map_err(|e| (1, format!("cannot write '{}': {e}", path.display())))
}

fn ensure_extension(path: &Path, expected: &str) -> Result<(), String> {
    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case(expected) => Ok(()),
        _ => Err(format!("expected a .{expected} source file")),
    }
}

fn render_compiler_error(error: &CompilerError, path: Option<&Path>) -> (u8, String) {
    let code = match error {
        CompilerError::Io(_) => 1,
        CompilerError::Diagnostics(_) => 1,
        CompilerError::Lowering(_) | CompilerError::Bytecode(_) | CompilerError::Runtime(_) => 1,
        CompilerError::MissingMain => 1,
    };
    if let CompilerError::Diagnostics(diagnostics) = error {
        let source = path.and_then(|p| fs::read_to_string(p).ok());
        return (
            code,
            diagnostics
                .iter()
                .map(|d| render_diagnostic(d, path, source.as_deref()))
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }
    (code, format!("error: {error}"))
}

fn render_diagnostic(diagnostic: &Diagnostic, path: Option<&Path>, source: Option<&str>) -> String {
    let mut rendered = String::new();
    let code = if diagnostic.message.contains("[INL-") {
        diagnostic
            .message
            .split('[')
            .find_map(|part| {
                part.strip_suffix(']')
                    .filter(|value| value.starts_with("INL-"))
            })
            .unwrap_or("INL-E0000")
    } else if diagnostic.phase.starts_with("parse") {
        "INL-P1001"
    } else {
        "INL-C1001"
    };
    rendered.push_str(&format!("error[{code}]: {}\n", diagnostic.message));
    if let (Some(path), Some(line), Some(column)) = (path, diagnostic.line, diagnostic.column) {
        rendered.push_str(&format!("  --> {}:{line}:{column}\n", path.display()));
        if let Some(source) = source
            && let Some(text) = source.lines().nth(line.saturating_sub(1))
        {
            rendered.push_str(&format!("{line:>3} | {text}\n"));
            rendered.push_str(&format!(
                "    | {}^\n",
                " ".repeat(column.saturating_sub(1))
            ));
        }
    }
    rendered
}

fn usage() -> &'static str {
    "INNELI compiler\n\
\n\
USAGE:\n\
    inneli <COMMAND> [OPTIONS]\n\
\n\
COMMANDS:\n\
    new <name>             Create a starter project\n\
    fmt <file.inl>          Format INNELI source code\n    lint <file.inl>         Run static analysis and lint rules\n\
    lsp                     Start language server (stdio)\n\
    pkg <init|add|list|lock> Manage local package metadata\n\
    check <file.inl>       Check source without executing it\n\
    build <file.inl>       Compile source to .inbc bytecode\n\
    compile <file.inl>     Alias for build\n\
    run <file.inl|.inbc>   Compile and run source, or run bytecode\n\
    version                Print compiler version\n\
    help                   Print this help\n\
\n\
OPTIONS:\n\
    -o, --output <PATH>    Set bytecode output path (build/compile)\n\
    --release              Request release mode (optimization is not yet implemented)\n\
    -v, --verbose          Print additional build information\n\
    -q, --quiet            Suppress success messages\n\
    -h, --help             Print help"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_output_and_modes() {
        let args = vec![
            "main.inl".into(),
            "--output".into(),
            "dist/main.inbc".into(),
            "--release".into(),
        ];
        let parsed = parse_options(&args).unwrap();
        assert_eq!(parsed.input.as_deref(), Some("main.inl"));
        assert_eq!(parsed.output, Some(PathBuf::from("dist/main.inbc")));
        assert!(parsed.release);
    }

    #[test]
    fn rejects_conflicting_output_modes() {
        let args = vec!["main.inl".into(), "--quiet".into(), "--verbose".into()];
        assert!(parse_options(&args).is_err());
    }
}
