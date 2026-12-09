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

#[cfg(test)]
mod tests {
    use super::{MbkFilterCommand, decompose_filter};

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
}
