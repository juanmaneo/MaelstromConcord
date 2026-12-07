use std::cmp::Ordering;

use maelstrom_concord::concord::mbk::util::{
    NameTable, concat_name, find_in_segment, lowercase, natural_cmp, uppercase, vector_index,
    vector_radical, vectorize,
};

#[test]
fn name_table_canonicalizes_and_reuses_alliance_names() {
    let mut names = NameTable::new();
    assert!(names.is_empty(), "a new MBK name table should be empty");
    assert_eq!(names.intern("DataBus"), "databus");
    assert_eq!(names.intern("DATABUS"), "databus");
    assert_eq!(names.find("Databus"), Some(String::from("databus")));
    assert_eq!(names.find("missing"), None);
    assert_eq!(names.len(), 1);
    assert!(!names.is_empty());
}

#[test]
fn string_helpers_match_alliance_case_search_and_concatenation() {
    assert_eq!(lowercase("VDD.Core"), "vdd.core");
    assert_eq!(uppercase("vdd.Core"), "VDD.CORE");
    assert_eq!(find_in_segment("chip.vdd.core", "or", Some('.')), Some(10));
    assert_eq!(find_in_segment("chip.vdd.core", "dd", Some('.')), None);
    assert_eq!(find_in_segment("chip.vdd.core", "", Some('.')), Some(9));
    assert_eq!(find_in_segment("chip.core", "ip", None), Some(2));
    assert_eq!(find_in_segment("chip.core", "ip", Some('/')), Some(2));
    assert_eq!(find_in_segment("chip.core", "missing", None), None);

    let mut names = NameTable::new();
    assert_eq!(concat_name(&mut names, "Chip", "Core", '.'), "chip.core");
    assert_eq!(names.find("CHIP.CORE"), Some(String::from("chip.core")));
}

#[test]
fn vector_names_follow_alliance_separator_and_case_rules() {
    let mut names = NameTable::new();
    assert_eq!(vectorize(&mut names, "DataBus", 10), "databus 10");
    assert_eq!(vector_radical("DataBus 10"), "databus");
    assert_eq!(vector_radical("DataBus"), "DataBus");
    assert_eq!(vector_index("databus 10"), Some(10));
    assert_eq!(vector_index("databus -2"), Some(-2));
    assert_eq!(vector_index("databus +3tail"), Some(3));
    assert_eq!(vector_index("databus nonsense"), Some(0));
    assert_eq!(vector_index("databus +"), Some(0));
    assert_eq!(vector_index("databus  4"), Some(4));
}

#[test]
fn vector_index_reports_missing_or_unrepresentable_indexes() {
    assert_eq!(vector_index("databus"), None);
    assert_eq!(vector_index("databus 2147483648"), None);
    assert_eq!(vector_index("databus 9223372036854775810"), None);
    assert_eq!(vector_index("databus 9223372036854775808"), None);
}

#[test]
fn natural_name_comparison_matches_upstream_field_and_length_order() {
    assert_eq!(natural_cmp("item 2", "item 10"), Ordering::Less);
    assert_eq!(natural_cmp("alpha 20", "beta 1"), Ordering::Less);
    assert_eq!(natural_cmp("same", "same"), Ordering::Equal);
    assert_eq!(natural_cmp("a 2", "a 1"), Ordering::Greater);
    assert_eq!(natural_cmp("one\ttwo", "one two"), Ordering::Less);
}
