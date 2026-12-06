use maelstrom_concord::concord::aut::HashTable;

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
