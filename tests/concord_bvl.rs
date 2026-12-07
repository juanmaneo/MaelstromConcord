use std::ffi::c_long;

use maelstrom_concord::concord::bvl::{
    BVL_CHECKEMPTY, BVL_KEEPAUX, BVL_TRACE, ObjectName, TypeValue, revision, wrap_expression,
};

#[test]
fn trace_flags_match_upstream_bit_values() {
    assert_eq!(
        (BVL_TRACE, BVL_KEEPAUX, BVL_CHECKEMPTY),
        (1, 2, 4),
        "BVL flags should preserve the installed header bit values"
    );
}

#[test]
fn revision_returns_the_upstream_revision() {
    assert_eq!(
        revision(),
        "v114",
        "the BVL revision should match bvl_getvers"
    );
}

#[test]
fn object_name_preserves_indices_and_raw_flag() {
    let name = ObjectName {
        name: String::from("data"),
        left: 7,
        right: 0,
        flag: b'A',
    };

    assert_eq!(
        (name.name.as_str(), name.left, name.right, name.flag),
        ("data", 7, 0, b'A'),
        "BVL object-name fields should preserve their C record values"
    );
}

#[test]
fn type_value_preserves_platform_long_and_raw_flag() {
    let value = TypeValue {
        value: c_long::from(42),
        flag: b'T',
    };

    assert_eq!(
        (value.value, value.flag),
        (42, b'T'),
        "BVL type-value fields should preserve their C record values"
    );
}

#[test]
fn expression_wraps_at_the_first_space_after_sixty_bytes() {
    let mut expression = format!("{} tail", "x".repeat(60));

    wrap_expression(&mut expression);

    assert_eq!(
        expression,
        format!("{}\ntail", "x".repeat(60)),
        "BVL formatting should replace the first eligible space with a newline"
    );
}

#[test]
fn expression_without_a_later_space_is_unchanged() {
    let mut expression = "x".repeat(121);

    wrap_expression(&mut expression);

    assert_eq!(
        expression,
        "x".repeat(121),
        "BVL formatting should not alter a segment that contains no spaces"
    );
}

#[test]
fn expression_wraps_each_later_eligible_segment() {
    let mut expression = format!("{} {} {}", "a".repeat(60), "b".repeat(60), "c");

    wrap_expression(&mut expression);

    assert_eq!(
        expression,
        format!("{}\n{}\n{}", "a".repeat(60), "b".repeat(60), "c"),
        "BVL formatting should continue searching from each inserted line break"
    );
}
