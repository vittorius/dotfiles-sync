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
