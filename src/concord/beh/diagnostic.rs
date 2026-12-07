//! Text of the BEH diagnostics (`beh_error`, `beh_message`, `beh_toolbug`).
//!
//! The upstream functions print to `stderr` / `stdout` and, for `beh_toolbug`,
//! exit the process. These builders return the line that would be printed,
//! without its trailing newline, and leave printing and exiting to the caller.

/// Builds the `beh_error` line for an error code.
///
/// Codes 1, 3, 40, 41, 67, 68, 69 and 100 quote `name`; unknown codes read
/// `syntax error`.
#[must_use]
pub fn error_message(code: i32, name: &str) -> String {
    let text = match code {
        1 => format!("combinatory loop: `{name}`"),
        2 => "cannot make bdd of empty expression".to_owned(),
        3 => format!("cannot find terminal `{name}`"),
        4 => "illegal use of STABLE attribute".to_owned(),
        5 => "cannot simplify internal signals".to_owned(),
        6 => "cannot make derivatives of expressions".to_owned(),
        40 => format!("signal `{name}` never assigned"),
        41 => format!("`{name}` has not an empty architecture"),
        67 => format!("signal `{name}` has unknwon type"),
        68 => format!("port `{name}` has unknwon type"),
        69 => format!("port `{name}` has unknwon mode"),
        70 => "unknown time unit".to_owned(),
        100 => format!("cannot find `{name}`"),
        107 => "cannot open result file".to_owned(),
        _ => "syntax error".to_owned(),
    };
    format!("BEH : Error {code}: {text}")
}

/// Builds the `beh_message` line for a message code.
///
/// Codes 3, 13 and 14 have dedicated texts; any other code prints `name`.
#[must_use]
pub fn progress_message(code: i32, name: &str) -> String {
    let text = match code {
        3 => format!("Compiling `{name}` (Behaviour) ..."),
        13 => format!("Saving '{name}' in a vhdl file (vbe)"),
        14 => format!("Builting '{name}' ..."),
        _ => name.to_owned(),
    };
    format!("BEH : {text}")
}

/// Builds the `beh_toolbug` line for an internal error.
///
/// `function` names the failing function, `name` is the string argument used
/// by codes 19, 20 and 101, and `number` the numeric argument used by codes 15
/// (its low byte is shown as a character) and 102. Unknown codes read `BUG`.
#[must_use]
pub fn toolbug_message(code: i32, function: &str, name: &str, number: i32) -> String {
    let text = match code {
        1 => "unknown operator".to_owned(),
        2 => "cannot create empty atom".to_owned(),
        3 => "cannot build NOT of empty expression".to_owned(),
        4 => "cannot combine empty expressions".to_owned(),
        5 => "cannot find terminal".to_owned(),
        10 => "cannot drive empty or erroneous description".to_owned(),
        15 => format!(
            "illegal bit string value : `{}`",
            char::from(number.to_le_bytes()[0])
        ),
        16 => "the same expression cannot be used twice".to_owned(),
        19 => format!("empty guard expression: `{name}`"),
        20 => format!("empty waveform expression: `{name}`"),
        100 => "illegal use of attribute STABLE".to_owned(),
        101 => format!("unknown terminal operand `{name}`"),
        102 => format!("unknown operator `{number}`"),
        103 => "empty expression".to_owned(),
        _ => "BUG".to_owned(),
    };
    format!("Fatal error {code} executing `{function}`: {text}")
}
