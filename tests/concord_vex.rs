use maelstrom_concord::concord::vex::{
    LogicLiteral, NodeFlags, NodeKind, NodeProperty, Operator as VexOperator, StandardFunction,
    VectorRange, VhdlType, ViewLanguage, integer_bit_width, interval_bit_width,
};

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

#[test]
fn operator_codes_names_classifications_and_verilog_names_match_alliance() {
    let operators: [(VexOperator, &str, u8, Option<&str>); 50] = [
        (VexOperator::Concat, "&", 3, Some(",")),
        (VexOperator::Not, "NOT", 0, Some("~")),
        (VexOperator::Neg, "NEG", 0, Some("-")),
        (VexOperator::Event, "EVENT", 0, None),
        (VexOperator::Or, "OR", 3, Some("|")),
        (VexOperator::And, "AND", 3, Some("&")),
        (VexOperator::Xor, "XOR", 3, Some("^")),
        (VexOperator::Nor, "NOR", 3, Some("#")),
        (VexOperator::Nand, "NAND", 3, Some("#")),
        (VexOperator::Nxor, "XNOR", 3, Some("#")),
        (VexOperator::Equal, "=", 2, Some("==")),
        (VexOperator::NotEqual, "/=", 2, Some("!=")),
        (VexOperator::LessThan, "<", 2, Some("<")),
        (VexOperator::LessEqual, "<=", 2, Some("<=")),
        (VexOperator::GreaterThan, ">", 2, Some(">")),
        (VexOperator::GreaterEqual, ">=", 2, Some(">=")),
        (VexOperator::Add, "+", 3, Some("+")),
        (VexOperator::Subtract, "-", 2, Some("-")),
        (VexOperator::Multiply, "*", 3, Some("*")),
        (VexOperator::Divide, "/", 2, Some("/")),
        (VexOperator::Exponent, "**", 2, Some("**")),
        (VexOperator::Modulo, "MOD", 2, Some("%")),
        (VexOperator::Remainder, "REM", 2, Some("%")),
        (VexOperator::To, "TO", 3, None),
        (VexOperator::Downto, "DOWNTO", 3, None),
        (VexOperator::Index, "INDEX", 2, None),
        (VexOperator::Left, "LEFT", 0, None),
        (VexOperator::Right, "RIGHT", 0, None),
        (VexOperator::Low, "LOW", 0, None),
        (VexOperator::High, "HIGH", 0, None),
        (VexOperator::Length, "LENGTH", 0, None),
        (VexOperator::Range, "RANGE", 0, None),
        (VexOperator::ReverseRange, "REV_RANGE", 0, None),
        (VexOperator::Driver, "DRIVER", 0, None),
        (VexOperator::Ift, "IFT", 2, Some("IFT")),
        (VexOperator::Array, "ARRAY", 4, None),
        (VexOperator::IndexN, "INDEX_N", 3, None),
        (VexOperator::Others, "OTHERS =>", 0, None),
        (VexOperator::NumBit, "NUM_BIT", 2, None),
        (VexOperator::Abs, "ABS", 0, None),
        (VexOperator::Af, "AF", 0, None),
        (VexOperator::Ag, "AG", 0, None),
        (VexOperator::Ax, "AX", 0, None),
        (VexOperator::Au, "AU", 2, None),
        (VexOperator::Ef, "EF", 0, None),
        (VexOperator::Eg, "EG", 0, None),
        (VexOperator::Ex, "EX", 0, None),
        (VexOperator::Eu, "EU", 2, None),
        (VexOperator::Equiv, "<->", 2, None),
        (VexOperator::Imply, "->", 2, None),
    ];
    let negative_operators = [
        VexOperator::Not,
        VexOperator::Nor,
        VexOperator::Nand,
        VexOperator::Nxor,
    ];

    assert_eq!(VexOperator::MAX_OPERATOR, 50);
    for (code, (operator, name, operand_code, verilog_name)) in operators.into_iter().enumerate() {
        let code = i64::try_from(code).expect("operator code fits in i64");
        assert_eq!(operator.code(), code);
        assert_eq!(VexOperator::from_code(code), Some(operator));
        assert_eq!(operator.name(), name);
        assert_eq!(VexOperator::from_name(name), Some(operator));
        assert_eq!(operator.operand_class_code(), operand_code);
        assert_eq!(operator.is_unary(), operand_code == 0);
        assert_eq!(operator.is_non_unary(), operand_code != 0);
        assert_eq!(operator.is_ternary(), operand_code == 3);
        assert_eq!(
            operator.is_negative(),
            negative_operators.contains(&operator)
        );
        assert_eq!(
            operator.is_positive(),
            !negative_operators.contains(&operator)
        );
        assert_eq!(operator.verilog_name(), verilog_name);
    }

    assert_eq!(VexOperator::from_code(-1), None);
    assert_eq!(VexOperator::from_code(50), None);
    assert_eq!(VexOperator::from_code(i64::MIN), None);
    assert_eq!(VexOperator::from_name("or"), None);
    assert_eq!(VexOperator::from_name(""), None);
}

