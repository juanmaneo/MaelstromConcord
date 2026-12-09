use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};

pub use super::child_process::{MbkChildId, MbkChildRegistry, MbkTrackChildError};
use super::environment::{MbkFileTraceMode, MbkLibrarySettings, MbkStringSettings, candidate_path};

#[cfg(unix)]
use std::os::unix::ffi::{OsStrExt, OsStringExt};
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

struct MbkOsFilterCommand {
    executable: OsString,
    argv0: OsString,
    arguments: Vec<OsString>,
}

#[cfg(unix)]
fn decompose_filter_os(filter: &OsStr) -> Option<MbkOsFilterCommand> {
    let bytes = filter.as_bytes().split(|byte| *byte == 0).next()?;
    let mut tokens = bytes
        .split(|byte| *byte == b' ')
        .filter(|token| !token.is_empty());
    let executable = OsString::from_vec(tokens.next()?.to_vec());
    let argv0 = OsString::from_vec(
        executable
            .as_os_str()
            .as_bytes()
            .rsplit(|byte| *byte == b'/')
            .next()
            .unwrap_or_default()
            .to_vec(),
    );
    let arguments = tokens
        .map(|token| OsString::from_vec(token.to_vec()))
        .collect();

    Some(MbkOsFilterCommand {
        executable,
        argv0,
        arguments,
    })
}

#[cfg(not(unix))]
fn decompose_filter_os(filter: &OsStr) -> Option<MbkOsFilterCommand> {
    let parsed = decompose_filter(&filter.to_string_lossy())?;
    Some(MbkOsFilterCommand {
        executable: OsString::from(parsed.executable),
        argv0: OsString::from(parsed.argv0),
        arguments: parsed.arguments.into_iter().map(OsString::from).collect(),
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
    mbkpopen_os(filename, OsStr::new(filter), mode)
}

fn mbkpopen_os(
    filename: impl AsRef<Path>,
    filter: &OsStr,
    mode: char,
) -> io::Result<MbkFilterPipe> {
    let filter = decompose_filter_os(filter)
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

enum MbkOpenBackend {
    File(File),
    Filter(MbkFilterPipe),
}

/// An owned file opened using Alliance library and filter search rules.
///
/// The value implements [`Read`] and [`Write`]; the operation supported depends on its open mode.
/// Call [`finish`](Self::finish) to close it and collect a filter's exit status, if applicable.
/// The selected path and whether the file is filtered are stored on the handle rather than in
/// Alliance's process-global last-open metadata. Dropping a filtered writer closes its input
/// normally so the filter can finish. Dropping an unfinished filtered reader terminates and reaps
/// its filter through [`MbkFilterPipe`] cleanup.
pub struct MbkOpenFile {
    backend: Option<MbkOpenBackend>,
    writing: bool,
    path: PathBuf,
    filtered: bool,
}

/// Opens a library file using Alliance `mbkfopen` search and filter rules.
///
/// Read mode searches the working library followed by catalog libraries, trying the plain file
/// before its filtered-suffix variant in each directory. Write mode writes only in the working
/// library. Input/output filters are used only when both the corresponding filter command and
/// suffix are configured. Trace behavior is read from `MBK_TRACE_FILE`. `None` means that no
/// readable candidate was found; invalid modes and operating-system errors are returned rather
/// than terminating the process.
pub fn mbkfopen(
    libraries: &MbkLibrarySettings,
    string_settings: &MbkStringSettings,
    name: &OsStr,
    extension: Option<&OsStr>,
    mode: char,
) -> io::Result<Option<MbkOpenFile>> {
    let stdout = io::stdout();
    let stderr = io::stderr();
    let mut stdout = stdout.lock();
    let mut stderr = stderr.lock();
    let mut trace = MbkFopenTrace::new(
        MbkFileTraceMode::from_environment(),
        &mut stdout,
        &mut stderr,
    );
    mbkfopen_with_trace(
        libraries,
        string_settings,
        name,
        extension,
        mode,
        &mut trace,
    )
}

/// `mbkfopen` with an explicit trace mode and output sinks.
///
/// This is useful when the Alliance environment is represented by explicit settings or when
/// callers need to capture trace and warning output. `Always`, `Successful`, and `Verbose` match
/// the corresponding `MBK_TRACE_FILE` modes; warning messages are emitted regardless of mode.
pub fn mbkfopen_with_trace(
    libraries: &MbkLibrarySettings,
    string_settings: &MbkStringSettings,
    name: &OsStr,
    extension: Option<&OsStr>,
    mode: char,
    trace: &mut MbkFopenTrace<'_>,
) -> io::Result<Option<MbkOpenFile>> {
    let result = match mode {
        'r' => mbkfopen_read(libraries, string_settings, name, extension, trace),
        'w' => mbkfopen_write(libraries, string_settings, name, extension, trace),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "mbkfopen mode must be 'r' or 'w'",
        )),
    };
    let opened_path = result
        .as_ref()
        .ok()
        .and_then(Option::as_ref)
        .map(|file| file.path.as_path());
    trace.complete(name, extension, mode, opened_path)?;
    result
}

/// Trace and warning output sinks for an `mbkfopen` operation.
pub struct MbkFopenTrace<'a> {
    mode: MbkFileTraceMode,
    stdout: &'a mut dyn Write,
    stderr: &'a mut dyn Write,
}

