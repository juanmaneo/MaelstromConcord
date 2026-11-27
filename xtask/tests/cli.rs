use std::process::Command;

#[test]
fn help_is_printed_and_succeeds() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("--help")
        .output()
        .expect("xtask should start");

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("cargo xtask <command>"));
}

#[test]
fn unknown_commands_fail_with_a_usage_hint() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("not-a-task")
        .output()
        .expect("xtask should start");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown xtask command: not-a-task"));
    assert!(stderr.contains("Usage: cargo xtask"));
}
