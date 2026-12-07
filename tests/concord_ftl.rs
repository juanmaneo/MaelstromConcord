use maelstrom_concord::concord::ftl::{
    DEFAULT_FSM_FORMAT, FsmDirection, FsmFormat, FsmFormats, FtlError,
};

#[test]
fn formats_use_alliance_names_and_defaults() {
    assert_eq!(DEFAULT_FSM_FORMAT, "fsm");
    assert_eq!(FsmFormat::Kiss2.as_str(), "kiss2");
    assert_eq!(FsmFormat::Vhdl.as_str(), "fsm");

    let defaults = FsmFormats::new(None, None).expect("default format selections should be valid");
    assert_eq!(defaults, FsmFormats::default());
    assert_eq!(defaults.input(), FsmFormat::Vhdl);
    assert_eq!(defaults.output(), FsmFormat::Vhdl);
}

#[test]
fn input_and_output_formats_are_validated_independently() {
    let formats = FsmFormats::new(Some("kiss2"), Some("fsm"))
        .expect("supported input and output formats should be accepted");
    assert_eq!(formats.input(), FsmFormat::Kiss2);
    assert_eq!(formats.output(), FsmFormat::Vhdl);

    let formats = FsmFormats::new(Some("fsm"), Some("kiss2"))
        .expect("either supported format should be accepted in both directions");
    assert_eq!(formats.input(), FsmFormat::Vhdl);
    assert_eq!(formats.output(), FsmFormat::Kiss2);
}

#[test]
fn unsupported_input_format_reports_direction_and_value() {
    let error = FsmFormats::new(Some("unknown-input"), Some("fsm"))
        .expect_err("unsupported input format should be rejected");

    assert_eq!(
        error,
        FtlError::UnknownInputFormat {
            format: "unknown-input".to_owned()
        }
    );
    assert_eq!(error.kind(), FsmDirection::Input);
    assert_eq!(error.raw_os_error(), None);
    assert_eq!(
        error.to_string(),
        "unsupported FSM input format: unknown-input"
    );
}

#[test]
fn unsupported_output_format_reports_direction_and_value() {
    let error = FsmFormats::new(Some("fsm"), Some("unknown-output"))
        .expect_err("unsupported output format should be rejected");

    assert_eq!(
        error,
        FtlError::UnknownOutputFormat {
            format: "unknown-output".to_owned()
        }
    );
    assert_eq!(error.kind(), FsmDirection::Output);
    assert_eq!(error.raw_os_error(), None);
    assert_eq!(
        error.to_string(),
        "unsupported FSM output format: unknown-output"
    );
}