impl<'a> MbkFopenTrace<'a> {
    /// Creates an output context with the requested Alliance trace mode.
    #[must_use]
    pub fn new(
        mode: MbkFileTraceMode,
        stdout: &'a mut impl Write,
        stderr: &'a mut impl Write,
    ) -> Self {
        Self {
            mode,
            stdout,
            stderr,
        }
    }

    fn attempt(
        &mut self,
        name: &OsStr,
        extension: Option<&OsStr>,
        mode: char,
        path: &Path,
        opened: bool,
    ) -> io::Result<()> {
        if self.mode == MbkFileTraceMode::Verbose {
            writeln!(
                self.stdout,
                "--- mbk --- mbkfopen {} : {}, ({},{},{})",
                if opened { "ok" } else { "FAILED" },
                path.display(),
                name.to_string_lossy(),
                extension.unwrap_or(OsStr::new("")).to_string_lossy(),
                mode,
            )?;
        }
        Ok(())
    }

    fn complete(
        &mut self,
        name: &OsStr,
        extension: Option<&OsStr>,
        mode: char,
        opened_path: Option<&Path>,
    ) -> io::Result<()> {
        if self.mode == MbkFileTraceMode::Always
            || (self.mode == MbkFileTraceMode::Successful && opened_path.is_some())
        {
            self.stdout.flush()?;
            writeln!(
                self.stderr,
                "*** mbkfopen( \"{}\", \"{}\", \"{}\" ) -> {}",
                name.to_string_lossy(),
                extension.unwrap_or(OsStr::new("")).to_string_lossy(),
                mode,
                opened_path.map_or_else(|| "FAILED".to_owned(), |path| path.display().to_string()),
            )?;
        }
        Ok(())
    }

    fn warn_filtered_copy_ignored(&mut self, path: &Path) -> io::Result<()> {
        self.stdout.flush()?;
        writeln!(
            self.stderr,
            "*** mbk warning : file {} also exist it will be ignored",
            path.display(),
        )?;
        self.stderr.flush()
    }

    fn warn_plain_copy_deleted(&mut self, path: &Path) -> io::Result<()> {
        self.stdout.flush()?;
        writeln!(
            self.stderr,
            "*** mbk warning : file {} already exist in the drive directory",
            path.display(),
        )?;
        writeln!(self.stderr, "it will be deleted")?;
        self.stderr.flush()
    }
}

