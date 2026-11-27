use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

pub const USAGE: &str = "Usage: upstream-builder --root <coriolis-root>\n\nBuilds Alliance and Coriolis from their checked-out upstream sources.\n";

const LEGACY_C_FLAGS: &str = "-fcommon \
    -Wno-error=implicit-int -Wno-error=implicit-function-declaration \
    -Wno-error=int-conversion -Wno-error=incompatible-pointer-types \
    -Wno-error=return-mismatch -Wno-error=declaration-missing-parameter-type";

#[derive(Debug, PartialEq, Eq)]
pub struct BuildCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: PathBuf,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BuildOutput {
    pub success: bool,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

pub trait CommandRunner {
    fn run(&mut self, command: &BuildCommand) -> Result<BuildOutput, String>;
}

#[derive(Debug, Default)]
pub struct ProcessRunner;

impl CommandRunner for ProcessRunner {
    fn run(&mut self, command: &BuildCommand) -> Result<BuildOutput, String> {
        let output = Command::new(&command.program)
            .args(&command.args)
            .envs(command.env.iter().map(|(key, value)| (key, value)))
            .current_dir(&command.cwd)
            .output()
            .map_err(|error| format!("could not run {}: {error}", command.program.display()))?;

        print!("{}", String::from_utf8_lossy(&output.stdout));
        eprint!("{}", String::from_utf8_lossy(&output.stderr));

        Ok(BuildOutput {
            success: output.status.success(),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }
}

pub fn run_cli(args: &[String], runner: &mut impl CommandRunner) -> Result<(), String> {
    match args {
        [argument] if argument == "--help" || argument == "-h" => {
            println!("{USAGE}");
            Ok(())
        }
        [option, root] if option == "--root" && !root.is_empty() => {
            build_upstream(Path::new(root), runner)
        }
        [] => Err(format!("missing --root argument\n\n{USAGE}")),
        _ => Err(format!("invalid arguments\n\n{USAGE}")),
    }
}

pub fn build_upstream(root: &Path, runner: &mut impl CommandRunner) -> Result<(), String> {
    let alliance_command = alliance_command(root);
    let alliance_output = runner.run(&alliance_command)?;
    validate_alliance(
        &alliance_output,
        root.join("Linux.x86_64/Release.Shared/install/bin/druc")
            .is_file(),
    )?;

    let coriolis_output = runner.run(&coriolis_command(root, system_jobs()))?;
    if !coriolis_output.success {
        return Err(format!(
            "Coriolis build failed:\n{}{}",
            String::from_utf8_lossy(&coriolis_output.stdout),
            String::from_utf8_lossy(&coriolis_output.stderr)
        ));
    }

    Ok(())
}

fn alliance_command(root: &Path) -> BuildCommand {
    BuildCommand {
        program: PathBuf::from("bash"),
        args: vec![
            root.join("src/coriolis/bootstrap/allianceInstaller.sh")
                .display()
                .to_string(),
            "--github-runner=/opt".to_owned(),
        ],
        env: vec![
            ("CXX".to_owned(), "g++ -std=gnu++14".to_owned()),
            ("CFLAGS".to_owned(), format!("-g -O2 {LEGACY_C_FLAGS}")),
            ("CPPFLAGS".to_owned(), LEGACY_C_FLAGS.to_owned()),
            (
                "LDFLAGS".to_owned(),
                "-Wl,--copy-dt-needed-entries".to_owned(),
            ),
            ("MAKEFLAGS".to_owned(), "-k".to_owned()),
        ],
        cwd: root.join("src/coriolis"),
    }
}

// Coriolis enables -Werror=format-security for legacy calls with non-literal format strings.
fn coriolis_command(root: &Path, jobs: usize) -> BuildCommand {
    BuildCommand {
        program: PathBuf::from("python3"),
        args: vec![
            root.join("src/coriolis/bootstrap/ccb.py")
                .display()
                .to_string(),
            format!("--root={}", root.display()),
            "--project=coriolis".to_owned(),
            format!("--make=-j{jobs} install"),
        ],
        env: vec![(
            "CXXFLAGS".to_owned(),
            "-include algorithm -Wno-error=format-security".to_owned(),
        )],
        cwd: root.join("src/coriolis"),
    }
}

fn system_jobs() -> usize {
    available_jobs(thread::available_parallelism().ok().map(|jobs| jobs.get()))
}

fn available_jobs(jobs: Option<usize>) -> usize {
    jobs.unwrap_or(1)
}

fn validate_alliance(output: &BuildOutput, druc_exists: bool) -> Result<(), String> {
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let failed_targets = failed_make_targets(&log);
    let unexpected_targets = failed_targets
        .iter()
        .filter(|target| target.as_str() != "nero")
        .cloned()
        .collect::<Vec<_>>();

    if !unexpected_targets.is_empty() {
        return Err(format!(
            "Alliance build failed for non-deprecated targets: {}",
            unexpected_targets.join(", ")
        ));
    }
    if !output.success && !failed_targets.contains("nero") {
        return Err(
            "Alliance installer failed without the known deprecated nero failure".to_owned(),
        );
    }
    if !druc_exists {
        return Err("Alliance installer did not produce the required druc executable".to_owned());
    }

    Ok(())
}

fn failed_make_targets(log: &str) -> BTreeSet<String> {
    log.lines()
        .filter_map(failed_make_target)
        .filter(|target| *target != "install-recursive")
        .map(str::to_owned)
        .collect()
}

fn failed_make_target(line: &str) -> Option<&str> {
    let after_marker = line.split_once("[Makefile:")?.1;
    let (line_number, after_number) = after_marker.split_once(": ")?;
    if line_number.is_empty()
        || !line_number
            .chars()
            .all(|character| character.is_ascii_digit())
    {
        return None;
    }

    let (target, _) = after_number.split_once("] Error")?;
    Some(target)
}

#[cfg(test)]
mod tests {
    use super::{
        BuildCommand, BuildOutput, CommandRunner, ProcessRunner, USAGE, available_jobs,
        build_upstream, failed_make_targets, run_cli,
    };
    use std::collections::VecDeque;
    use std::fs;
    use std::path::{Path, PathBuf};

    use std::sync::atomic::{AtomicUsize, Ordering};

    static TEMP_SEQUENCE: AtomicUsize = AtomicUsize::new(0);

    struct FakeRunner {
        results: VecDeque<Result<BuildOutput, String>>,
        commands: Vec<BuildCommand>,
    }

    impl FakeRunner {
        fn new(results: impl IntoIterator<Item = Result<BuildOutput, String>>) -> Self {
            Self {
                results: results.into_iter().collect(),
                commands: Vec::new(),
            }
        }
    }

    impl CommandRunner for FakeRunner {
        fn run(&mut self, command: &BuildCommand) -> Result<BuildOutput, String> {
            self.commands.push(BuildCommand {
                program: command.program.clone(),
                args: command.args.clone(),
                env: command.env.clone(),
                cwd: command.cwd.clone(),
            });
            self.results
                .pop_front()
                .expect("a fake result should be configured for each command")
        }
    }

    fn output(success: bool, stdout: &str, stderr: &str) -> BuildOutput {
        BuildOutput {
            success,
            stdout: stdout.as_bytes().to_vec(),
            stderr: stderr.as_bytes().to_vec(),
        }
    }

    fn root_with_druc() -> PathBuf {
        let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "maelstrom-concord-upstream-{}-{sequence}",
            std::process::id()
        ));
        let druc = root.join("Linux.x86_64/Release.Shared/install/bin/druc");
        fs::create_dir_all(druc.parent().expect("druc has a parent")).expect("create fake root");
        fs::write(druc, b"fake executable").expect("create fake druc");
        root
    }

