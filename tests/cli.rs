use std::process::Command;

#[test]
fn help_prints_usage_and_exits_successfully() {
    let output = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .arg("--help")
        .output()
        .expect("launch dotfiles-sync");

    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout).expect("help output is UTF-8");
    assert!(stdout.contains("Usage: dotfiles-sync"), "{stdout}");
}

#[test]
fn init_creates_repository_and_confirms_the_home_on_stdout() {
    let home = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .arg("init")
        .env("HOME", home.path())
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    let stdout = String::from_utf8(output.stdout.clone()).unwrap();
    assert!(stdout.contains(&*home.path().to_string_lossy()), "{stdout}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert!(home.path().join(".git/HEAD").is_file());
}

#[test]
fn init_reports_invalid_home_on_stderr() {
    let output = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .arg("init")
        .env("HOME", "relative-home")
        .output()
        .unwrap();

    assert!(!output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("validate home") && stderr.contains("relative-home"),
        "{stderr}"
    );
}

#[test]
fn init_rejects_extra_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_dotfiles-sync"))
        .args(["init", "unexpected"])
        .output()
        .unwrap();

    assert!(!output.status.success(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("unexpected argument 'unexpected'"),
        "{stderr}"
    );
}
