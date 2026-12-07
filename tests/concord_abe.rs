use maelstrom_concord::concord::abe::BehaviorDictionary;

#[test]
fn behavior_dictionary_returns_zero_for_missing_key_context_and_valid_field() {
    let dictionary = BehaviorDictionary::new();

    for field in 0..=7 {
        assert_eq!(dictionary.check("missing", "context", field), 0);
    }
}

#[test]
fn behavior_dictionary_stores_all_fields_independently_by_key_and_context() {
    let mut dictionary = BehaviorDictionary::new();

    for field in 0..=6 {
        dictionary.add("figure", "signal", field, field as i64 - 3);
    }
    dictionary.add("figure", "signal", 7, 12_345_678_901);

    for field in 0..=6 {
        assert_eq!(
            dictionary.check("figure", "signal", field),
            field as i64 - 3
        );
    }
    assert_eq!(dictionary.check("figure", "signal", 7), 12_345_678_901);
    assert_eq!(dictionary.check("figure", "other-signal", 0), 0);
    assert_eq!(dictionary.check("other-figure", "signal", 0), 0);
}

#[test]
fn new_behavior_records_initialize_every_field_to_zero() {
    let mut dictionary = BehaviorDictionary::new();
    dictionary.add("figure", "signal", 7, 1);

    for field in 0..=6 {
        assert_eq!(dictionary.check("figure", "signal", field), 0);
    }
}

#[test]
fn behavior_dictionary_narrows_short_fields_to_the_low_signed_sixteen_bits() {
    let mut dictionary = BehaviorDictionary::new();

    dictionary.add("figure", "signal", 0, 32_768);
    dictionary.add("figure", "signal", 1, -32_769);

    assert_eq!(dictionary.check("figure", "signal", 0), -32_768);
    assert_eq!(dictionary.check("figure", "signal", 1), 32_767);
}

#[test]
fn behavior_dictionary_overwrites_fields_and_treats_stored_zero_like_a_miss() {
    let mut dictionary = BehaviorDictionary::new();

    dictionary.add("figure", "signal", 2, 17);
    dictionary.add("figure", "signal", 2, -9);
    assert_eq!(dictionary.check("figure", "signal", 2), -9);

    dictionary.add("figure", "signal", 2, 0);
    assert_eq!(dictionary.check("figure", "signal", 2), 0);
}

#[test]
fn unsupported_fields_read_as_zero_and_writes_do_not_change_valid_fields() {
    let mut dictionary = BehaviorDictionary::new();

    dictionary.add("figure", "signal", -1, 99);
    dictionary.add("figure", "signal", 8, 99);
    dictionary.add("figure", "signal", i64::MAX, 99);
    dictionary.add("figure", "signal", 0, 7);

    assert_eq!(dictionary.check("figure", "signal", -1), 0);
    assert_eq!(dictionary.check("figure", "signal", 8), 0);
    assert_eq!(dictionary.check("figure", "signal", 0), 7);
}

#[test]
fn behavior_dictionary_clear_releases_entries_and_can_be_reused() {
    let mut dictionary = BehaviorDictionary::new();
    dictionary.add("figure", "signal", 7, 42);

    dictionary.clear();
    assert_eq!(dictionary.check("figure", "signal", 7), 0);
    assert!(dictionary.is_empty());

    dictionary.add("figure", "signal", 7, 24);
    assert_eq!(dictionary.check("figure", "signal", 7), 24);
}

#[test]
fn behavior_dictionary_uses_rust_string_value_equality_for_names() {
    let mut dictionary = BehaviorDictionary::new();
    let inserted_key = String::from("figure");
    let queried_key = format!("{}", "figure");
    let inserted_context = String::from("signal");
    let queried_context = format!("{}", "signal");

    dictionary.add(&inserted_key, &inserted_context, 0, 5);

    assert_eq!(dictionary.check(&queried_key, &queried_context, 0), 5);
}
