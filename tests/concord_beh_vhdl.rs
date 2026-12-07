use maelstrom_concord::concord::beh::vhdl::{VhdlNameError, VhdlNames};

fn translate(names: &mut VhdlNames, name: &str) -> String {
    names.vhdl_name(name).expect("the name is not empty")
}

fn vector(names: &mut VhdlNames, name: &str) -> String {
    names
        .vector_name(name)
        .expect("the vector head is not empty")
}

#[test]
fn legal_names_are_only_lower_cased() {
    let mut names = VhdlNames::new();
    assert_eq!(translate(&mut names, "Data1"), "data1", "legal name");
}

#[test]
fn a_leading_digit_gets_a_v_prefix() {
    let mut names = VhdlNames::new();
    assert_eq!(translate(&mut names, "1a"), "v_a", "digit at position 0");
}

#[test]
fn an_inner_illegal_character_becomes_an_underscore() {
    let mut names = VhdlNames::new();
    assert_eq!(translate(&mut names, "a b"), "a_b", "space after a letter");
}

#[test]
fn adjacent_illegal_characters_get_a_v_between_underscores() {
    let mut names = VhdlNames::new();
    assert_eq!(
        translate(&mut names, "a$$b"),
        "a_v_b",
        "second illegal character"
    );
}

#[test]
fn a_trailing_underscore_gets_a_zero() {
    let mut names = VhdlNames::new();
    assert_eq!(
        translate(&mut names, "a$"),
        "a_0",
        "trailing illegal character"
    );
}

#[test]
fn each_non_ascii_byte_is_illegal() {
    let mut names = VhdlNames::new();
    assert_eq!(translate(&mut names, "\u{e9}"), "v_v_0", "two UTF-8 bytes");
}

#[test]
fn keywords_are_never_returned_as_is() {
    let mut names = VhdlNames::new();
    assert_eq!(
        translate(&mut names, "begin"),
        "begin_0",
        "keyword in the middle of the table"
    );
    assert_eq!(translate(&mut names, "abs"), "abs_0", "first keyword");
    assert_eq!(
        translate(&mut names, "XOR"),
        "xor_0",
        "last keyword, interned"
    );
}

#[test]
fn colliding_translations_get_increasing_suffixes() {
    let mut names = VhdlNames::new();
    assert_eq!(translate(&mut names, "a b"), "a_b", "first owner");
    assert_eq!(translate(&mut names, "a_b"), "a_b_0", "first collision");
    assert_eq!(translate(&mut names, "a+b"), "a_b_1", "second collision");
}

#[test]
fn a_name_keeps_the_translation_it_got_first() {
    let mut names = VhdlNames::new();
    let first = translate(&mut names, "a b");
    translate(&mut names, "a_b");
    assert_eq!(translate(&mut names, "a b"), first, "memoized translation");
}

#[test]
fn an_empty_name_is_rejected() {
    let mut names = VhdlNames::new();
    assert_eq!(
        names.vhdl_name(""),
        Err(VhdlNameError::EmptyName),
        "empty name"
    );
}

#[test]
fn default_dictionary_reserves_the_keywords() {
    let mut names = VhdlNames::default();
    assert_eq!(
        translate(&mut names, "signal"),
        "signal_0",
        "keyword reserved by default"
    );
    assert_eq!(
        names,
        {
            let mut expected = VhdlNames::new();
            translate(&mut expected, "signal");
            expected
        },
        "default equals new"
    );
}

#[test]
fn a_vector_without_separator_is_a_plain_translation() {
    let mut names = VhdlNames::new();
    assert_eq!(vector(&mut names, "Data"), "data", "no separator");
}

#[test]
fn a_space_turns_the_index_into_parentheses() {
    let mut names = VhdlNames::new();
    assert_eq!(
        vector(&mut names, "Data 3A"),
        "data (3a)",
        "space separator"
    );
}

#[test]
fn a_quote_keeps_the_attribute_after_the_translated_head() {
    let mut names = VhdlNames::new();
    assert_eq!(
        vector(&mut names, "Sig'Delayed"),
        "sig'delayed",
        "quote separator"
    );
}

#[test]
fn the_first_separator_wins_when_a_space_precedes_a_quote() {
    let mut names = VhdlNames::new();
    assert_eq!(vector(&mut names, "a b'c"), "a (b'c)", "space first");
}

#[test]
fn the_first_separator_wins_when_a_quote_precedes_a_space() {
    let mut names = VhdlNames::new();
    assert_eq!(vector(&mut names, "a'b c"), "a'b c", "quote first");
}

#[test]
fn a_vector_head_goes_through_the_keyword_check() {
    let mut names = VhdlNames::new();
    assert_eq!(vector(&mut names, "bus 3"), "bus_0 (3)", "keyword head");
}

#[test]
fn a_vector_without_head_is_rejected() {
    let mut names = VhdlNames::new();
    assert_eq!(
        names.vector_name(" 3"),
        Err(VhdlNameError::EmptyName),
        "empty head"
    );
}

#[test]
fn vhdl_name_error_explains_itself() {
    assert_eq!(
        VhdlNameError::EmptyName.to_string(),
        "an empty name has no VHDL translation",
        "message"
    );
}
