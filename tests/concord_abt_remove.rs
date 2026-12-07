use maelstrom_concord::concord::abl::{Expression, Operator};
use maelstrom_concord::concord::abt::{AbtError, remove_auxiliaries};
use maelstrom_concord::concord::beh::{
    BehBus, BehDriver, BehFigure, BehInput, BehList, BehMessage, BehRegister, BehSignal,
};

fn atom(name: &str) -> Expression {
    Expression::atom(name)
}

fn operation(operator: Operator, operands: Vec<Expression>) -> Expression {
    Expression::Operation { operator, operands }
}

fn or_of(first: Expression, second: Expression) -> Expression {
    operation(Operator::Or, vec![first, second])
}

fn not_of(operand: Expression) -> Expression {
    operation(Operator::Not, vec![operand])
}

fn stable_of(name: &str) -> Expression {
    operation(Operator::Stable, vec![atom(name)])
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

fn figure_with_output(
    inputs: &[&str],
    auxiliaries: Vec<BehSignal>,
    output: Expression,
) -> BehFigure {
    let mut figure = figure_with_inputs(inputs);
    figure.auxiliaries = auxiliaries.into_iter().collect();
    figure.outputs.add(signal("out", Some(output)));
    figure
}

fn output_expression(figure: &BehFigure) -> Option<Expression> {
    figure
        .outputs
        .find("out")
        .and_then(|output| output.expression.clone())
}

fn rewritten(mut figure: BehFigure) -> BehFigure {
    remove_auxiliaries(&mut figure).expect("auxiliaries can be removed");
    figure
}

fn failure(mut figure: BehFigure) -> AbtError {
    remove_auxiliaries(&mut figure).expect_err("the figure is inconsistent")
}

#[test]
fn remove_auxiliaries_substitutes_an_auxiliary_into_an_output() {
    let figure = figure_with_output(
        &["i", "j"],
        vec![signal("a", Some(or_of(atom("i"), atom("j"))))],
        not_of(atom("a")),
    );
    assert_eq!(
        output_expression(&rewritten(figure)),
        Some(not_of(or_of(atom("i"), atom("j")))),
        "the atom is replaced by the auxiliary expression"
    );
}

#[test]
fn remove_auxiliaries_empties_the_auxiliary_list() {
    let figure = figure_with_output(&["i"], vec![signal("a", Some(atom("i")))], atom("a"));
    assert!(
        rewritten(figure).auxiliaries.is_empty(),
        "BEAUX is freed and cleared"
    );
}

#[test]
fn remove_auxiliaries_drops_the_input_named_like_an_auxiliary() {
    let figure = figure_with_output(&["i", "a"], vec![signal("a", Some(atom("i")))], atom("a"));
    let names: Vec<String> = rewritten(figure)
        .inputs
        .iter()
        .map(|input| input.name.to_string())
        .collect();
    assert_eq!(names, vec!["i".to_owned()], "beh_rmvberin per auxiliary");
}

#[test]
fn remove_auxiliaries_keeps_inputs_without_an_auxiliary_twin() {
    let figure = figure_with_output(&["i", "j"], vec![signal("a", Some(atom("i")))], atom("a"));
    assert_eq!(
        rewritten(figure).inputs.len(),
        2,
        "only same-named inputs are removed"
    );
}

#[test]
fn remove_auxiliaries_removes_one_input_per_auxiliary() {
    let figure = figure_with_output(&["a", "a"], vec![signal("a", Some(atom("'1'")))], atom("a"));
    assert_eq!(
        rewritten(figure).inputs.len(),
        1,
        "the first same-named input goes, the second stays"
    );
}

#[test]
fn remove_auxiliaries_expands_chained_auxiliaries() {
    let figure = figure_with_output(
        &["i"],
        vec![
            signal("a", Some(not_of(atom("b")))),
            signal("b", Some(not_of(atom("i")))),
        ],
        atom("a"),
    );
    assert_eq!(
        output_expression(&rewritten(figure)),
        Some(not_of(not_of(atom("i")))),
        "a -> not b -> not not i"
    );
}

#[test]
fn remove_auxiliaries_reuses_a_shared_auxiliary() {
    let figure = figure_with_output(
        &["i", "j"],
        vec![signal("a", Some(or_of(atom("i"), atom("j"))))],
        operation(Operator::And, vec![atom("a"), atom("a"), atom("i")]),
    );
    let shared = or_of(atom("i"), atom("j"));
    assert_eq!(
        output_expression(&rewritten(figure)),
        Some(operation(
            Operator::And,
            vec![shared.clone(), shared, atom("i")]
        )),
        "both uses are expanded"
    );
}

#[test]
fn remove_auxiliaries_keeps_constants_and_inputs() {
    let figure = figure_with_output(
        &["i"],
        Vec::new(),
        operation(
            Operator::Xor,
            vec![atom("'0'"), atom("'1'"), atom("'d'"), atom("i")],
        ),
    );
    assert_eq!(
        output_expression(&rewritten(figure)),
        Some(operation(
            Operator::Xor,
            vec![atom("'0'"), atom("'1'"), atom("'d'"), atom("i")]
        )),
        "nothing to substitute"
    );
}

#[test]
fn remove_auxiliaries_lets_the_first_same_named_auxiliary_win() {
    let figure = figure_with_output(
        &["i", "j"],
        vec![signal("a", Some(atom("i"))), signal("a", Some(atom("j")))],
        atom("a"),
    );
    assert_eq!(
        output_expression(&rewritten(figure)),
        Some(atom("i")),
        "first entry by name"
    );
}

#[test]
fn remove_auxiliaries_does_not_check_a_shadowed_duplicate_auxiliary() {
    let figure = figure_with_output(
        &["i"],
        vec![signal("a", Some(atom("i"))), signal("a", None)],
        atom("a"),
    );
    assert_eq!(
        output_expression(&rewritten(figure)),
        Some(atom("i")),
        "the second same-named auxiliary is ignored, as upstream"
    );
}

#[test]
fn remove_auxiliaries_accepts_an_auxiliary_expanded_by_an_earlier_one() {
    let figure = figure_with_output(
        &["i"],
        vec![signal("b", Some(atom("a"))), signal("a", Some(atom("i")))],
        atom("b"),
    );
    assert_eq!(
        output_expression(&rewritten(figure)),
        Some(atom("i")),
        "a is expanded while expanding b"
    );
}

#[test]
fn remove_auxiliaries_rewrites_delayed_signals() {
    let mut figure = figure_with_inputs(&["i"]);
    figure.auxiliaries.add(signal("a", Some(atom("i"))));
    figure.delayed.add(signal("dly", Some(not_of(atom("a")))));
    let figure = rewritten(figure);
    assert_eq!(
        figure
            .delayed
            .find("dly")
            .and_then(|item| item.expression.clone()),
        Some(not_of(atom("i"))),
        "BEDLY is rewritten"
    );
}

#[test]
fn remove_auxiliaries_rewrites_messages() {
    let mut figure = figure_with_inputs(&["i"]);
    figure.auxiliaries.add(signal("a", Some(atom("i"))));
    figure
        .messages
        .add(BehMessage::new("msg", 'E', "text", Some(atom("a")), None));
    let figure = rewritten(figure);
    assert_eq!(
        figure
            .messages
            .find("msg")
            .and_then(|item| item.expression.clone()),
        Some(atom("i")),
        "BEMSG is rewritten"
    );
}

#[test]
fn remove_auxiliaries_rewrites_bus_drivers() {
    let mut figure = figure_with_inputs(&["i", "j"]);
    figure.auxiliaries.add(signal("a", Some(atom("i"))));
    figure.auxiliaries.add(signal("b", Some(atom("j"))));
    figure.buses.add(BehBus::new(
        "bus",
        drivers(Some(atom("a")), Some(atom("b"))),
        BehList::new(),
        'W',
    ));
    let figure = rewritten(figure);
    let driver = figure
        .buses
        .find("bus")
        .and_then(|bus| bus.drivers.get(0).cloned())
        .expect("the bus driver stays");
    assert_eq!(
        (driver.condition, driver.value),
        (Some(atom("i")), Some(atom("j"))),
        "condition and value are rewritten"
    );
}

#[test]
fn remove_auxiliaries_rewrites_bux_drivers() {
    let mut figure = figure_with_inputs(&["i", "j"]);
    figure.auxiliaries.add(signal("a", Some(atom("i"))));
    figure.auxiliaries.add(signal("b", Some(atom("j"))));
    figure.bux.add(BehBus::new(
        "bux",
        drivers(Some(atom("a")), Some(atom("b"))),
        BehList::new(),
        'W',
    ));
    let figure = rewritten(figure);
    let driver = figure
        .bux
        .find("bux")
        .and_then(|bux| bux.drivers.get(0).cloned())
        .expect("the bux driver stays");
    assert_eq!(
        (driver.condition, driver.value),
        (Some(atom("i")), Some(atom("j"))),
        "condition and value are rewritten"
    );
}

#[test]
fn remove_auxiliaries_rewrites_register_drivers() {
    let mut figure = figure_with_inputs(&["i", "j"]);
    figure.auxiliaries.add(signal("a", Some(atom("i"))));
    figure.auxiliaries.add(signal("b", Some(atom("j"))));
    figure.registers.add(BehRegister::new(
        "reg",
        drivers(Some(atom("a")), Some(atom("b"))),
        BehList::new(),
    ));
    let figure = rewritten(figure);
    let driver = figure
        .registers
        .find("reg")
        .and_then(|register| register.drivers.get(0).cloned())
        .expect("the register driver stays");
    assert_eq!(
        (driver.condition, driver.value),
        (Some(atom("i")), Some(atom("j"))),
        "condition and value are rewritten"
    );
}

#[test]
fn remove_auxiliaries_keeps_a_stable_operation_when_both_inputs_exist() {
    let figure = figure_with_output(&["x", "x'delayed"], Vec::new(), stable_of("x"));
    assert_eq!(
        output_expression(&rewritten(figure)),
        Some(stable_of("x")),
        "STABLE is only checked"
    );
}

#[test]
fn remove_auxiliaries_leaves_the_figure_unchanged_on_error() {
    let mut figure = figure_with_output(
        &["a", "i"],
        vec![signal("a", Some(atom("i")))],
        atom("ghost"),
    );
    let before = figure.clone();
    remove_auxiliaries(&mut figure).expect_err("ghost is unknown");
    assert_eq!(figure, before, "no half-rewritten figure");
}

#[test]
fn remove_auxiliaries_rejects_an_unknown_atom() {
    let figure = figure_with_output(&["i"], Vec::new(), atom("ghost"));
    assert_eq!(
        failure(figure),
        AbtError::UnknownAtom {
            name: "ghost".to_owned()
        },
        "not a constant, input or auxiliary"
    );
}

#[test]
fn remove_auxiliaries_treats_an_input_shadowed_by_an_auxiliary_as_the_auxiliary() {
    let figure = figure_with_output(&["a"], vec![signal("a", Some(atom("ghost")))], atom("a"));
    assert_eq!(
        failure(figure),
        AbtError::UnknownAtom {
            name: "ghost".to_owned()
        },
        "the input is removed, the auxiliary expression is checked"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_self_dependent_auxiliary() {
    let figure = figure_with_output(
        &["i"],
        vec![signal("a", Some(or_of(atom("i"), atom("a"))))],
        atom("a"),
    );
    assert_eq!(
        failure(figure),
        AbtError::CombinatoryLoop {
            name: "a".to_owned()
        },
        "a depends on a"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_loop_through_two_auxiliaries() {
    let figure = figure_with_output(
        &["i"],
        vec![
            signal("a", Some(not_of(atom("b")))),
            signal("b", Some(not_of(atom("a")))),
        ],
        atom("i"),
    );
    assert_eq!(
        failure(figure),
        AbtError::CombinatoryLoop {
            name: "a".to_owned()
        },
        "a -> b -> a"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_missing_auxiliary_expression() {
    let figure = figure_with_output(&["i"], vec![signal("a", None)], atom("i"));
    assert_eq!(
        failure(figure),
        AbtError::NullExpression,
        "auxiliary without ABL"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_missing_delayed_expression() {
    let mut figure = figure_with_inputs(&[]);
    figure.delayed.add(signal("dly", None));
    assert_eq!(
        failure(figure),
        AbtError::NullExpression,
        "delayed without ABL"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_missing_message_expression() {
    let mut figure = figure_with_inputs(&[]);
    figure
        .messages
        .add(BehMessage::new("msg", 'E', "text", None, None));
    assert_eq!(
        failure(figure),
        AbtError::NullExpression,
        "message without ABL"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_missing_output_expression() {
    let mut figure = figure_with_inputs(&[]);
    figure.outputs.add(signal("out", None));
    assert_eq!(
        failure(figure),
        AbtError::NullExpression,
        "output without ABL"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_missing_bus_driver_expression() {
    let mut figure = figure_with_inputs(&["i"]);
    figure.buses.add(BehBus::new(
        "bus",
        drivers(Some(atom("i")), None),
        BehList::new(),
        'W',
    ));
    assert_eq!(
        failure(figure),
        AbtError::NullExpression,
        "bus driver without value"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_missing_bux_driver_expression() {
    let mut figure = figure_with_inputs(&["i"]);
    figure.bux.add(BehBus::new(
        "bux",
        drivers(None, Some(atom("i"))),
        BehList::new(),
        'W',
    ));
    assert_eq!(
        failure(figure),
        AbtError::NullExpression,
        "bux driver without condition"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_missing_register_driver_expression() {
    let mut figure = figure_with_inputs(&["i"]);
    figure
        .registers
        .add(BehRegister::new("reg", drivers(None, None), BehList::new()));
    assert_eq!(
        failure(figure),
        AbtError::NullExpression,
        "register driver without expression"
    );
}

#[test]
fn remove_auxiliaries_rejects_not_without_operand() {
    let figure = figure_with_output(&[], Vec::new(), operation(Operator::Not, Vec::new()));
    assert_eq!(
        failure(figure),
        AbtError::Operator {
            operator: Operator::Not
        },
        "NOT needs one operand"
    );
}

#[test]
fn remove_auxiliaries_rejects_not_with_two_operands() {
    let figure = figure_with_output(
        &["i"],
        Vec::new(),
        operation(Operator::Not, vec![atom("i"), atom("i")]),
    );
    assert_eq!(
        failure(figure),
        AbtError::Operator {
            operator: Operator::Not
        },
        "NOT needs exactly one operand"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_unary_operator_other_than_not() {
    let figure = figure_with_output(&["i"], Vec::new(), operation(Operator::Af, vec![atom("i")]));
    assert_eq!(
        failure(figure),
        AbtError::Operator {
            operator: Operator::Af
        },
        "only NOT and STABLE are unary here"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_binary_operator_with_one_operand() {
    let figure = figure_with_output(&["i"], Vec::new(), operation(Operator::Or, vec![atom("i")]));
    assert_eq!(
        failure(figure),
        AbtError::Operator {
            operator: Operator::Or
        },
        "OR needs at least two operands"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_stable_without_operands() {
    let figure = figure_with_output(&[], Vec::new(), operation(Operator::Stable, Vec::new()));
    assert_eq!(failure(figure), AbtError::IllegalStable, "no operand");
}

#[test]
fn remove_auxiliaries_rejects_a_stable_of_an_operation() {
    let figure = figure_with_output(
        &["i"],
        Vec::new(),
        operation(Operator::Stable, vec![not_of(atom("i"))]),
    );
    assert_eq!(
        failure(figure),
        AbtError::IllegalStable,
        "operand not an atom"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_stable_of_an_unknown_input() {
    let figure = figure_with_output(&[], Vec::new(), stable_of("x"));
    assert_eq!(
        failure(figure),
        AbtError::UnknownAtom {
            name: "x".to_owned()
        },
        "x is not an input"
    );
}

#[test]
fn remove_auxiliaries_rejects_a_stable_without_the_delayed_input() {
    let figure = figure_with_output(&["x"], Vec::new(), stable_of("x"));
    assert_eq!(
        failure(figure),
        AbtError::UnknownAtom {
            name: "x'delayed".to_owned()
        },
        "x'delayed is not an input"
    );
}