fn mbkfopen_read(
    libraries: &MbkLibrarySettings,
    string_settings: &MbkStringSettings,
    name: &OsStr,
    extension: Option<&OsStr>,
    trace: &mut MbkFopenTrace<'_>,
) -> io::Result<Option<MbkOpenFile>> {
    let directories = std::iter::once(libraries.work_library.as_path()).chain(
        libraries
            .catalog_libraries
            .iter()
            .map(|path| path.as_path()),
    );
    let filtered = string_settings
        .input_filter
        .as_deref()
        .zip(string_settings.filter_suffix.as_deref());

    for directory in directories {
        let plain_path = candidate_path(directory, name, extension, None);
        let plain_file = File::open(&plain_path);
        trace.attempt(name, extension, 'r', &plain_path, plain_file.is_ok())?;
        if let Ok(file) = plain_file {
            if let Some((_, suffix)) = filtered {
                let filtered_path = candidate_path(directory, name, extension, Some(suffix));
                if File::open(&filtered_path).is_ok() {
                    trace.warn_filtered_copy_ignored(&filtered_path)?;
                }
            }
            return Ok(Some(MbkOpenFile {
                backend: Some(MbkOpenBackend::File(file)),
                writing: false,
                path: plain_path,
                filtered: false,
            }));
        }

        if let Some((filter, suffix)) = filtered {
            let filtered_path = candidate_path(directory, name, extension, Some(suffix));
            let pipe_result = if File::open(&filtered_path).is_ok() {
                Some(mbkpopen_os(&filtered_path, filter, 'r'))
            } else {
                None
            };
            let opened = matches!(&pipe_result, Some(Ok(_)));
            trace.attempt(name, extension, 'r', &filtered_path, opened)?;
            match pipe_result {
                Some(Ok(pipe)) => {
                    return Ok(Some(MbkOpenFile {
                        backend: Some(MbkOpenBackend::Filter(pipe)),
                        writing: false,
                        path: filtered_path,
                        filtered: true,
                    }));
                }
                Some(Err(error)) if error.kind() == io::ErrorKind::NotFound => {}
                Some(Err(error)) => return Err(error),
                None => {}
            }
        }
    }

    Ok(None)
}

fn mbkfopen_write(
    libraries: &MbkLibrarySettings,
    string_settings: &MbkStringSettings,
    name: &OsStr,
    extension: Option<&OsStr>,
    trace: &mut MbkFopenTrace<'_>,
) -> io::Result<Option<MbkOpenFile>> {
    let plain_path = candidate_path(&libraries.work_library, name, extension, None);

    if let Some((filter, suffix)) = string_settings
        .output_filter
        .as_deref()
        .zip(string_settings.filter_suffix.as_deref())
    {
        let filtered_path = candidate_path(&libraries.work_library, name, extension, Some(suffix));
        let pipe_result = mbkpopen_os(&filtered_path, filter, 'w');
        trace.attempt(name, extension, 'w', &filtered_path, pipe_result.is_ok())?;

        if File::open(&plain_path).is_ok() {
            trace.warn_plain_copy_deleted(&plain_path)?;
            let _ = fs::remove_file(&plain_path);
        }

        return pipe_result.map(|pipe| {
            Some(MbkOpenFile {
                backend: Some(MbkOpenBackend::Filter(pipe)),
                writing: true,
                path: filtered_path,
                filtered: true,
            })
        });
    }

    let file_result = File::create(&plain_path);
    trace.attempt(name, extension, 'w', &plain_path, file_result.is_ok())?;
    file_result.map(|file| {
        Some(MbkOpenFile {
            backend: Some(MbkOpenBackend::File(file)),
            writing: true,
            path: plain_path,
            filtered: false,
        })
    })
}

impl MbkOpenFile {
    /// Returns the path selected by Alliance's library and filter search rules.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns whether the selected file was opened through an input or output filter.
    #[must_use]
    pub const fn is_filtered(&self) -> bool {
        self.filtered
    }

    /// Closes the file and returns a child filter's exit status, if this file was filtered.
    pub fn finish(mut self) -> io::Result<Option<ExitStatus>> {
        match self.backend.take() {
            Some(MbkOpenBackend::File(mut file)) => {
                if self.writing {
                    file.flush()?;
                }
                Ok(None)
            }
            Some(MbkOpenBackend::Filter(pipe)) => pipe.finish().map(Some),
            None => Ok(None),
        }
    }
}

impl Read for MbkOpenFile {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.backend.as_mut() {
            Some(MbkOpenBackend::File(file)) => file.read(buffer),
            Some(MbkOpenBackend::Filter(pipe)) => pipe.read(buffer),
            None => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "MBK file is closed",
            )),
        }
    }
}

