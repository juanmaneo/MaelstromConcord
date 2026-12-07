use maelstrom_concord::concord::abl::{Expression, Operator};
use maelstrom_concord::concord::abt::{AbtError, depend, free_expressions};
use maelstrom_concord::concord::beh::{
    BehBus, BehDriver, BehFigure, BehInput, BehList, BehMessage, BehRegister, BehSignal,
};

fn atom(name: &str) -> Expression {
    Expression::atom(name)
}

fn operation(operator: Operator, operands: Vec<Expression>) -> Expression {
    Expression::Operation { operator, operands }
}

fn or_of(first: &str, second: &str) -> Expression {
    operation(Operator::Or, vec![atom(first), atom(second)])
}

fn signal(name: &str, expression: Option<Expression>) -> BehSignal {
    BehSignal::new(name, expression, None)
}

fn drivers(condition: Option<Expression>, value: Option<Expression>) -> BehList<BehDriver> {
    vec![BehDriver::new(None, condition, value)]
        .into_iter()
        .collect()
}

fn figure_with_inputs(names: &[&str]) -> BehFigure {
    let mut figure = BehFigure::new("fig");
    figure.inputs = names.iter().map(|name| BehInput::new(name)).collect();
    figure
}

fn fully_populated_figure() -> BehFigure {
    let mut figure = figure_with_inputs(&["i"]);
    figure.auxiliaries.add(signal("aux", Some(atom("i"))));
    figure.delayed.add(signal("dly", Some(atom("i"))));
    figure
        .messages
        .add(BehMessage::new("msg", 'E', "text", Some(atom("i")), None));
    figure.outputs.add(signal("out", Some(atom("i"))));
    figure.buses.add(BehBus::new(
        "bus",
        drivers(Some(atom("i")), Some(atom("i"))),
        BehList::new(),
        'W',
    ));
    figure.bux.add(BehBus::new(
        "bux",
        drivers(Some(atom("i")), Some(atom("i"))),
        BehList::new(),
        'W',
    ));
    figure.registers.add(BehRegister::new(
        "reg",
        drivers(Some(atom("i")), Some(atom("i"))),
        BehList::new(),
    ));
    figure
}

#[test]
fn free_expressions_clears_auxiliary_expressions() {
    let mut figure = fully_populated_figure();
    free_expressions(&mut figure);
    assert!(
        figure
            .auxiliaries
            .iter()
            .all(|aux| aux.expression.is_none()),
        "beh_freabl clears BEAUX"
    );
}

#[test]
fn free_expressions_clears_delayed_expressions() {
    let mut figure = fully_populated_figure();
    free_expressions(&mut figure);
    assert!(
        figure.delayed.iter().all(|item| item.expression.is_none()),
        "beh_freabl clears BEDLY"
    );
}

#[test]
fn free_expressions_clears_message_expressions() {
    let mut figure = fully_populated_figure();
    free_expressions(&mut figure);
    assert!(
        figure.messages.iter().all(|item| item.expression.is_none()),
        "beh_freabl clears BEMSG"
    );
}

#[test]
fn free_expressions_clears_output_expressions() {
    let mut figure = fully_populated_figure();
    free_expressions(&mut figure);
    assert!(
        figure.outputs.iter().all(|item| item.expression.is_none()),
        "beh_freabl clears BEOUT"
    );
}

#[test]
fn free_expressions_clears_both_expressions_of_bus_drivers() {
    let mut figure = fully_populated_figure();
    free_expressions(&mut figure);
    let cleared = figure
        .buses
        .iter()
        .flat_map(|bus| bus.drivers.iter())
        .all(|driver| driver.condition.is_none() && driver.value.is_none());
    assert!(cleared, "beh_freabl clears BEBUS drivers");
}

#[test]
fn free_expressions_clears_both_expressions_of_bux_drivers() {
    let mut figure = fully_populated_figure();
    free_expressions(&mut figure);
    let cleared = figure
        .bux
        .iter()
        .flat_map(|bux| bux.drivers.iter())
        .all(|driver| driver.condition.is_none() && driver.value.is_none());
    assert!(cleared, "beh_freabl clears BEBUX drivers");
}