    fn remove_root(root: &Path) {
        fs::remove_dir_all(root).expect("remove fake root");
    }

    #[test]
    fn help_prints_usage_without_running_a_command() {
        for argument in ["--help", "-h"] {
            let args = [argument.to_owned()];
            let mut runner = FakeRunner::new([]);
            assert_eq!(run_cli(&args, &mut runner), Ok(()));
            assert!(runner.commands.is_empty());
        }
        assert!(USAGE.contains("upstream-builder --root"));
    }

    #[test]
    fn cli_rejects_missing_and_malformed_root_arguments() {
        let mut runner = FakeRunner::new([]);
        assert!(
            run_cli(&[], &mut runner)
                .unwrap_err()
                .contains("missing --root")
        );
        assert!(
            run_cli(&["--root".to_owned()], &mut runner)
                .unwrap_err()
                .contains("invalid arguments")
        );
        assert!(
            run_cli(&["--root".to_owned(), String::new()], &mut runner)
                .unwrap_err()
                .contains("invalid arguments")
        );
        assert!(
            run_cli(&["--other".to_owned(), "/tmp/root".to_owned()], &mut runner)
                .unwrap_err()
                .contains("invalid arguments")
        );
        assert!(runner.commands.is_empty());
    }

    #[test]
    fn valid_root_arguments_run_both_build_stages() {
        let root = root_with_druc();
        let args = ["--root".to_owned(), root.display().to_string()];
        let mut runner = FakeRunner::new([Ok(output(true, "", "")), Ok(output(true, "", ""))]);

        assert_eq!(run_cli(&args, &mut runner), Ok(()));
        assert_eq!(runner.commands.len(), 2);
        remove_root(&root);
    }

