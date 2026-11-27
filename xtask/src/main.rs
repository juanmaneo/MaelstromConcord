use std::path::PathBuf;
use xtask::{dispatch, execute_command};

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let workspace_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");

    if let Err(error) = dispatch(&args, &workspace_root, &mut execute_command) {
        eprintln!("xtask: {error}");
        std::process::exit(2);
    }
}
