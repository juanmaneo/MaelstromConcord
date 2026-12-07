use maelstrom_concord::concord::druc::{
    DrucDefinitionId, DrucInstanceId, DrucRectangleAnnotation, DrucRectangleId, DrucRuleComments,
};

#[test]
fn rectangle_annotations_preserve_rule_number_and_optional_links() {
    let empty = DrucRectangleAnnotation::default();
    assert_eq!(empty.number(), 0);
    assert_eq!(empty.instance(), None);
    assert_eq!(empty.next_equivalent(), None);
    assert_eq!(empty.next_definition(), None);

    let annotation = DrucRectangleAnnotation::new(
        17,
        Some(DrucInstanceId::new(3)),
        Some(DrucRectangleId::new(5)),
        Some(DrucDefinitionId::new(8)),
    );
    assert_eq!(annotation.number(), 17);
    assert_eq!(annotation.instance(), Some(DrucInstanceId::new(3)));
    assert_eq!(annotation.instance().map(DrucInstanceId::value), Some(3));
    assert_eq!(annotation.next_equivalent(), Some(DrucRectangleId::new(5)));
    assert_eq!(
        annotation.next_equivalent().map(DrucRectangleId::value),
        Some(5)
    );
    assert_eq!(annotation.next_definition(), Some(DrucDefinitionId::new(8)));
    assert_eq!(
        annotation.next_definition().map(DrucDefinitionId::value),
        Some(8)
    );
}

#[test]
fn rule_comment_lookup_uses_upstream_no_comment_fallback_and_updates_entries() {
    let mut comments = DrucRuleComments::new();
    assert_eq!(comments.get(42), None);
    assert_eq!(comments.get_or_default(42), "No comment");

    comments.set(42, "minimum spacing");
    assert_eq!(comments.get(42), Some("minimum spacing"));
    assert_eq!(comments.get_or_default(42), "minimum spacing");
    comments.set(42, "updated spacing rule");
    assert_eq!(comments.get_or_default(42), "updated spacing rule");
    assert_eq!(comments.get_or_default(-1), "No comment");
}
