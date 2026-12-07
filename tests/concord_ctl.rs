use std::ffi::c_long;

use maelstrom_concord::concord::ctl::SourceLineList;

#[test]
fn source_lines_for_a_file_are_kept_in_ascending_order() {
    let mut lines = SourceLineList::new();

    for line in [13, 4, 9] {
        lines.add(Some("design.ctl"), c_long::from(line));
    }

    assert_eq!(
        lines
            .entries()
            .iter()
            .map(|entry| entry.line())
            .collect::<Vec<_>>(),
        vec![4, 9, 13],
        "source lines should be ordered ascending for each file"
    );
}

#[test]
fn duplicate_source_line_pairs_do_not_add_entries() {
    let mut lines = SourceLineList::new();
    let initial_name = String::from("design.ctl");
    let equivalent_name = String::from("design.ctl");
    lines.add(Some(&initial_name), 7);

    let duplicate_line = lines.add(Some(&equivalent_name), 7).line();

    assert_eq!(
        (lines.entries().len(), duplicate_line),
        (1, 7),
        "adding the same source and line should reuse its existing entry"
    );
}

#[test]
fn source_name_is_part_of_the_deduplication_key() {
    let mut lines = SourceLineList::new();
    lines.add(Some("first.ctl"), 7);
    lines.add(Some("second.ctl"), 7);
    lines.add(None, 7);

    assert_eq!(
        lines
            .entries()
            .iter()
            .map(|entry| (entry.source(), entry.line()))
            .collect::<Vec<_>>(),
        vec![(None, 7), (Some("second.ctl"), 7), (Some("first.ctl"), 7)],
        "equal line numbers from distinct or absent source names should remain distinct"
    );
}

#[test]
fn source_line_list_starts_empty() {
    let lines = SourceLineList::new();

    assert!(lines.is_empty(), "a new source-line list should be empty");
}
