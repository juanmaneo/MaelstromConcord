use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};

#[cfg(unix)]
use std::os::unix::process::CommandExt;

/// A parsed Alliance filter command.
///
/// Alliance's `decompfilter` returns the executable path separately from the child argument
/// vector: `execvp` uses the full path to locate the executable, while `argv[0]` is its basename.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MbkFilterCommand {
    /// Executable path passed to `execvp`.
    pub executable: String,
    /// Value supplied as the child process's `argv[0]`.
    pub argv0: String,
    /// Remaining arguments, split on literal ASCII spaces.
    pub arguments: Vec<String>,
}

/// Parses a filter command using Alliance `decompfilter` tokenization.
///
/// Leading, trailing, and repeated literal spaces are ignored. Tabs and other whitespace are
/// ordinary token contents, and shell quoting/escaping is not interpreted. An embedded NUL ends
/// the input, matching the C-string API. `None` represents Alliance's null result for an empty or
/// all-space command.
#[must_use]
pub fn decompose_filter(filter: &str) -> Option<MbkFilterCommand> {
    let filter = filter.split('\0').next().unwrap_or_default();
    let mut tokens = filter.split(' ').filter(|token| !token.is_empty());
    let executable = tokens.next()?.to_owned();
    let argv0 = executable
        .rsplit_once('/')
        .map_or(executable.as_str(), |(_, basename)| basename)
        .to_owned();
    let arguments = tokens.map(str::to_owned).collect();

    Some(MbkFilterCommand {
        executable,
        argv0,
        arguments,
    })
}

enum MbkFilterStream {
    Reader(ChildStdout),
    Writer(ChildStdin),
}

enum MbkFilterDirection {
    Reader,
    Writer,
}

/// An owned pipe to an Alliance-style filter process.
///
/// For mode `'w'`, this type implements [`Write`]: bytes written to it become the filter's
/// standard input, and the filter's standard output is written to `filename`. Every other mode
/// follows the Oracle's read path: this type implements [`Read`], with `filename` connected to
/// the filter's standard input and the filter's standard output returned to the caller.
///
/// Call [`finish`](Self::finish) to close the pipe and collect the filter's exit status. Dropping
/// an unfinished pipe closes its stream, kills the filter if it is still running, and waits for
/// it so no child process is left unreaped.
pub struct MbkFilterPipe {
    child: Option<Child>,
    stream: Option<MbkFilterStream>,
}

/// Opens a file through an Alliance-style filter, equivalent to `mbkpopen`.
///
/// Alliance splits `filter` on literal spaces without shell processing. An empty filter is
/// rejected with [`io::ErrorKind::InvalidInput`]. File, command-spawn, and unsupported OS errors
/// are returned instead of terminating the process as the C implementation does.
pub fn mbkpopen(filename: impl AsRef<Path>, filter: &str, mode: char) -> io::Result<MbkFilterPipe> {
    let filter = decompose_filter(filter)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "filter command is empty"))?;

    let mut command = Command::new(&filter.executable);
    command.args(&filter.arguments);
    #[cfg(unix)]
    command.arg0(&filter.argv0);

    let direction = if mode == 'w' {
        let output = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(filename)?;
        command.stdin(Stdio::piped()).stdout(Stdio::from(output));
        MbkFilterDirection::Writer
    } else {
        let input = File::open(filename)?;
        command.stdin(Stdio::from(input)).stdout(Stdio::piped());
        MbkFilterDirection::Reader
    };

    let mut child = command.spawn()?;
    let stream = match direction {
        MbkFilterDirection::Writer => match child.stdin.take() {
            Some(stdin) => MbkFilterStream::Writer(stdin),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::Error::other("filter process stdin was not piped"));
            }
        },
        MbkFilterDirection::Reader => match child.stdout.take() {
            Some(stdout) => MbkFilterStream::Reader(stdout),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(io::Error::other("filter process stdout was not piped"));
            }
        },
    };

    Ok(MbkFilterPipe {
        child: Some(child),
        stream: Some(stream),
    })
}

impl MbkFilterPipe {
    /// Closes the stream and waits for the filter, returning its exit status.
    pub fn finish(mut self) -> io::Result<ExitStatus> {
        self.stream.take();
        let status = self
            .child
            .as_mut()
            .expect("filter child is available until finish")
            .wait();
        if status.is_ok() {
            self.child.take();
        }
        status
    }
}

