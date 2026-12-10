use maelstrom_concord::concord::ctl::SourceLineList;

#[test]
fn empty_view_matches_alliance_line_section_format() {
    let lines = SourceLineList::new();

    assert_eq!(lines.view(), "\n--> Line\n\t\tLINE  : \n<-- Line");
}

#[test]
fn view_prints_source_when_it_changes_and_omits_repeats() {
    let mut lines = SourceLineList::new();
    lines.add(Some("alpha.ctl"), 3);
    lines.add(Some("alpha.ctl"), 8);
    lines.add(Some("beta.ctl"), 5);

    assert_eq!(
        lines.view(),
        "\n--> Line\n\t\tLINE  :   beta.ctl [5]  alpha.ctl [3]  [8]\n<-- Line"
    );
}

#[test]
fn view_marks_an_unqualified_source_after_a_named_source() {
    let mut lines = SourceLineList::new();
    lines.add(None, 1);
    lines.add(Some("a.ctl"), 2);

    assert_eq!(
        lines.view(),
        "\n--> Line\n\t\tLINE  :   a.ctl [2]  (null) [1]\n<-- Line"
    );
}

#[test]
fn view_formats_unqualified_lines_using_alliance_null_name_branch() {
    let mut lines = SourceLineList::new();
    lines.add(None, 11);
    lines.add(None, 12);

    assert_eq!(
        lines.view(),
        "\n--> Line\n\t\tLINE  :   [11]  [12]\n<-- Line"
    );
}
