use std::ffi::c_long;

use maelstrom_concord::concord::ctl::SourceLineList;

fn lines(entries: &[(Option<&str>, c_long)]) -> SourceLineList {
    let mut list = SourceLineList::new();
    for (source, line) in entries {
        list.add(*source, *line);
    }
    list
}

fn pairs(list: &SourceLineList) -> Vec<(Option<&str>, c_long)> {
    list.entries()
        .iter()
        .map(|entry| (entry.source(), entry.line()))
        .collect()
}

#[test]
fn deleting_a_present_line_removes_it_and_reports_true() {
    let mut list = lines(&[(Some("a.ctl"), 1), (Some("a.ctl"), 2), (Some("a.ctl"), 3)]);

    let removed = list.delete(Some("a.ctl"), 2);

    assert_eq!(
        (removed, pairs(&list)),
        (true, vec![(Some("a.ctl"), 1), (Some("a.ctl"), 3)]),
        "the matching entry is unlinked and the others keep their order"
    );
}

#[test]
fn deleting_the_first_entry_works() {
    let mut list = lines(&[(Some("a.ctl"), 1), (Some("a.ctl"), 2)]);

    let removed = list.delete(Some("a.ctl"), 1);

    assert_eq!(
        (removed, pairs(&list)),
        (true, vec![(Some("a.ctl"), 2)]),
        "head removal updates the list"
    );
}

#[test]
fn deleting_a_missing_line_reports_false_and_changes_nothing() {
    let mut list = lines(&[(Some("a.ctl"), 1)]);

    let removed = list.delete(Some("a.ctl"), 9);

    assert_eq!(
        (removed, pairs(&list)),
        (false, vec![(Some("a.ctl"), 1)]),
        "absent entries return 0 upstream"
    );
}

#[test]
fn deletion_matches_the_source_name_too() {
    let mut list = lines(&[(Some("a.ctl"), 5), (Some("b.ctl"), 5), (None, 5)]);

    let removed = list.delete(Some("b.ctl"), 5);

    assert_eq!(
        (removed, pairs(&list)),
        (true, vec![(None, 5), (Some("a.ctl"), 5)]),
        "only the entry with the same source and line goes"
    );
}

#[test]
fn deleting_an_unqualified_line_leaves_named_sources() {
    let mut list = lines(&[(Some("a.ctl"), 5), (None, 5)]);

    let removed = list.delete(None, 5);

    assert_eq!(
        (removed, pairs(&list)),
        (true, vec![(Some("a.ctl"), 5)]),
        "a missing source name is its own key"
    );
}

#[test]
fn deleting_from_an_empty_list_reports_false() {
    let mut list = SourceLineList::new();

    assert!(!list.delete(None, 1), "nothing to remove");
}

#[test]
fn a_deleted_line_can_be_added_again() {
    let mut list = lines(&[(Some("a.ctl"), 1)]);
    list.delete(Some("a.ctl"), 1);

    list.add(Some("a.ctl"), 1);

    assert_eq!(
        pairs(&list),
        vec![(Some("a.ctl"), 1)],
        "deletion frees the pair for reuse"
    );
}
