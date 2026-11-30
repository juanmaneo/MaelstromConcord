use std::path::{Path, PathBuf};
use std::process::Command;

pub mod upstream_build;

pub const USAGE: &str = "Usage: cargo xtask <command>\n\nCommands:\n  oracle    Build the Alliance + Coriolis Oracle image with Podman and Nix\n  upstream  Build the pinned upstream suites with Podman and Nix\n  test      Run the Rust workspace test suite\n  coverage  Generate a report and require 100% coverage\n  gate      Run the strict 100% coverage gate\n";

#[derive(Debug, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: &'static str,
    pub args: &'static [&'static str],
    pub cwd: PathBuf,
    pub coverage_report: Option<PathBuf>,
}

impl CommandSpec {
    fn new(program: &'static str, args: &'static [&'static str], cwd: &Path) -> Self {
        Self {
            program,
            args,
            cwd: cwd.to_path_buf(),
            coverage_report: None,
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
        [task] => command_for(task, workspace_root)?,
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
        "coverage" | "gate" => (
            "cargo",
            &[
                "llvm-cov",
                "--workspace",
                "--all-targets",
                "--json",
                "--output-path",
                "target/coverage.json",
            ][..],
        ),
        unknown => return Err(format!("unknown xtask command: {unknown}\n\n{USAGE}")),
    };

    let mut command = CommandSpec::new(program, args, workspace_root);
    if matches!(task, "coverage" | "gate") {
        command.coverage_report = Some(workspace_root.join("target/coverage.json"));
    }
    Ok(command)
}

pub fn execute_command(spec: &CommandSpec) -> Result<(), String> {
    let status = Command::new(spec.program)
        .args(spec.args)
        .current_dir(&spec.cwd)
        .status()
        .map_err(|error| format!("could not run {}: {error}", spec.program))?;

    if !status.success() {
        return Err(format!(
            "{} {:?} exited with {status}",
            spec.program, spec.args
        ));
    }

    if let Some(report_path) = &spec.coverage_report {
        let report = std::fs::read_to_string(report_path).map_err(|error| {
            format!(
                "could not read per-file coverage report {}: {error}",
                report_path.display()
            )
        })?;
        verify_file_coverage(&report)?
    }

    Ok(())
}

fn verify_file_coverage(report: &str) -> Result<(), String> {
    let report: serde_json::Value = serde_json::from_str(report)
        .map_err(|error| format!("could not parse per-file coverage report: {error}"))?;
    let exports = report["data"]
        .as_array()
        .ok_or_else(|| "per-file coverage report has no data array".to_owned())?;
    let mut file_count = 0;

    for export in exports {
        let files = export["files"]
            .as_array()
            .ok_or_else(|| "per-file coverage report has no files array".to_owned())?;
        for file in files {
            let filename = file["filename"].as_str().unwrap_or("<unknown>");
            for metric in ["lines", "regions", "functions"] {
                let coverage = &file["summary"][metric];
                let count = coverage["count"].as_u64().ok_or_else(|| {
                    format!("coverage report has no {metric} count for {filename}")
                })?;
                let covered = coverage["covered"].as_u64().ok_or_else(|| {
                    format!("coverage report has no covered {metric} count for {filename}")
                })?;
                if covered != count {
                    return Err(format!(
                        "file {metric} coverage is {covered}/{count} for {filename}; required 100%"
                    ));
                }
            }
            file_count += 1;
        }
    }

    if file_count == 0 {
        return Err("per-file coverage report contains no files".to_owned());
    }

    Ok(())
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
                    coverage_report: None,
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
    fn coverage_and_gate_tasks_require_full_file_line_region_and_function_coverage() {
        for task in ["coverage", "gate"] {
            let args = [task.to_owned()];
            let result = dispatch(&args, Path::new("/repo"), &mut |spec| {
                assert_eq!(spec.program, "cargo");
                assert_eq!(
                    spec.args,
                    &[
                        "llvm-cov",
                        "--workspace",
                        "--all-targets",
                        "--json",
                        "--output-path",
                        "target/coverage.json",
                    ]
                );
                assert_eq!(
                    spec.coverage_report,
                    Some(Path::new("/repo/target/coverage.json").to_path_buf())
                );
                Ok(())
            });

            assert_eq!(result, Ok(()));
        }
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

    #[test]
    fn execute_command_validates_a_successful_coverage_report() {
        let report_path = std::env::temp_dir().join(format!(
            "maelstrom-concord-coverage-{}.json",
            std::process::id()
        ));
        std::fs::write(
            &report_path,
            r#"{"data":[{"files":[{"filename":"src/lib.rs","summary":{"lines":{"count":2,"covered":2},"regions":{"count":3,"covered":3},"functions":{"count":1,"covered":1}}}]}]}"#,
        )
        .expect("coverage fixture should be written");
        let mut spec = CommandSpec::new("/bin/true", &[], Path::new("."));
        spec.coverage_report = Some(report_path.clone());

        assert_eq!(execute_command(&spec), Ok(()));
        std::fs::remove_file(report_path).expect("coverage fixture should be removed");
    }

    #[test]
    fn execute_command_reports_a_missing_coverage_report() {
        let report_path = std::env::temp_dir().join(format!(
            "maelstrom-concord-missing-coverage-{}.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&report_path);
        let mut spec = CommandSpec::new("/bin/true", &[], Path::new("."));
        spec.coverage_report = Some(report_path);

        let error = execute_command(&spec).expect_err("missing report should fail");
        assert!(error.contains("could not read per-file coverage report"));
    }

    #[test]
    fn execute_command_rejects_uncovered_files_in_a_coverage_report() {
        let report_path = std::env::temp_dir().join(format!(
            "maelstrom-concord-uncovered-coverage-{}.json",
            std::process::id()
        ));
        std::fs::write(
            &report_path,
            r#"{"data":[{"files":[{"filename":"src/lib.rs","summary":{"lines":{"count":2,"covered":1},"regions":{"count":3,"covered":3},"functions":{"count":1,"covered":1}}}]}]}"#,
        )
        .expect("coverage fixture should be written");
        let mut spec = CommandSpec::new("/bin/true", &[], Path::new("."));
        spec.coverage_report = Some(report_path.clone());

        let error = execute_command(&spec).expect_err("uncovered file should fail");
        assert!(error.contains("1/2 for src/lib.rs"));
        std::fs::remove_file(report_path).expect("coverage fixture should be removed");
    }

    #[test]
    fn file_coverage_accepts_exactly_fully_covered_files() {
        let report = r#"{"data":[{"files":[{"filename":"src/lib.rs","summary":{"lines":{"count":2,"covered":2},"regions":{"count":3,"covered":3},"functions":{"count":1,"covered":1}}}]}]}"#;
        assert_eq!(super::verify_file_coverage(report), Ok(()));
    }

    #[test]
    fn file_coverage_rejects_uncovered_lines_regions_and_functions() {
        for (metric, summary, expected) in [
            (
                "line",
                "\"lines\":{\"count\":3,\"covered\":2},\"regions\":{\"count\":1,\"covered\":1},\"functions\":{\"count\":1,\"covered\":1}",
                "file lines coverage is 2/3",
            ),
            (
                "region",
                "\"lines\":{\"count\":1,\"covered\":1},\"regions\":{\"count\":3,\"covered\":2},\"functions\":{\"count\":1,\"covered\":1}",
                "file regions coverage is 2/3",
            ),
            (
                "function",
                "\"lines\":{\"count\":1,\"covered\":1},\"regions\":{\"count\":1,\"covered\":1},\"functions\":{\"count\":3,\"covered\":2}",
                "file functions coverage is 2/3",
            ),
        ] {
            let report = format!(
                r#"{{"data":[{{"files":[{{"filename":"src/lib.rs","summary":{{{summary}}}}}]}}]}}"#
            );
            let error = super::verify_file_coverage(&report).expect_err(metric);
            assert!(error.contains(expected));
        }
    }

    #[test]
    fn file_coverage_rejects_invalid_json_and_missing_data() {
        assert!(
            super::verify_file_coverage("not json")
                .expect_err("invalid JSON should fail")
                .contains("could not parse")
        );
        assert_eq!(
            super::verify_file_coverage("{}"),
            Err("per-file coverage report has no data array".to_owned())
        );
    }

    #[test]
    fn file_coverage_rejects_missing_file_arrays_and_empty_reports() {
        assert_eq!(
            super::verify_file_coverage(r#"{"data":[{}]}"#),
            Err("per-file coverage report has no files array".to_owned())
        );
        assert_eq!(
            super::verify_file_coverage(r#"{"data":[{"files":[]}] }"#),
            Err("per-file coverage report contains no files".to_owned())
        );
    }

    #[test]
    fn file_coverage_requires_total_and_covered_counts_for_each_metric() {
        for metric in ["lines", "regions", "functions"] {
            let missing_total = ["lines", "regions", "functions"]
                .map(|name| {
                    if name == metric {
                        format!(r#""{name}":{{"covered":1}}"#)
                    } else {
                        format!(r#""{name}":{{"count":1,"covered":1}}"#)
                    }
                })
                .join(",");
            let missing_total = format!(
                r#"{{"data":[{{"files":[{{"filename":"src/lib.rs","summary":{{{missing_total}}}}}]}}]}}"#
            );
            assert!(
                super::verify_file_coverage(&missing_total)
                    .expect_err("missing total should fail")
                    .contains(&format!("no {metric} count for src/lib.rs"))
            );

            let missing_covered = ["lines", "regions", "functions"]
                .map(|name| {
                    if name == metric {
                        format!(r#""{name}":{{"count":1}}"#)
                    } else {
                        format!(r#""{name}":{{"count":1,"covered":1}}"#)
                    }
                })
                .join(",");
            let missing_covered = format!(
                r#"{{"data":[{{"files":[{{"filename":"src/lib.rs","summary":{{{missing_covered}}}}}]}}]}}"#
            );
            assert!(
                super::verify_file_coverage(&missing_covered)
                    .expect_err("missing covered count should fail")
                    .contains(&format!("no covered {metric} count for src/lib.rs"))
            );
        }
    }
}
