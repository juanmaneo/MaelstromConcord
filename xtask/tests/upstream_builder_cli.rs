use std::process::Command;

#[test]
fn help_succeeds_and_describes_the_root_option() {
    let output = Command::new(env!("CARGO_BIN_EXE_upstream-builder"))
        .arg("--help")
        .output()
        .expect("upstream builder should start");

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("upstream-builder --root"));
}

#[test]
fn missing_root_fails_with_usage() {
    let output = Command::new(env!("CARGO_BIN_EXE_upstream-builder"))
        .output()
        .expect("upstream builder should start");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("missing --root"));
    assert!(stderr.contains("Usage: upstream-builder"));
}
