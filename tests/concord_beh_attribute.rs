use maelstrom_concord::concord::abl::{Expression, Operator};
use maelstrom_concord::concord::beh::attribute::{
    AttributeError, delayed_expression, replace_delayed, replace_stable, stable_expression,
};

fn not_xor(first: &str, second: &str) -> Expression {
    Expression::Operation {
        operator: Operator::Not,
        operands: vec![Expression::Operation {
            operator: Operator::Xor,
            operands: vec![Expression::atom(first), Expression::atom(second)],
        }],
    }
}

fn operation(operator: Operator, operands: Vec<Expression>) -> Expression {
    Expression::Operation { operator, operands }
}

#[test]
fn stable_expression_compares_a_signal_with_its_delayed_value() {
    assert_eq!(
        stable_expression("x"),
        not_xor("x", "x'delayed"),
        "beh_expstable"
    );
}

#[test]
fn stable_expression_keeps_the_signal_spelling_and_interns_the_delayed_name() {
    assert_eq!(
        stable_expression("X"),
        not_xor("X", "x'delayed"),
        "case handling"
    );
}

#[test]
fn delayed_expression_compares_a_signal_with_its_stable_value() {
    assert_eq!(
        delayed_expression("x'delayed"),
        not_xor("x", "x'stable"),
        "beh_expdelayed"
    );
}

#[test]
fn delayed_expression_interns_both_names() {
    assert_eq!(
        delayed_expression("X'Delayed"),
        not_xor("x", "x'stable"),
        "case handling"
    );
}

#[test]
fn delayed_expression_accepts_a_name_without_quote() {
    assert_eq!(
        delayed_expression("x"),
        not_xor("x", "x'stable"),
        "whole name is the signal"
    );
}

#[test]
fn replace_stable_keeps_atoms() {
    let atom = Expression::atom("a");
    assert_eq!(replace_stable(&atom), Ok(atom), "atoms are copied");
}

#[test]
fn replace_stable_expands_a_stable_operation() {
    let stable = operation(Operator::Stable, vec![Expression::atom("a")]);
    assert_eq!(
        replace_stable(&stable),
        Ok(not_xor("a", "a'delayed")),
        "STABLE(a)"
    );
}

#[test]
fn replace_stable_expands_nested_stable_operations() {
    let nested = operation(
        Operator::And,
        vec![
            Expression::atom("b"),
            operation(Operator::Stable, vec![Expression::atom("a")]),
        ],
    );
    let expected = operation(
        Operator::And,
        vec![Expression::atom("b"), not_xor("a", "a'delayed")],
    );
    assert_eq!(replace_stable(&nested), Ok(expected), "STABLE below AND");
}

#[test]
fn replace_stable_ignores_extra_stable_operands() {
    let stable = operation(
        Operator::Stable,
        vec![Expression::atom("a"), Expression::atom("b")],
    );
    assert_eq!(
        replace_stable(&stable),
        Ok(not_xor("a", "a'delayed")),
        "only the first counts"
    );
}

#[test]
fn replace_stable_rejects_a_non_atom_operand() {
    let stable = operation(
        Operator::Stable,
        vec![operation(Operator::Not, vec![Expression::atom("a")])],
    );
    assert_eq!(
        replace_stable(&stable),
        Err(AttributeError::InvalidStableOperand),
        "operation operand"
    );
}

#[test]
fn replace_stable_rejects_a_stable_without_operand() {
    let stable = operation(Operator::Stable, Vec::new());
    assert_eq!(
        replace_stable(&stable),
        Err(AttributeError::InvalidStableOperand),
        "missing operand"
    );
}

#[test]
fn replace_stable_propagates_a_nested_failure() {
    let nested = operation(Operator::Or, vec![operation(Operator::Stable, Vec::new())]);
    assert_eq!(
        replace_stable(&nested),
        Err(AttributeError::InvalidStableOperand),
        "error below OR"
    );
}

#[test]
fn replace_delayed_expands_a_delayed_atom() {
    assert_eq!(
        replace_delayed(&Expression::atom("a'delayed")),
        not_xor("a", "a'stable"),
        "a'delayed"
    );
}

#[test]
fn replace_delayed_keeps_other_atoms() {
    let atom = Expression::atom("a'stable");
    assert_eq!(replace_delayed(&atom), atom, "no delayed attribute");
}

#[test]
fn replace_delayed_expands_nested_atoms_and_keeps_operators() {
    let nested = operation(
        Operator::Or,
        vec![Expression::atom("b"), Expression::atom("a'delayed")],
    );
    let expected = operation(
        Operator::Or,
        vec![Expression::atom("b"), not_xor("a", "a'stable")],
    );
    assert_eq!(replace_delayed(&nested), expected, "delayed below OR");
}

#[test]
fn attribute_error_explains_itself() {
    assert_eq!(
        AttributeError::InvalidStableOperand.to_string(),
        "STABLE needs an atom as its first operand",
        "message"
    );
}