impl Write for MbkOpenFile {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self.backend.as_mut() {
            Some(MbkOpenBackend::File(file)) => file.write(buffer),
            Some(MbkOpenBackend::Filter(pipe)) => pipe.write(buffer),
            None => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "MBK file is closed",
            )),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self.backend.as_mut() {
            Some(MbkOpenBackend::File(file)) => file.flush(),
            Some(MbkOpenBackend::Filter(pipe)) => pipe.flush(),
            None => Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "MBK file is closed",
            )),
        }
    }
}

impl Drop for MbkOpenFile {
    fn drop(&mut self) {
        match self.backend.take() {
            Some(MbkOpenBackend::Filter(pipe)) if self.writing => {
                let _ = pipe.finish();
            }
            Some(MbkOpenBackend::Filter(pipe)) => drop(pipe),
            Some(MbkOpenBackend::File(file)) => drop(file),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        MbkFileTraceMode, MbkFilterCommand, MbkFopenTrace, MbkLibrarySettings, MbkStringSettings,
        decompose_filter, mbkfopen, mbkfopen_with_trace, mbkpopen,
    };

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
    #[test]
    fn mbkfopen_prefers_working_plain_files_and_searches_catalogs_in_order() {
        use std::ffi::{OsStr, OsString};
        use std::fs;
        use std::io::Read;

        let work = temporary_test_directory();
        let first_catalog = work.join("first");
        let second_catalog = work.join("second");
        fs::create_dir(&first_catalog).unwrap();
        fs::create_dir(&second_catalog).unwrap();
        fs::write(work.join("cell.vst"), b"working plain").unwrap();
        fs::write(work.join("cell.vst.gz"), b"ignored filtered").unwrap();
        fs::write(first_catalog.join("catalog.vst"), b"first catalog").unwrap();
        fs::write(second_catalog.join("catalog.vst"), b"second catalog").unwrap();

        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: vec![first_catalog.clone(), second_catalog.clone()],
            catalog_name: OsString::from("CATAL"),
        };
        let filters = MbkStringSettings {
            input_filter: Some(OsString::from("cat")),
            filter_suffix: Some(OsString::from(".gz")),
            ..MbkStringSettings::default()
        };

        let mut opened = mbkfopen(
            &libraries,
            &filters,
            OsStr::new("cell"),
            Some(OsStr::new("vst")),
            'r',
        )
        .unwrap()
        .unwrap();
        let mut output = Vec::new();
        opened.read_to_end(&mut output).unwrap();
        assert_eq!(output, b"working plain");
        assert_eq!(opened.path(), work.join("cell.vst").as_path());
        assert!(!opened.is_filtered());
        assert_eq!(opened.finish().unwrap(), None);

        let mut opened = mbkfopen(
            &libraries,
            &filters,
            OsStr::new("catalog"),
            Some(OsStr::new("vst")),
            'r',
        )
        .unwrap()
        .unwrap();
        output.clear();
        opened.read_to_end(&mut output).unwrap();
        assert_eq!(opened.finish().unwrap(), None);
        assert_eq!(output, b"first catalog");
        fs::remove_dir_all(work).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn mbkfopen_reads_filtered_working_file_before_catalog_plain_file() {
        use std::ffi::{OsStr, OsString};
        use std::fs;
        use std::io::Read;

        let work = temporary_test_directory();
        let catalog = work.join("catalog");
        fs::create_dir(&catalog).unwrap();
        fs::write(work.join("cell.vst.gz"), b"working filtered").unwrap();
        fs::write(catalog.join("cell.vst"), b"catalog plain").unwrap();

        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: vec![catalog],
            catalog_name: OsString::from("CATAL"),
        };
        let filters = MbkStringSettings {
            input_filter: Some(OsString::from("cat")),
            filter_suffix: Some(OsString::from(".gz")),
            ..MbkStringSettings::default()
        };

        let mut opened = mbkfopen(
            &libraries,
            &filters,
            OsStr::new("cell"),
            Some(OsStr::new("vst")),
            'r',
        )
        .unwrap()
        .unwrap();
        let mut output = Vec::new();
        opened.read_to_end(&mut output).unwrap();
        assert_eq!(output, b"working filtered");
        assert_eq!(opened.path(), work.join("cell.vst.gz").as_path());
        assert!(opened.is_filtered());
        let status = opened.finish().unwrap().unwrap();

        assert!(status.success());
        fs::remove_dir_all(work).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn mbkfopen_executes_non_utf8_filter_commands() {
        use std::ffi::{OsStr, OsString};
        use std::fs;
        use std::io::Read;
        use std::os::unix::ffi::OsStringExt;
        use std::os::unix::fs::PermissionsExt;

        let work = temporary_test_directory();
        let filter_name = OsString::from_vec(b"filter-\xff".to_vec());
        let filter_path = work.join(filter_name);
        fs::write(&filter_path, b"#!/bin/sh\ncat\n").unwrap();
        fs::set_permissions(&filter_path, fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(work.join("cell.vst.gz"), b"non-UTF-8 filter works").unwrap();
        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: Vec::new(),
            catalog_name: OsString::from("CATAL"),
        };
        let filters = MbkStringSettings {
            input_filter: Some(filter_path.as_os_str().to_os_string()),
            filter_suffix: Some(OsString::from(".gz")),
            ..MbkStringSettings::default()
        };
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut opened = {
            let mut trace =
                MbkFopenTrace::new(MbkFileTraceMode::Disabled, &mut stdout, &mut stderr);
            mbkfopen_with_trace(
                &libraries,
                &filters,
                OsStr::new("cell"),
                Some(OsStr::new("vst")),
                'r',
                &mut trace,
            )
            .unwrap()
            .unwrap()
        };
        let mut contents = Vec::new();
        opened.read_to_end(&mut contents).unwrap();
        assert_eq!(contents, b"non-UTF-8 filter works");
        assert!(opened.finish().unwrap().unwrap().success());
        fs::remove_dir_all(work).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn mbkfopen_writes_filtered_files_and_removes_plain_working_copy() {
        use std::ffi::{OsStr, OsString};
        use std::fs;
        use std::io::Write;

        let work = temporary_test_directory();
        fs::write(work.join("cell.vst"), b"stale plain").unwrap();
        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: Vec::new(),
            catalog_name: OsString::from("CATAL"),
        };
        let filters = MbkStringSettings {
            output_filter: Some(OsString::from("cat")),
            filter_suffix: Some(OsString::from(".gz")),
            ..MbkStringSettings::default()
        };

        let mut opened = mbkfopen(
            &libraries,
            &filters,
            OsStr::new("cell"),
            Some(OsStr::new("vst")),
            'w',
        )
        .unwrap()
        .unwrap();
        opened.write_all(b"new filtered data").unwrap();
        assert_eq!(opened.path(), work.join("cell.vst.gz").as_path());
        assert!(opened.is_filtered());
        assert!(opened.finish().unwrap().unwrap().success());

        assert!(!work.join("cell.vst").exists());
        assert_eq!(
            fs::read(work.join("cell.vst.gz")).unwrap(),
            b"new filtered data"
        );

        let mut dropped = mbkfopen(&libraries, &filters, OsStr::new("drop"), None, 'w')
            .unwrap()
            .unwrap();
        dropped.write_all(b"closed on drop").unwrap();
        drop(dropped);
        assert_eq!(fs::read(work.join("drop.gz")).unwrap(), b"closed on drop");
        fs::remove_dir_all(work).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn mbkfopen_verbose_trace_reports_attempts_and_plain_copy_warning() {
        use std::ffi::{OsStr, OsString};
        use std::fs;
        use std::io::Read;

        let work = temporary_test_directory();
        let plain_path = work.join("cell.vst");
        let filtered_path = work.join("cell.vst.gz");
        fs::write(&plain_path, b"plain takes precedence").unwrap();
        fs::write(&filtered_path, b"filtered is ignored").unwrap();
        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: Vec::new(),
            catalog_name: OsString::from("CATAL"),
        };
        let filters = MbkStringSettings {
            input_filter: Some(OsString::from("cat")),
            filter_suffix: Some(OsString::from(".gz")),
            ..MbkStringSettings::default()
        };
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut opened = {
            let mut trace = MbkFopenTrace::new(MbkFileTraceMode::Verbose, &mut stdout, &mut stderr);
            mbkfopen_with_trace(
                &libraries,
                &filters,
                OsStr::new("cell"),
                Some(OsStr::new("vst")),
                'r',
                &mut trace,
            )
            .unwrap()
            .unwrap()
        };
        assert_eq!(opened.path(), plain_path.as_path());
        assert!(!opened.is_filtered());
        let mut contents = Vec::new();
        opened.read_to_end(&mut contents).unwrap();
        assert_eq!(contents, b"plain takes precedence");
        opened.finish().unwrap();

        assert_eq!(
            String::from_utf8(stdout).unwrap(),
            format!(
                "--- mbk --- mbkfopen ok : {}, (cell,vst,r)\n",
                plain_path.display()
            )
        );
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            format!(
                "*** mbk warning : file {} also exist it will be ignored\n",
                filtered_path.display()
            )
        );
        fs::remove_dir_all(work).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn mbkfopen_regular_trace_modes_match_alliance_success_filtering() {
        use std::ffi::{OsStr, OsString};
        use std::fs;

        let work = temporary_test_directory();
        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: Vec::new(),
            catalog_name: OsString::from("CATAL"),
        };
        let filters = MbkStringSettings::default();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();

        {
            let mut trace = MbkFopenTrace::new(MbkFileTraceMode::Always, &mut stdout, &mut stderr);
            assert!(
                mbkfopen_with_trace(
                    &libraries,
                    &filters,
                    OsStr::new("missing"),
                    None,
                    'r',
                    &mut trace,
                )
                .unwrap()
                .is_none()
            );
        }
        assert!(stdout.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&stderr).to_string(),
            r#"*** mbkfopen( "missing", "", "r" ) -> FAILED
"#
        );