impl Read for MbkFilterPipe {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.stream.as_mut() {
            Some(MbkFilterStream::Reader(stream)) => stream.read(buffer),
            Some(MbkFilterStream::Writer(_)) => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "write-mode filter pipe cannot be read",
            )),
            None => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "filter pipe is closed",
            )),
        }
    }
}

impl Write for MbkFilterPipe {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self.stream.as_mut() {
            Some(MbkFilterStream::Writer(stream)) => stream.write(buffer),
            Some(MbkFilterStream::Reader(_)) => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "read-mode filter pipe cannot be written",
            )),
            None => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "filter pipe is closed",
            )),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.stream.as_mut() {
            Some(MbkFilterStream::Writer(stream)) => stream.flush(),
            Some(MbkFilterStream::Reader(_)) => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "read-mode filter pipe cannot be flushed as a writer",
            )),
            None => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "filter pipe is closed",
            )),
        }
    }
}

impl Drop for MbkFilterPipe {
    fn drop(&mut self) {
        self.stream.take();
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MbkFilterCommand, decompose_filter};

    #[cfg(unix)]
    use super::mbkpopen;

    #[test]
    fn parses_executable_basename_and_arguments_in_alliance_order() {
        assert_eq!(
            decompose_filter("  /usr/local/bin/filter  --decode input  "),
            Some(MbkFilterCommand {
                executable: "/usr/local/bin/filter".to_owned(),
                argv0: "filter".to_owned(),
                arguments: vec!["--decode".to_owned(), "input".to_owned()],
            })
        );

        assert_eq!(
            decompose_filter("filter --decode"),
            Some(MbkFilterCommand {
                executable: "filter".to_owned(),
                argv0: "filter".to_owned(),
                arguments: vec!["--decode".to_owned()],
            })
        );
    }

    #[test]
    fn splits_only_literal_spaces_and_does_not_process_shell_quotes() {
        assert_eq!(
            decompose_filter("filter\t--mode 'fast mode'"),
            Some(MbkFilterCommand {
                executable: "filter\t--mode".to_owned(),
                argv0: "filter\t--mode".to_owned(),
                arguments: vec!["'fast".to_owned(), "mode'".to_owned()],
            })
        );
    }

    #[test]
    fn empty_and_nul_terminated_commands_match_c_string_behavior() {
        assert_eq!(decompose_filter(""), None);
        assert_eq!(decompose_filter("   "), None);
        assert_eq!(
            decompose_filter("filter\0 ignored"),
            decompose_filter("filter")
        );
    }

    #[cfg(unix)]
    #[test]
    fn mbkpopen_reads_filter_output_and_reports_successful_exit() {
        use std::fs;
        use std::io::Read;

        let path = temporary_test_file();
        let input = b"filter input bytes\n";
        fs::write(&path, input).unwrap();

        let mut pipe = mbkpopen(&path, "cat", 'r').unwrap();
        let mut output = Vec::new();
        pipe.read_to_end(&mut output).unwrap();
        let status = pipe.finish().unwrap();

        assert!(status.success());
        assert_eq!(output, input);
        fs::remove_file(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn mbkpopen_writes_filter_input_to_file_and_reports_exit() {
        use std::fs;
        use std::io::Write;

        let path = temporary_test_file();
        let mut pipe = mbkpopen(&path, "cat", 'w').unwrap();
        pipe.write_all(b"filtered output bytes\n").unwrap();
        let status = pipe.finish().unwrap();

        assert!(status.success());
        assert_eq!(fs::read(&path).unwrap(), b"filtered output bytes\n");
        fs::remove_file(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn mbkpopen_rejects_an_empty_filter_as_invalid_input() {
        let error = match mbkpopen("unused", "  ", 'r') {
            Ok(_) => panic!("empty filter should be rejected"),
            Err(error) => error,
        };
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
    }

    #[cfg(unix)]
    fn temporary_test_file() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};

        static NEXT_FILE_ID: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT_FILE_ID.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("concord-mbkpopen-{}-{id}", std::process::id()))
    }
}
