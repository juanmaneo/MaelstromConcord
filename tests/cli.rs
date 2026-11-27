use std::process::Command;

#[test]
fn binary_prints_its_greeting() {
    let output = Command::new(env!("CARGO_BIN_EXE_maelstrom-concord"))
        .output()
        .expect("the project binary should start");

    assert!(output.status.success());
    assert_eq!(output.stdout, b"Hello, world!\n");
}