        stdout.clear();
        stderr.clear();
        {
            let mut trace =
                MbkFopenTrace::new(MbkFileTraceMode::Successful, &mut stdout, &mut stderr);
            assert!(
                mbkfopen_with_trace(
                    &libraries,
                    &filters,
                    OsStr::new("missing"),
                    None,
                    'r',
                    &mut trace,
                )
                .unwrap()
                .is_none()
            );
        }
        assert!(stderr.is_empty());

        let opened_path = work.join("cell");
        fs::write(&opened_path, b"present").unwrap();
        let opened = {
            let mut trace =
                MbkFopenTrace::new(MbkFileTraceMode::Successful, &mut stdout, &mut stderr);
            mbkfopen_with_trace(
                &libraries,
                &filters,
                OsStr::new("cell"),
                None,
                'r',
                &mut trace,
            )
            .unwrap()
            .unwrap()
        };
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            format!(
                r#"*** mbkfopen( "cell", "", "r" ) -> {}
"#,
                opened_path.display()
            )
        );
        opened.finish().unwrap();
        fs::remove_dir_all(work).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn mbkfopen_writes_plain_files_and_reports_missing_or_invalid_requests() {
        use std::ffi::{OsStr, OsString};
        use std::fs;
        use std::io::Write;

        let work = temporary_test_directory();
        let libraries = MbkLibrarySettings {
            work_library: work.clone(),
            catalog_libraries: Vec::new(),
            catalog_name: OsString::from("CATAL"),
        };
        let filters = MbkStringSettings::default();

        assert!(
            mbkfopen(&libraries, &filters, OsStr::new("missing"), None, 'r')
                .unwrap()
                .is_none()
        );
        let invalid_mode_error = match mbkfopen(&libraries, &filters, OsStr::new("cell"), None, 'x')
        {
            Ok(_) => panic!("invalid mode should be rejected"),
            Err(error) => error,
        };
        assert_eq!(invalid_mode_error.kind(), std::io::ErrorKind::InvalidInput);

        let mut opened = mbkfopen(
            &libraries,
            &filters,
            OsStr::new("cell"),
            Some(OsStr::new("")),
            'w',
        )
        .unwrap()
        .unwrap();
        opened.write_all(b"extension dot").unwrap();
        assert_eq!(opened.finish().unwrap(), None);
        assert_eq!(fs::read(work.join("cell.")).unwrap(), b"extension dot");
        fs::remove_dir_all(work).unwrap();
    }

    #[cfg(unix)]
    fn temporary_test_directory() -> std::path::PathBuf {
        let path = temporary_test_file();
        std::fs::create_dir(&path).unwrap();
        path
    }

    #[cfg(unix)]
    fn temporary_test_file() -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};

        static NEXT_FILE_ID: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT_FILE_ID.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("concord-mbkpopen-{}-{id}", std::process::id()))
    }
}
