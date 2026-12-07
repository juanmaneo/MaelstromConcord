use maelstrom_concord::concord::btr::{VariableOrder, VariableOrderError};

#[test]
fn variable_order_error_has_actionable_display_text() {
    assert_eq!(
        VariableOrderError::CapacityUnavailable.to_string(),
        "BTR variable-order capacity is unavailable",
        "capacity errors should explain why variable-order allocation failed"
    );
}

#[test]
fn variable_order_initializes_entries_to_zero() {
    let order = VariableOrder::try_new(3).expect("a three-entry ordering should allocate");

    assert_eq!(
        order.as_slice(),
        &[0, 0, 0],
        "new ordering entries should start at zero"
    );
}

#[test]
fn variable_order_reports_its_entry_count() {
    let order = VariableOrder::try_new(3).expect("a three-entry ordering should allocate");

    assert_eq!(
        order.len(),
        3,
        "ordering length should match its number of entries"
    );
}

#[test]
fn variable_order_can_be_empty() {
    let order = VariableOrder::try_new(0).expect("an empty ordering should allocate");

    assert!(
        order.is_empty(),
        "zero requested entries should remain empty"
    );
}

#[test]
fn variable_order_resize_preserves_prefix_and_zeroes_new_entries() {
    let mut order = VariableOrder::try_new(2).expect("a two-entry ordering should allocate");
    order.as_mut_slice().copy_from_slice(&[4, -7]);

    order.resize(4).expect("the ordering should grow");

    assert_eq!(
        order.as_slice(),
        &[4, -7, 0, 0],
        "growth should preserve existing entries and zero-fill additions"
    );
}

#[test]
fn variable_order_resize_truncates_entries() {
    let mut order = VariableOrder::try_new(3).expect("a three-entry ordering should allocate");
    order.as_mut_slice().copy_from_slice(&[4, -7, 9]);

    order.resize(2).expect("the ordering should shrink");

    assert_eq!(
        order.as_slice(),
        &[4, -7],
        "shrinking should retain the surviving prefix"
    );
}

#[test]
fn variable_order_reports_unavailable_initial_capacity() {
    let error = VariableOrder::try_new(usize::MAX)
        .expect_err("an unrepresentable allocation size should be rejected");

    assert_eq!(
        error,
        VariableOrderError::CapacityUnavailable,
        "an unrepresentable initial capacity should return the allocation error"
    );
}

#[test]
fn failed_variable_order_resize_preserves_entries() {
    let mut order = VariableOrder::try_new(2).expect("a two-entry ordering should allocate");
    order.as_mut_slice().copy_from_slice(&[4, -7]);

    let error = order
        .resize(usize::MAX)
        .expect_err("an unrepresentable growth should be rejected");

    assert_eq!(
        (error, order.as_slice()),
        (VariableOrderError::CapacityUnavailable, &[4, -7][..]),
        "failed growth should return an error without changing existing entries"
    );
}
