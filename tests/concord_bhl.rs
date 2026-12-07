use maelstrom_concord::concord::abl::{Expression, Operator};
use maelstrom_concord::concord::bhl::{
    NameListError, REPLACE_AUXILIARY, REPLACE_BUS, REPLACE_BUX, REPLACE_MESSAGE, REPLACE_OUTPUT,
    REPLACE_REGISTER, ReplacementFlags, terminal_names, unique_terminal_names,
};

#[test]
fn replacement_flags_match_alliance_masks() {
    let flags: [ReplacementFlags; 6] = [
        REPLACE_OUTPUT,
        REPLACE_BUS,
        REPLACE_AUXILIARY,
        REPLACE_BUX,
        REPLACE_MESSAGE,
        REPLACE_REGISTER,
    ];

    assert_eq!(flags, [0x01, 0x02, 0x04, 0x08, 0x10, 0x20]);
    assert_eq!(
        flags.into_iter().reduce(|combined, flag| combined | flag),
        Some(0x3f)
    );
}

#[test]
fn terminal_names_preserve_expression_order_and_duplicates() {
    let expression = Expression::Operation {
        operator: Operator::Or,
        operands: vec![
            Expression::atom("first"),
            Expression::Operation {
                operator: Operator::And,
                operands: vec![
                    Expression::atom("'0'"),
                    Expression::atom("second"),
                    Expression::atom("first"),
                    Expression::atom("'1'"),
                    Expression::atom("'d'"),
                    Expression::atom("'z'"),
                ],
            },
        ],
    };

    assert_eq!(
        terminal_names(&expression),
        Ok(vec![
            "first".to_owned(),
            "second".to_owned(),
            "first".to_owned(),
            "'z'".to_owned(),
        ])
    );
    assert_eq!(
        unique_terminal_names(&expression),
        Ok(vec![
            "first".to_owned(),
            "second".to_owned(),
            "'z'".to_owned()
        ])
    );
}

#[test]
fn stable_names_include_delayed_signal_before_original() {
    let expression = Expression::Operation {
        operator: Operator::Stable,
        operands: vec![Expression::atom("clock")],
    };

    assert_eq!(
        terminal_names(&expression),
        Ok(vec!["clock'delayed".to_owned(), "clock".to_owned()])
    );
}

#[test]
fn invalid_stable_operands_return_typed_errors() {
    let missing_operand = Expression::Operation {
        operator: Operator::Stable,
        operands: Vec::new(),
    };
    let non_atomic_operand = Expression::Operation {
        operator: Operator::Stable,
        operands: vec![Expression::Operation {
            operator: Operator::Not,
            operands: vec![Expression::atom("clock")],
        }],
    };

    assert_eq!(
        terminal_names(&missing_operand),
        Err(NameListError::InvalidStableOperand)
    );
    assert_eq!(
        unique_terminal_names(&non_atomic_operand),
        Err(NameListError::InvalidStableOperand)
    );
    let nested_invalid_stable = Expression::Operation {
        operator: Operator::Or,
        operands: vec![Expression::atom("signal"), missing_operand.clone()],
    };
    assert_eq!(
        terminal_names(&nested_invalid_stable),
        Err(NameListError::InvalidStableOperand),
        "terminal-name collection should propagate an invalid nested STABLE expression"
    );
    assert_eq!(
        NameListError::InvalidStableOperand.to_string(),
        "STABLE expression must contain exactly one atom"
    );
}