    #[test]
    fn successful_build_runs_the_expected_alliance_and_coriolis_commands() {
        let root = root_with_druc();
        let mut runner = FakeRunner::new([Ok(output(true, "", "")), Ok(output(true, "", ""))]);

        assert_eq!(build_upstream(&root, &mut runner), Ok(()));
        assert_eq!(runner.commands.len(), 2);

        let alliance = &runner.commands[0];
        assert_eq!(alliance.program, PathBuf::from("bash"));
        assert_eq!(
            alliance.args,
            [
                root.join("src/coriolis/bootstrap/allianceInstaller.sh")
                    .display()
                    .to_string(),
                "--github-runner=/opt".to_owned(),
            ]
        );
        assert_eq!(alliance.cwd, root.join("src/coriolis"));
        assert!(
            alliance
                .env
                .contains(&("CXX".to_owned(), "g++ -std=gnu++14".to_owned()))
        );
        assert!(
            alliance
                .env
                .contains(&("MAKEFLAGS".to_owned(), "-k".to_owned()))
        );
        assert!(
            alliance
                .env
                .iter()
                .any(|(key, value)| { key == "CPPFLAGS" && value.contains("-fcommon") })
        );

        let coriolis = &runner.commands[1];
        assert_eq!(coriolis.program, PathBuf::from("python3"));
        assert_eq!(coriolis.cwd, root.join("src/coriolis"));
        assert_eq!(
            coriolis.args[0],
            root.join("src/coriolis/bootstrap/ccb.py")
                .display()
                .to_string()
        );
        assert_eq!(coriolis.args[1], format!("--root={}", root.display()));
        assert_eq!(coriolis.args[2], "--project=coriolis");
        assert!(coriolis.args[3].starts_with("--make=-j"));
        assert!(coriolis.args[3].ends_with(" install"));
        assert_eq!(
            coriolis.env,
            [(
                "CXXFLAGS".to_owned(),
                "-include algorithm -Wno-error=format-security".to_owned()
            )]
        );
        remove_root(&root);
    }

    #[test]
    fn the_only_allowed_alliance_failure_is_deprecated_nero() {
        let root = root_with_druc();
        let mut runner = FakeRunner::new([
            Ok(output(
                false,
                "[Makefile:28: nero] Error 1\n[Makefile:1: install-recursive] Error 1\n",
                "",
            )),
            Ok(output(true, "", "")),
        ]);

        assert_eq!(build_upstream(&root, &mut runner), Ok(()));
        assert_eq!(runner.commands.len(), 2);
        remove_root(&root);
    }

    #[test]
    fn non_deprecated_alliance_target_failure_stops_before_coriolis() {
        let root = root_with_druc();
        let mut runner = FakeRunner::new([Ok(output(
            false,
            "[Makefile:42: druc] Error 1\n[Makefile:1: install-recursive] Error 1\n",
            "",
        ))]);

        let error = build_upstream(&root, &mut runner).unwrap_err();
        assert!(error.contains("non-deprecated targets: druc"));
        assert_eq!(runner.commands.len(), 1);
        remove_root(&root);
    }

