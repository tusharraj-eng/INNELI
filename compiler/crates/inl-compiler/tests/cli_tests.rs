use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn temp_dir(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "inneli-cli-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_inneli"))
}

#[test]
fn prints_version_and_help() {
    let version = cli().arg("version").output().unwrap();
    assert!(version.status.success());
    assert!(String::from_utf8_lossy(&version.stdout).contains("INNELI"));

    let help = cli().arg("help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("COMMANDS"));
}

#[test]
fn creates_project_scaffold() {
    let root = temp_dir("new");
    let project = root.join("sample");
    let output = cli().arg("new").arg(&project).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(project.join("src/main.inl").is_file());
    assert!(project.join("README.md").is_file());
    assert!(project.join(".gitignore").is_file());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn checks_builds_and_runs_source_and_bytecode() {
    let root = temp_dir("pipeline");
    let source = root.join("main.inl");
    fs::write(&source, "func main() {\n    println(\"CLI works!\");\n}\n").unwrap();

    let check = cli().arg("check").arg(&source).output().unwrap();
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );

    let bytecode = root.join("artifacts/main.inbc");
    let build = cli()
        .arg("build")
        .arg(&source)
        .arg("--output")
        .arg(&bytecode)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(bytecode.is_file());

    let source_run = cli().arg("run").arg(&source).output().unwrap();
    assert!(
        source_run.status.success(),
        "{}",
        String::from_utf8_lossy(&source_run.stderr)
    );
    assert!(String::from_utf8_lossy(&source_run.stdout).contains("CLI works!"));

    let bytecode_run = cli().arg("run").arg(&bytecode).output().unwrap();
    assert!(
        bytecode_run.status.success(),
        "{}",
        String::from_utf8_lossy(&bytecode_run.stderr)
    );
    assert!(String::from_utf8_lossy(&bytecode_run.stdout).contains("CLI works!"));

    let _ = fs::remove_dir_all(root);
}

#[test]
fn reports_invalid_command_with_nonzero_exit() {
    let output = cli().arg("unknown-command").output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown command"));
}

#[test]
fn reports_source_diagnostics_with_location() {
    let root = temp_dir("diagnostic");
    let source = root.join("broken.inl");
    fs::write(&source, "func main() {\n    println(missing_name);\n}\n").unwrap();

    let output = cli().arg("check").arg(&source).output().unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("broken.inl:2:"), "{stderr}");
    assert!(stderr.contains("missing_name"), "{stderr}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn formatter_command_is_documented_in_help() {
    let help = std::process::Command::new(env!("CARGO_BIN_EXE_inneli"))
        .arg("help")
        .output()
        .expect("run help");
    let stdout = String::from_utf8_lossy(&help.stdout);
    assert!(stdout.contains("fmt <file.inl>"));
}
