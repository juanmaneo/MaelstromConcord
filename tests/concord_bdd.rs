use maelstrom_concord::concord::bdd::{
    AuxiliaryMode, FLAG_NUMBER_MASK, Flag, HashNodeSentinel, Index, InputMode, MAX_FLAG,
    MAX_REFERENCE, MAX_SHORT, MAX_VARIABLE, MIN_VARIABLE, Mark, Operation, RESET_HASH_OPERATION,
    Reference, Short, SupportType, SystemFlag, Variable,
};

#[test]
fn operation_codes_match_alliance_constants() {
    let operations = [
        (Operation::Restrict, 0x0001_0000),
        (Operation::Compose, 0x0002_0000),
        (Operation::SimplifyDontCareOn, 0x0004_0000),
        (Operation::SimplifyDontCareOff, 0x0008_0000),
        (Operation::Intersect, 0x0010_0000),
        (Operation::Cofactor, 0x0020_0000),
        (Operation::Substitute, 0x0040_0000),
        (Operation::Exist, 0x0080_0000),
        (Operation::ExistMissing, 0x0100_0000),
        (Operation::Reduce, 0x0200_0000),
        (Operation::RelationalProduct, 0x0400_0000),
    ];

    assert_eq!(Operation::MASK, 0x03ff_0000);
    for (operation, code) in operations {
        assert_eq!(operation.code(), code);
        assert_eq!(Operation::from_code(code), Some(operation));
    }
    assert_eq!(Operation::from_code(0), None);
    assert_eq!(Operation::from_code(Operation::MASK), None);
}

#[test]
fn bdd_index_sentinels_and_integer_limits_match_header_types() {
    assert_eq!(Index::ZERO.raw(), 0);
    assert_eq!(Index::ONE.raw(), 1);
    assert_eq!(Index::MIN.raw(), 2);
    assert_eq!(Index::MAX.raw(), u16::MAX);
    assert!(Index::ZERO.is_terminal());
    assert!(Index::ONE.is_terminal());
    assert!(!Index::MIN.is_terminal());
    assert!(!Index::MAX.is_terminal());
    assert!(!Index::from_raw(42).is_terminal());

    assert_eq!(MAX_VARIABLE, 65_533);
    assert_eq!(MIN_VARIABLE, u16::MAX);
    assert_eq!(MAX_REFERENCE, u16::MAX);
    assert_eq!(MAX_SHORT, u16::MAX);
}

#[test]
fn scalar_types_and_remaining_header_constants_match_alliance() {
    assert_eq!(std::mem::size_of::<Reference>(), std::mem::size_of::<u16>());
    assert_eq!(std::mem::size_of::<Mark>(), std::mem::size_of::<u8>());
    assert_eq!(std::mem::size_of::<Flag>(), std::mem::size_of::<u8>());
    assert_eq!(std::mem::size_of::<Variable>(), std::mem::size_of::<u16>());
    assert_eq!(std::mem::size_of::<Short>(), std::mem::size_of::<u16>());

    let reference: Reference = u16::MAX;
    let mark: Mark = u8::MAX;
    let flag: Flag = FLAG_NUMBER_MASK;
    let variable: Variable = MAX_VARIABLE;
    let short: Short = MAX_SHORT;
    assert_eq!(reference, u16::MAX);
    assert_eq!(mark, u8::MAX);
    assert_eq!(flag, 1);
    assert_eq!(variable, 65_533);
    assert_eq!(short, u16::MAX);
    assert_eq!(MAX_FLAG, u8::MAX);
    assert_eq!(RESET_HASH_OPERATION, 0);

    for (sentinel, code) in [(HashNodeSentinel::Empty, 0), (HashNodeSentinel::Deleted, 1)] {
        assert_eq!(sentinel.code(), code);
        assert_eq!(HashNodeSentinel::from_code(code), Some(sentinel));
    }
    assert_eq!(HashNodeSentinel::from_code(2), None);
}

#[test]
fn support_and_input_mode_codes_match_alliance_constants() {
    assert_eq!(SupportType::Chain.code(), 0);
    assert_eq!(SupportType::PType.code(), 1);
    assert_eq!(SupportType::from_code(0), Some(SupportType::Chain));
    assert_eq!(SupportType::from_code(1), Some(SupportType::PType));
    assert_eq!(SupportType::from_code(2), None);

    let input_modes = [
        (InputMode::First, 0),
        (InputMode::Last, 1),
        (InputMode::Before, 2),
        (InputMode::After, 3),
        (InputMode::Impose, 4),
    ];
    for (mode, code) in input_modes {
        assert_eq!(mode.code(), code);
        assert_eq!(InputMode::from_code(code), Some(mode));
    }
    assert_eq!(InputMode::from_code(5), None);

    assert_eq!(AuxiliaryMode::Single.code(), 0);
    assert_eq!(AuxiliaryMode::Global.code(), 1);
    assert_eq!(AuxiliaryMode::from_code(0), Some(AuxiliaryMode::Single));
    assert_eq!(AuxiliaryMode::from_code(1), Some(AuxiliaryMode::Global));
    assert_eq!(AuxiliaryMode::from_code(2), None);
}

#[test]
fn system_flag_masks_match_alliance_constants() {
    let flags = [
        (SystemFlag::ReorderOn, 0x0001),
        (SystemFlag::Reorder, 0x0002),
        (SystemFlag::ExplosionOn, 0x0004),
        (SystemFlag::Explosion, 0x0008),
        (SystemFlag::SwapVariable, 0x0010),
        (SystemFlag::NoWarning, 0x0020),
    ];
    for (flag, mask) in flags {
        assert_eq!(flag.mask(), mask);
    }
}