    #[test]
    fn alliance_failure_without_a_make_target_is_not_ignored() {
        let root = root_with_druc();
        let mut runner = FakeRunner::new([Ok(output(false, "installer stopped early", ""))]);

        let error = build_upstream(&root, &mut runner).unwrap_err();
        assert!(error.contains("without the known deprecated nero failure"));
        assert_eq!(runner.commands.len(), 1);
        remove_root(&root);
    }

    #[test]
    fn alliance_success_still_requires_the_druc_executable() {
        let root = std::env::temp_dir().join(format!(
            "maelstrom-concord-missing-druc-{}",
            std::process::id()
        ));
        fs::create_dir_all(&root).expect("create root without druc");
        let mut runner = FakeRunner::new([Ok(output(true, "", ""))]);

        let error = build_upstream(&root, &mut runner).unwrap_err();
        assert!(error.contains("did not produce the required druc"));
        assert_eq!(runner.commands.len(), 1);
        remove_root(&root);
    }

    #[test]
    fn runner_start_failure_is_returned_without_running_coriolis() {
        let root = root_with_druc();
        let mut runner = FakeRunner::new([Err("installer could not start".to_owned())]);

        assert_eq!(
            build_upstream(&root, &mut runner),
            Err("installer could not start".to_owned())
        );
        assert_eq!(runner.commands.len(), 1);
        remove_root(&root);
    }

    #[test]
    fn coriolis_failure_includes_its_captured_output() {
        let root = root_with_druc();
        let mut runner = FakeRunner::new([
            Ok(output(true, "", "")),
            Ok(output(false, "build stdout", "build stderr")),
        ]);

        let error = build_upstream(&root, &mut runner).unwrap_err();
        assert!(error.contains("Coriolis build failed"));
        assert!(error.contains("build stdout"));
        assert!(error.contains("build stderr"));
        remove_root(&root);
    }

    #[test]
    fn coriolis_start_failure_is_returned() {
        let root = root_with_druc();
        let mut runner = FakeRunner::new([
            Ok(output(true, "", "")),
            Err("Coriolis could not start".to_owned()),
        ]);

        assert_eq!(
            build_upstream(&root, &mut runner),
            Err("Coriolis could not start".to_owned())
        );
        remove_root(&root);
    }

    #[test]
    fn make_failure_parser_ignores_unrelated_and_malformed_lines() {
        let targets = failed_make_targets(
            "plain error\n[Makefile:x: fake] Error 1\n[Makefile:2 missing-colon] Error 1\n[Makefile:3: no-error-marker]\n[Makefile:4: compile] Error 1\n[Makefile:7: install-recursive] Error 1\n",
        );
        assert_eq!(targets, ["compile".to_owned()].into_iter().collect());
    }

    #[test]
    fn process_runner_reports_success_failure_and_start_errors() {
        let mut runner = ProcessRunner;
        let success = BuildCommand {
            program: PathBuf::from("/bin/true"),
            args: Vec::new(),
            env: vec![("MAELSTROM_TEST".to_owned(), "1".to_owned())],
            cwd: PathBuf::from("."),
        };
        assert!(runner.run(&success).expect("run true").success);

        let failure = BuildCommand {
            program: PathBuf::from("/bin/false"),
            ..success
        };
        assert!(!runner.run(&failure).expect("run false").success);

        let missing = BuildCommand {
            program: PathBuf::from("/definitely/not/a/command"),
            args: Vec::new(),
            env: Vec::new(),
            cwd: PathBuf::from("."),
        };
        assert!(runner.run(&missing).unwrap_err().contains("could not run"));
    }

    #[test]
    fn job_count_uses_one_when_parallelism_is_unknown() {
        assert_eq!(available_jobs(None), 1);
        assert_eq!(available_jobs(Some(8)), 8);
    }

    #[test]
    fn alliance_command_runs_the_script_with_bash_from_the_environment() {
        let root = Path::new("/root-that-does-not-exist");
        let command = super::alliance_command(root);
        assert_eq!(command.program, PathBuf::from("bash"));
        assert_eq!(
            command.args[0],
            root.join("src/coriolis/bootstrap/allianceInstaller.sh")
                .display()
                .to_string()
        );
        assert_eq!(command.args[1], "--github-runner=/opt");
    }
}
