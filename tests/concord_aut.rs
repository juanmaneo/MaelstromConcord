use maelstrom_concord::concord::aut::{HashTable, HashTable2, aut_basename};

#[test]
fn basename_matches_alliance_path_and_extension_rules() {
    for (path, extension, expected) in [
        ("/tmp/design.vhd", Some("vhd"), "design"),
        ("dir/design.vhd///", Some("vhd"), "design"),
        ("design.vhd", Some("VHD"), "design.vhd"),
        ("design.vhd", Some(".vhd"), "design.vhd"),
        (".vhd", Some("vhd"), ""),
        ("name.", Some(""), "name"),
        ("name", Some("name"), "name"),
        ("", None, "."),
        ("////", None, "/"),
        ("a//b/", None, "b"),
        ("a/..", None, ".."),
        ("file.vhd\0ignored", Some("vhd\0ignored"), "file"),
    ] {
        assert_eq!(
            aut_basename(path, extension),
            expected,
            "{path:?} {extension:?}"
        );
    }
}

#[test]
fn hash_table_add_search_and_duplicate_update_by_string_key() {
    let mut table = HashTable::new(3);
    assert!(table.is_empty());

    let inserted = table.add("clock", 42);
    assert_eq!(inserted.key(), "clock");
    assert_eq!(inserted.value(), 42);
    assert!(!table.is_empty());
    assert_eq!(
        table
            .search("clock")
            .map(|entry| (entry.key(), entry.value())),
        Some(("clock", 42))
    );
    assert_eq!(table.search("missing"), None);
    assert_eq!(table.len(), 1);

    let updated = table.add("clock", -7);
    assert_eq!(updated.value(), -7);
    assert_eq!(table.len(), 1);
    assert_eq!(
        table
            .iter()
            .map(|entry| (entry.key(), entry.value()))
            .collect::<Vec<_>>(),
        vec![("clock", -7)],
        "a single-key table view should expose the updated stored entry"
    );
}

#[test]
fn two_key_hash_table_add_search_and_update_by_string_value() {
    let mut table = HashTable2::new(3);
    assert!(table.is_empty());

    let inserted = table.add("module", "clock", 41);
    assert_eq!(inserted.key1(), "module");
    assert_eq!(inserted.key2(), "clock");
    assert_eq!(inserted.value(), 41);
    table.add("module", "reset", 42);
    table.add("other-module", "clock", 43);

    let equivalent_keys = String::from("module");
    let equivalent_context = String::from("clock");
    assert_eq!(
        table
            .search(&equivalent_keys, &equivalent_context)
            .map(|element| (element.key1(), element.key2(), element.value())),
        Some(("module", "clock", 41))
    );
    assert_eq!(table.search("module", "missing"), None);
    assert_eq!(table.search("missing", "clock"), None);
    assert_eq!(table.len(), 3);

    assert_eq!(table.add("module", "clock", -1).value(), -1);
    assert_eq!(table.len(), 3);
    assert_eq!(
        table.iter().map(|element| element.value()).sum::<i64>(),
        84,
        "a two-key table view should include each stored pair exactly once"
    );
}

#[test]
fn two_key_hash_table_delete_and_reset_remove_empty_key_buckets() {
    let mut table = HashTable2::new(1);
    table.add("module", "clock", 1);
    table.add("module", "reset", 2);

    assert!(table.delete("module", "clock"));
    assert!(!table.delete("module", "clock"));
    assert_eq!(table.len(), 1);
    assert_eq!(
        table.search("module", "reset").map(|entry| entry.value()),
        Some(2)
    );
    assert!(table.delete("module", "reset"));
    assert!(table.is_empty());
    assert!(!table.delete("module", "missing"));

    table.add("module", "clock", 3);
    table.add("other", "reset", 4);
    table.reset();
    assert_eq!(table.len(), 0);
    assert!(table.is_empty());
    assert!(table.search("module", "clock").is_none());
}

#[test]
fn hash_table_delete_and_reset_clear_entries() {
    let mut table = HashTable::new(1);
    table.add("first", 1);
    table.add("second", 2);

    assert!(table.delete("first"));
    assert!(!table.delete("first"));
    assert_eq!(table.search("first"), None);
    assert_eq!(table.len(), 1);

    table.reset();
    assert_eq!(table.len(), 0);
    assert!(table.is_empty());
    assert!(table.search("second").is_none());

    table.add("first", 3);
    assert_eq!(table.search("first").map(|entry| entry.value()), Some(3));
}
