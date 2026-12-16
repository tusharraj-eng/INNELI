use std::path::{Path, PathBuf};
use std::process::ExitCode;

use inl_compiler::{compile_file, run_bytecode_file, run_file, write_bytecode};

fn main() -> ExitCode {
    match run_cli() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run_cli() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or_else(usage)?;
    let input = args.next().ok_or_else(usage)?;
    if args.next().is_some() {
        return Err(usage());
    }
    let path = PathBuf::from(&input);

    match command.as_str() {
        "build" | "compile" => {
            ensure_extension(&path, "inl")?;
            let compilation = compile_file(&path).map_err(|error| error.to_string())?;
            let output = path.with_extension("inbc");
            write_bytecode(&compilation, &output).map_err(|error| error.to_string())?;
            println!("Compiled {} -> {}", path.display(), output.display());
            Ok(())
        }
        "run" => match path.extension().and_then(|value| value.to_str()) {
            Some("inl") => {
                let execution = run_file(&path).map_err(|error| error.to_string())?;
                for line in execution.output {
                    println!("{line}");
                }
                Ok(())
            }
            Some("inbc") => {
                let execution = run_bytecode_file(&path).map_err(|error| error.to_string())?;
                for line in execution.output {
                    println!("{line}");
                }
                Ok(())
            }
            _ => Err("run expects an .inl or .inbc file".into()),
        },
        _ => Err(usage()),
    }
}

fn ensure_extension(path: &Path, expected: &str) -> Result<(), String> {
    match path.extension().and_then(|value| value.to_str()) {
        Some(extension) if extension == expected => Ok(()),
        _ => Err(format!("expected a .{expected} source file")),
    }
}

fn usage() -> String {
    "usage: inneli <build|compile|run> <file.inl|file.inbc>".into()
}