#[test]
fn free_expressions_clears_both_expressions_of_register_drivers() {
    let mut figure = fully_populated_figure();
    free_expressions(&mut figure);
    let cleared = figure
        .registers
        .iter()
        .flat_map(|register| register.drivers.iter())
        .all(|driver| driver.condition.is_none() && driver.value.is_none());
    assert!(cleared, "beh_freabl clears BEREG drivers");
}

#[test]
fn free_expressions_keeps_the_records() {
    let mut figure = fully_populated_figure();
    free_expressions(&mut figure);
    assert_eq!(
        (
            figure.auxiliaries.len(),
            figure.delayed.len(),
            figure.messages.len(),
            figure.outputs.len(),
            figure.buses.len(),
            figure.bux.len(),
            figure.registers.len(),
        ),
        (1, 1, 1, 1, 1, 1, 1),
        "records stay in their lists"
    );
}

#[test]
fn depend_reports_nothing_when_every_terminal_is_an_input() {
    let figure = fully_populated_figure();
    assert_eq!(
        depend(&figure).expect("a consistent figure"),
        Vec::<String>::new(),
        "all terminals resolve"
    );
}

#[test]
fn depend_ignores_the_constants() {
    let mut figure = figure_with_inputs(&["i"]);
    figure.outputs.add(signal(
        "out",
        Some(operation(
            Operator::Or,
            vec![atom("'0'"), atom("'1'"), atom("'d'")],
        )),
    ));
    assert_eq!(
        depend(&figure).expect("constants need no input"),
        Vec::<String>::new(),
        "'0' '1' 'd' are not terminals"
    );
}

#[test]
fn depend_skips_figures_with_an_error_flag() {
    let mut figure = figure_with_inputs(&[]);
    figure.error_flag = true;
    figure.outputs.add(signal("out", None));
    assert_eq!(
        depend(&figure).expect("flagged figures are skipped"),
        Vec::<String>::new(),
        "ERRFLG disables the analysis"
    );
}

#[test]
fn depend_reports_a_terminal_that_is_not_an_input() {
    let mut figure = figure_with_inputs(&["i"]);
    figure.outputs.add(signal("out", Some(or_of("i", "ghost"))));
    assert_eq!(
        depend(&figure).expect("analysis succeeds"),
        vec!["ghost".to_owned()],
        "beh_error(3) for the missing terminal"
    );
}

#[test]
fn depend_keeps_duplicate_unresolved_terminals() {
    let mut figure = figure_with_inputs(&[]);
    figure.outputs.add(signal("out", Some(or_of("g", "g"))));
    assert_eq!(
        depend(&figure).expect("analysis succeeds"),
        vec!["g".to_owned(), "g".to_owned()],
        "one diagnostic per occurrence"
    );
}

#[test]
fn depend_follows_the_upstream_traversal_order() {
    let mut figure = figure_with_inputs(&[]);
    figure.auxiliaries.add(signal("aux", Some(atom("t_aux"))));
    figure.delayed.add(signal("dly", Some(atom("t_dly"))));
    figure.outputs.add(signal("out", Some(atom("t_out"))));
    figure.buses.add(BehBus::new(
        "bus",
        drivers(Some(atom("t_bus_cnd")), Some(atom("t_bus_val"))),
        BehList::new(),
        'W',
    ));
    figure.bux.add(BehBus::new(
        "bux",
        drivers(Some(atom("t_bux_cnd")), Some(atom("t_bux_val"))),
        BehList::new(),
        'W',
    ));
    figure.registers.add(BehRegister::new(
        "reg",
        drivers(Some(atom("t_reg_cnd")), Some(atom("t_reg_val"))),
        BehList::new(),
    ));
    figure.messages.add(BehMessage::new(
        "msg",
        'E',
        "text",
        Some(atom("t_msg")),
        None,
    ));
    assert_eq!(
        depend(&figure).expect("analysis succeeds"),
        [
            "t_aux",
            "t_dly",
            "t_out",
            "t_bus_val",
            "t_bus_cnd",
            "t_bux_val",
            "t_bux_cnd",
            "t_reg_val",
            "t_reg_cnd",
            "t_msg",
        ]
        .map(str::to_owned)
        .to_vec(),
        "aux, dly, out, bus, bux, reg, msg; value before condition"
    );
}

