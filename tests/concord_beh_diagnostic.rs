use maelstrom_concord::concord::beh::diagnostic::{
    error_message, progress_message, toolbug_message,
};

#[test]
fn error_messages_quote_their_argument_when_upstream_does() {
    let cases = [
        (1, "combinatory loop: `n`"),
        (3, "cannot find terminal `n`"),
        (40, "signal `n` never assigned"),
        (41, "`n` has not an empty architecture"),
        (67, "signal `n` has unknwon type"),
        (68, "port `n` has unknwon type"),
        (69, "port `n` has unknwon mode"),
        (100, "cannot find `n`"),
    ];
    for (code, text) in cases {
        assert_eq!(
            error_message(code, "n"),
            format!("BEH : Error {code}: {text}"),
            "beh_error code {code}"
        );
    }
}

#[test]
fn error_messages_without_argument_ignore_it() {
    let cases = [
        (2, "cannot make bdd of empty expression"),
        (4, "illegal use of STABLE attribute"),
        (5, "cannot simplify internal signals"),
        (6, "cannot make derivatives of expressions"),
        (70, "unknown time unit"),
        (107, "cannot open result file"),
    ];
    for (code, text) in cases {
        assert_eq!(
            error_message(code, "n"),
            format!("BEH : Error {code}: {text}"),
            "beh_error code {code}"
        );
    }
}

#[test]
fn unknown_error_codes_are_syntax_errors() {
    assert_eq!(
        error_message(999, "n"),
        "BEH : Error 999: syntax error",
        "default case"
    );
}

#[test]
fn progress_messages_have_dedicated_texts() {
    assert_eq!(
        progress_message(3, "f"),
        "BEH : Compiling `f` (Behaviour) ...",
        "code 3"
    );
    assert_eq!(
        progress_message(13, "f"),
        "BEH : Saving 'f' in a vhdl file (vbe)",
        "code 13"
    );
    assert_eq!(
        progress_message(14, "f"),
        "BEH : Builting 'f' ...",
        "code 14"
    );
}

#[test]
fn unknown_progress_codes_print_the_argument() {
    assert_eq!(progress_message(0, "hello"), "BEH : hello", "default case");
}

#[test]
fn toolbug_messages_without_arguments() {
    let cases = [
        (1, "unknown operator"),
        (2, "cannot create empty atom"),
        (3, "cannot build NOT of empty expression"),
        (4, "cannot combine empty expressions"),
        (5, "cannot find terminal"),
        (10, "cannot drive empty or erroneous description"),
        (16, "the same expression cannot be used twice"),
        (100, "illegal use of attribute STABLE"),
        (103, "empty expression"),
    ];
    for (code, text) in cases {
        assert_eq!(
            toolbug_message(code, "fn", "name", 0),
            format!("Fatal error {code} executing `fn`: {text}"),
            "beh_toolbug code {code}"
        );
    }
}

#[test]
fn toolbug_messages_quote_the_name() {
    let cases = [
        (19, "empty guard expression: `name`"),
        (20, "empty waveform expression: `name`"),
        (101, "unknown terminal operand `name`"),
    ];
    for (code, text) in cases {
        assert_eq!(
            toolbug_message(code, "fn", "name", 0),
            format!("Fatal error {code} executing `fn`: {text}"),
            "beh_toolbug code {code}"
        );
    }
}

#[test]
fn toolbug_bit_string_error_shows_the_low_byte_as_a_character() {
    assert_eq!(
        toolbug_message(15, "fn", "", 0x141),
        "Fatal error 15 executing `fn`: illegal bit string value : `A`",
        "(char) cast of 0x141"
    );
}

#[test]
fn toolbug_unknown_operator_shows_the_number() {
    assert_eq!(
        toolbug_message(102, "fn", "", 77),
        "Fatal error 102 executing `fn`: unknown operator `77`",
        "code 102"
    );
}

#[test]
fn unknown_toolbug_codes_are_bugs() {
    assert_eq!(
        toolbug_message(999, "fn", "", 0),
        "Fatal error 999 executing `fn`: BUG",
        "default case"
    );
}
