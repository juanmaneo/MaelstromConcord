use std::path::{Path, PathBuf};
use std::process::Command;

pub mod upstream_build;

pub const USAGE: &str = "Usage: cargo xtask <command>\n\nCommands:\n  oracle    Build the Alliance + Coriolis Oracle image with Podman and Nix\n  upstream  Build the pinned upstream suites with Podman and Nix\n  test      Run the Rust workspace test suite\n  coverage  Require 100% file, line, region, and function coverage\n";

#[derive(Debug, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: &'static str,
    pub args: &'static [&'static str],
    pub cwd: PathBuf,
}

impl CommandSpec {
    fn new(program: &'static str, args: &'static [&'static str], cwd: &Path) -> Self {
        Self {
            program,
            args,
            cwd: cwd.to_path_buf(),
        }
    }
}

pub fn dispatch(
    args: &[String],
    workspace_root: &Path,
    execute: &mut dyn FnMut(&CommandSpec) -> Result<(), String>,
) -> Result<(), String> {
    let command = match args {
        [] => {
            println!("{USAGE}");
            return Ok(());
        }
        [arg] if arg == "help" || arg == "-h" || arg == "--help" => {
            println!("{USAGE}");
            return Ok(());
        }
        [task] => match command_for(task, workspace_root) {
            Ok(command) => command,
            Err(error) => return Err(error),
        },
        _ => return Err("expected exactly one xtask command".to_owned()),
    };

    execute(&command)
}

fn command_for(task: &str, workspace_root: &Path) -> Result<CommandSpec, String> {
    let (program, args) = match task {
        "oracle" => (
            "podman",
            &[
                "build",
                "--layers",
                "--target",
                "oracle",
                "--tag",
                "localhost/maelstrom-concord-oracle:latest",
                "--file",
                "Dockerfile",
                ".",
            ][..],
        ),
        "upstream" => (
            "podman",
            &[
                "build",
                "--layers",
                "--target",
                "eda-build",
                "--tag",
                "localhost/maelstrom-concord-upstream:latest",
                "--file",
                "Dockerfile",
                ".",
            ][..],
        ),
        "test" => ("cargo", &["test", "--workspace", "--all-targets"][..]),
        "coverage" => (
            "cargo",
            &[
                "llvm-cov",
                "--workspace",
                "--all-targets",
                "--fail-under-file-lines",
                "100",
                "--fail-under-lines",
                "100",
                "--fail-under-regions",
                "100",
                "--fail-under-functions",
                "100",
            ][..],
        ),
        unknown => return Err(format!("unknown xtask command: {unknown}\n\n{USAGE}")),
    };

    Ok(CommandSpec::new(program, args, workspace_root))
}

pub fn execute_command(spec: &CommandSpec) -> Result<(), String> {
    let status = Command::new(spec.program)
        .args(spec.args)
        .current_dir(&spec.cwd)
        .status()
        .map_err(|error| format!("could not run {}: {error}", spec.program))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "{} {:?} exited with {status}",
            spec.program, spec.args
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{CommandSpec, USAGE, dispatch, execute_command};
    use std::path::{Path, PathBuf};

    fn root() -> PathBuf {
        PathBuf::from("/work/project")
    }

    #[test]
    fn empty_arguments_print_help_without_running_a_command() {
        let result = dispatch(&[], &root(), &mut execute_command);
        assert_eq!(result, Ok(()));
        assert!(USAGE.contains("cargo xtask <command>"));
    }

    #[test]
    fn explicit_help_aliases_print_help_without_running_a_command() {
        for argument in ["help", "-h", "--help"] {
            let args = [argument.to_owned()];
            let result = dispatch(&args, &root(), &mut execute_command);
            assert_eq!(result, Ok(()));
        }
    }

    #[test]
    fn extra_arguments_are_rejected() {
        let args = ["test".to_owned(), "unexpected".to_owned()];
        let result = dispatch(&args, &root(), &mut execute_command);
        assert_eq!(result, Err("expected exactly one xtask command".to_owned()));
    }

    #[test]
    fn unknown_commands_are_rejected_with_usage() {
        let args = ["publish".to_owned()];
        let result = dispatch(&args, &root(), &mut execute_command);
        let message = result.expect_err("unknown task should fail");
        assert!(message.contains("unknown xtask command: publish"));
        assert!(message.contains(USAGE));
    }

    #[test]
    fn oracle_task_plans_a_layered_podman_build_from_the_workspace() {
        let args = ["oracle".to_owned()];
        let workspace_root = root();
        let mut observed = false;
        let result = dispatch(&args, &workspace_root, &mut |spec| {
            observed = true;
            assert_eq!(
                spec,
                &CommandSpec {
                    program: "podman",
                    args: &[
                        "build",
                        "--layers",
                        "--target",
                        "oracle",
                        "--tag",
                        "localhost/maelstrom-concord-oracle:latest",
                        "--file",
                        "Dockerfile",
                        ".",
                    ],
                    cwd: workspace_root.clone(),
                }
            );
            Ok(())
        });

        assert_eq!(result, Ok(()));
        assert!(observed);
    }

    #[test]
    fn upstream_task_plans_a_nix_podman_suite_build() {
        let args = ["upstream".to_owned()];
        let result = dispatch(&args, Path::new("/repo"), &mut |spec| {
            assert_eq!(spec.program, "podman");
            assert_eq!(
                spec.args,
                &[
                    "build",
                    "--layers",
                    "--target",
                    "eda-build",
                    "--tag",
                    "localhost/maelstrom-concord-upstream:latest",
                    "--file",
                    "Dockerfile",
                    ".",
                ]
            );
            assert_eq!(spec.cwd, Path::new("/repo"));
            Ok(())
        });

        assert_eq!(result, Ok(()));
    }

    #[test]
    fn test_task_plans_a_workspace_test_run() {
        let args = ["test".to_owned()];
        let result = dispatch(&args, Path::new("/repo"), &mut |spec| {
            assert_eq!(spec.program, "cargo");
            assert_eq!(spec.args, &["test", "--workspace", "--all-targets"]);
            assert_eq!(spec.cwd, Path::new("/repo"));
            Ok(())
        });

        assert_eq!(result, Ok(()));
    }

    #[test]
    fn coverage_task_requires_full_file_line_region_and_function_coverage() {
        let args = ["coverage".to_owned()];
        let result = dispatch(&args, Path::new("/repo"), &mut |spec| {
            assert_eq!(spec.program, "cargo");
            assert_eq!(
                spec.args,
                &[
                    "llvm-cov",
                    "--workspace",
                    "--all-targets",
                    "--fail-under-file-lines",
                    "100",
                    "--fail-under-lines",
                    "100",
                    "--fail-under-regions",
                    "100",
                    "--fail-under-functions",
                    "100",
                ]
            );
            Ok(())
        });

        assert_eq!(result, Ok(()));
    }

    #[test]
    fn executor_failures_are_propagated() {
        let args = ["test".to_owned()];
        let result = dispatch(&args, Path::new("/repo"), &mut |_| {
            Err("command failed".to_owned())
        });
        assert_eq!(result, Err("command failed".to_owned()));
    }

    #[test]
    fn execute_command_accepts_a_successful_process() {
        let spec = CommandSpec::new("rustc", &["--version"], Path::new("."));
        assert_eq!(execute_command(&spec), Ok(()));
    }

    #[test]
    fn execute_command_reports_a_process_that_cannot_be_started() {
        let spec = CommandSpec::new(
            "/definitely/not/a/maelstrom-concord-command",
            &[],
            Path::new("."),
        );
        let error = execute_command(&spec).expect_err("missing command should fail");
        assert!(error.contains("could not run /definitely/not/a/maelstrom-concord-command"));
    }

    #[test]
    fn execute_command_reports_nonzero_exit_status() {
        let spec = CommandSpec::new("/bin/false", &[], Path::new("."));
        let error = execute_command(&spec).expect_err("nonzero command should fail");
        assert!(error.contains("exited with exit status"));
    }
}