#[test]
fn depend_expands_stable_into_the_delayed_and_plain_terminals() {
    let mut figure = figure_with_inputs(&[]);
    figure.outputs.add(signal(
        "out",
        Some(operation(Operator::Stable, vec![atom("x")])),
    ));
    assert_eq!(
        depend(&figure).expect("analysis succeeds"),
        vec!["x'delayed".to_owned(), "x".to_owned()],
        "STABLE(x) reads x'delayed then x"
    );
}

#[test]
fn depend_rejects_a_stable_without_a_single_atom() {
    let mut figure = figure_with_inputs(&[]);
    figure.outputs.add(signal(
        "out",
        Some(operation(Operator::Stable, vec![atom("x"), atom("y")])),
    ));
    assert_eq!(
        depend(&figure).expect_err("two operands are illegal"),
        AbtError::IllegalStable,
        "STABLE needs exactly one atom"
    );
}

#[test]
fn depend_rejects_a_missing_auxiliary_expression() {
    let mut figure = figure_with_inputs(&[]);
    figure.auxiliaries.add(signal("aux", None));
    assert_eq!(
        depend(&figure).expect_err("no expression"),
        AbtError::NullExpression,
        "auxiliary without ABL"
    );
}

#[test]
fn depend_rejects_a_missing_delayed_expression() {
    let mut figure = figure_with_inputs(&[]);
    figure.delayed.add(signal("dly", None));
    assert_eq!(
        depend(&figure).expect_err("no expression"),
        AbtError::NullExpression,
        "delayed signal without ABL"
    );
}

#[test]
fn depend_rejects_a_missing_output_expression() {
    let mut figure = figure_with_inputs(&[]);
    figure.outputs.add(signal("out", None));
    assert_eq!(
        depend(&figure).expect_err("no expression"),
        AbtError::NullExpression,
        "output without ABL"
    );
}

#[test]
fn depend_rejects_a_missing_driver_value() {
    let mut figure = figure_with_inputs(&["i"]);
    figure.buses.add(BehBus::new(
        "bus",
        drivers(Some(atom("i")), None),
        BehList::new(),
        'W',
    ));
    assert_eq!(
        depend(&figure).expect_err("no value"),
        AbtError::NullExpression,
        "driver without value"
    );
}

#[test]
fn depend_rejects_a_missing_driver_condition() {
    let mut figure = figure_with_inputs(&["i"]);
    figure.registers.add(BehRegister::new(
        "reg",
        drivers(None, Some(atom("i"))),
        BehList::new(),
    ));
    assert_eq!(
        depend(&figure).expect_err("no condition"),
        AbtError::NullExpression,
        "driver without condition"
    );
}

#[test]
fn depend_rejects_a_missing_message_expression() {
    let mut figure = figure_with_inputs(&[]);
    figure
        .messages
        .add(BehMessage::new("msg", 'E', "text", None, None));
    assert_eq!(
        depend(&figure).expect_err("no expression"),
        AbtError::NullExpression,
        "message without ABL"
    );
}

#[test]
fn depend_rejects_a_missing_bux_expression() {
    let mut figure = figure_with_inputs(&["i"]);
    figure
        .bux
        .add(BehBus::new("bux", drivers(None, None), BehList::new(), 'W'));
    assert_eq!(
        depend(&figure).expect_err("no expression"),
        AbtError::NullExpression,
        "BUX driver without ABL"
    );
}

#[test]
fn abt_errors_have_readable_messages() {
    let messages = [
        AbtError::NullExpression.to_string(),
        AbtError::CombinatoryLoop {
            name: "a".to_owned(),
        }
        .to_string(),
        AbtError::UnknownAtom {
            name: "b".to_owned(),
        }
        .to_string(),
        AbtError::IllegalStable.to_string(),
        AbtError::Operator {
            operator: Operator::Not,
        }
        .to_string(),
    ];
    assert_eq!(
        messages,
        [
            "empty expression",
            "combinatory loop on `a`",
            "unknown atom `b`",
            "illegal use of the STABLE attribute",
            "wrong operand count for `not`",
        ],
        "Display texts"
    );
}

#[test]
fn abt_error_is_a_std_error() {
    let error: &dyn std::error::Error = &AbtError::IllegalStable;
    assert_eq!(
        error.to_string(),
        "illegal use of the STABLE attribute",
        "std::error::Error"
    );
}
