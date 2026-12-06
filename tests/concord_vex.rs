use maelstrom_concord::concord::vex::LogicLiteral;

const LITERALS: [LogicLiteral; 9] = [
    LogicLiteral::Uninitialized,
    LogicLiteral::Unknown,
    LogicLiteral::Zero,
    LogicLiteral::One,
    LogicLiteral::Tristate,
    LogicLiteral::WeakUnknown,
    LogicLiteral::WeakZero,
    LogicLiteral::WeakOne,
    LogicLiteral::DontCare,
];

const LITERAL_CHARS: [char; 9] = ['u', 'x', '0', '1', 'z', 'w', 'l', 'h', '-'];

#[test]
fn literal_ids_and_characters_match_alliance_constants() {
    for (id, literal) in LITERALS.into_iter().enumerate() {
        assert_eq!(literal.id(), id as i32);
        assert_eq!(LogicLiteral::from_id(id as i32), Some(literal));
        assert_eq!(literal.as_char(), LITERAL_CHARS[id]);
        assert_eq!(LogicLiteral::from_char(LITERAL_CHARS[id]), Some(literal));
    }

    assert_eq!(LogicLiteral::from_id(-1), None);
    assert_eq!(LogicLiteral::from_id(9), None);
    assert_eq!(LogicLiteral::from_id(i32::MAX), None);
    assert_eq!(LogicLiteral::from_char('U'), None);
    assert_eq!(LogicLiteral::from_char('?'), None);
    assert_eq!(LogicLiteral::from_char('\0'), None);
}

#[test]
fn unary_literal_results_match_alliance_truth_table() {
    let expected = ['u', 'x', '1', '0', 'x', 'x', '1', '0', 'x'];

    for (literal, expected) in LITERALS.into_iter().zip(expected) {
        assert_eq!(literal.logical_not().as_char(), expected);
    }
}

#[test]
fn binary_literal_results_match_alliance_truth_tables_for_all_pairs() {
    let expected_and = [
        "uu0uuu0uu",
        "ux0xxxx0x",
        "000000000",
        "ux01xx01x",
        "ux0xxxx0x",
        "ux0xxxx0x",
        "000000000",
        "ux01xx01x",
        "ux0xxxx0x",
    ];
    let expected_or = [
        "uuu1uuu1u",
        "uxx1xxx1x",
        "ux01xx01x",
        "111111111",
        "uxx1xxx1x",
        "uxx1xxx1x",
        "ux01xx01x",
        "111111111",
        "uxx1xxx1x",
    ];
    let expected_xor = [
        "uuuuuuuuu",
        "uxxxxxxxx",
        "ux01xx01x",
        "ux10xx10x",
        "uxxxxxxxx",
        "uxxxxxxxx",
        "ux01xx01x",
        "ux10xx10x",
        "uxxxxxxxx",
    ];

    for (left_index, left) in LITERALS.into_iter().enumerate() {
        for (right_index, right) in LITERALS.into_iter().enumerate() {
            assert_eq!(
                left.logical_and(right).as_char(),
                expected_and[left_index].as_bytes()[right_index] as char,
                "AND inputs {left:?}, {right:?}"
            );
            assert_eq!(
                left.logical_or(right).as_char(),
                expected_or[left_index].as_bytes()[right_index] as char,
                "OR inputs {left:?}, {right:?}"
            );
            assert_eq!(
                left.logical_xor(right).as_char(),
                expected_xor[left_index].as_bytes()[right_index] as char,
                "XOR inputs {left:?}, {right:?}"
            );
        }
    }
}