#[test]
fn view_language_codes_match_alliance_constants() {
    for (code, language) in [(0, ViewLanguage::Vhdl), (1, ViewLanguage::Verilog)] {
        assert_eq!(ViewLanguage::from_code(code), Some(language));
        assert_eq!(language.code(), code);
    }

    assert_eq!(ViewLanguage::from_code(-1), None);
    assert_eq!(ViewLanguage::from_code(2), None);
    assert_eq!(ViewLanguage::from_code(i32::MAX), None);
}

#[test]
fn node_kind_codes_match_alliance_type_masks() {
    for (code, kind) in [
        (0x1000, NodeKind::Atom),
        (0x2000, NodeKind::Operator),
        (0x4000, NodeKind::Function),
    ] {
        assert_eq!(NodeKind::from_code(code), Some(kind));
        assert_eq!(kind.code(), code);
        assert_eq!(NodeFlags::from_raw(code).kind(), Some(kind));
    }

    assert_eq!(NodeKind::from_code(0), None);
    assert_eq!(NodeKind::from_code(0x3000), None);
    assert_eq!(NodeKind::from_code(0x8000), None);
    assert_eq!(NodeFlags::from_raw(0).kind(), None);
    assert_eq!(NodeFlags::from_raw(0x3000).kind(), None);
}

#[test]
fn node_property_masks_toggle_independently_and_preserve_raw_bits() {
    let properties = [
        (NodeProperty::Tag, 0x8000),
        (NodeProperty::AtomLiteral, 0x0100),
        (NodeProperty::Signed, 0x0200),
        (NodeProperty::Bit, 0x0400),
        (NodeProperty::Down, 0x0800),
        (NodeProperty::VariableWidth, 0x0080),
        (NodeProperty::User1, 0x0020),
        (NodeProperty::User2, 0x0040),
    ];

    for (property, mask) in properties {
        let mut flags = NodeFlags::from_raw(0x5a5a & !mask);
        assert!(!flags.has(property));
        flags.set(property, true);
        assert!(flags.has(property));
        assert_eq!(flags.raw(), (0x5a5a & !mask) | mask);
        flags.set(property, false);
        assert!(!flags.has(property));
        assert_eq!(flags.raw(), 0x5a5a & !mask);
    }

    assert_eq!(NodeFlags::default().raw(), 0);
    assert_eq!(NodeFlags::from_raw(u16::MAX).raw(), u16::MAX);
}

#[test]
fn node_kind_and_vhdl_type_updates_preserve_unrelated_bits() {
    let mut flags = NodeFlags::from_raw(0xa5e7);
    flags.set_kind(NodeKind::Atom);
    assert_eq!(flags.kind(), Some(NodeKind::Atom));
    assert_eq!(flags.raw(), (0xa5e7 & !0x7000) | 0x1000);

    flags.set_kind(NodeKind::Function);
    assert_eq!(flags.kind(), Some(NodeKind::Function));
    assert_eq!(flags.raw(), (0xa5e7 & !0x7000) | 0x4000);

    flags.set_vhdl_type_code(0x001b);
    assert_eq!(flags.vhdl_type_code(), 0x001b);
    assert_eq!(
        flags.raw(),
        ((0xa5e7 & !0x7000) | 0x4000) & !0x001f | 0x001b
    );
    assert_eq!(flags.vhdl_type(), None);

    flags.set_vhdl_type_code(0x003f);
    assert_eq!(flags.vhdl_type_code(), 0x001f);
}

#[test]
fn node_flags_decode_every_declared_and_reserved_vhdl_type_code() {
    let declared_types = [
        VhdlType::Severity,
        VhdlType::Boolean,
        VhdlType::Character,
        VhdlType::String,
        VhdlType::Bit,
        VhdlType::Integer,
        VhdlType::Natural,
        VhdlType::BitVector,
        VhdlType::StdUlogic,
        VhdlType::StdLogic,
        VhdlType::StdUlogicVector,
        VhdlType::StdLogicVector,
        VhdlType::X01,
        VhdlType::X01Z,
        VhdlType::Ux01,
        VhdlType::Ux01Z,
        VhdlType::Unsigned,
        VhdlType::Signed,
        VhdlType::SmallInt,
        VhdlType::RegBit,
        VhdlType::RegVector,
        VhdlType::MuxBit,
        VhdlType::MuxVector,
        VhdlType::WorBit,
        VhdlType::WorVector,
        VhdlType::Enumerate,
        VhdlType::Array,
    ];

    for (code, expected) in declared_types.into_iter().enumerate() {
        let code = u16::try_from(code).expect("declared type code fits in u16");
        let flags = NodeFlags::from_raw(0xffe0 | code);
        assert_eq!(flags.vhdl_type_code(), code);
        assert_eq!(flags.vhdl_type(), Some(expected));
    }

    for code in 27_u16..32 {
        let flags = NodeFlags::from_raw(0xffe0 | code);
        assert_eq!(flags.vhdl_type_code(), code);
        assert_eq!(flags.vhdl_type(), None);
    }
}
