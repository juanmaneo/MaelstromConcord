use xtask::upstream_build::{ProcessRunner, run_cli};

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if let Err(error) = run_cli(&args, &mut ProcessRunner) {
        eprintln!("upstream-builder: {error}");
        std::process::exit(2);
    }
}
