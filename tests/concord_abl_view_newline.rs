use maelstrom_concord::concord::abl::{Expression, ExpressionError, Operator, ViewMode};

#[test]
fn newline_view_appends_one_newline_in_each_mode() {
    let expression = Expression::binary(
        Operator::Or,
        Expression::atom("left"),
        Expression::atom("right"),
    )
    .expect("OR should accept two operands");
    for (mode, expected) in [
        (ViewMode::Prefix, "(OR left right)\n"),
        (ViewMode::Postfix, "(left right OR)\n"),
        (ViewMode::Infix, "(left OR right)\n"),
        (ViewMode::Vhdl, "(left OR right)\n"),
    ] {
        assert_eq!(
            expression.to_view_line(mode),
            Ok(expected.to_owned()),
            "newline view should match Alliance in {mode:?} mode"
        );
    }
}

#[test]
fn newline_view_preserves_embedded_wrapping() {
    let expression = Expression::atom("a".repeat(50));
    assert_eq!(
        expression.to_view_line(ViewMode::Prefix),
        Ok(format!("\n{}\n", "a".repeat(50))),
        "newline view should retain wrapping and append a final newline"
    );
}

#[test]
fn newline_view_propagates_formatting_errors() {
    let expression = Expression::Operation {
        operator: Operator::Not,
        operands: Vec::new(),
    };
    assert_eq!(
        expression.to_view_line(ViewMode::Prefix),
        Err(ExpressionError::WrongArity {
            operator: Operator::Not,
            expected: 1,
            actual: 0
        }),
        "newline view should propagate malformed expression errors"
    );
}
