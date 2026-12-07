use std::ffi::c_long;

use maelstrom_concord::concord::fsm::*;

#[test]
fn port_direction_codes_match_upstream() {
    assert_eq!(
        [
            FSM_DIR_IN,
            FSM_DIR_OUT,
            FSM_DIR_INOUT,
            FSM_DIR_OUT_BUS,
            FSM_DIR_INOUT_BUS,
        ],
        [b'I', b'O', b'B', b'Z', b'T'],
        "FSM port directions should preserve the installed character codes"
    );
}

#[test]
fn port_type_codes_match_upstream() {
    assert_eq!(
        [
            FSM_TYPE_SEVERITY,
            FSM_TYPE_BOOLEAN,
            FSM_TYPE_BIT,
            FSM_TYPE_INTEGER,
            FSM_TYPE_MUX_BIT,
            FSM_TYPE_WOR_BIT,
            FSM_TYPE_REG_BIT,
            FSM_TYPE_NATURAL,
            FSM_TYPE_BIT_VEC,
            FSM_TYPE_MUX_VEC,
            FSM_TYPE_WOR_VEC,
            FSM_TYPE_REG_VEC,
            FSM_MAX_TYPE,
        ],
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
        "FSM port types and table size should preserve the installed header values"
    );
}

#[test]
fn port_type_name_table_matches_upstream() {
    assert_eq!(
        FSM_TYPE_NAME,
        &[
            "NONE", "SEVERITY", "BOOLEAN", "BIT", "INTEGER", "MUX_BIT", "WOR_BIT", "REG_BIT",
            "NATURAL", "BIT_VEC", "MUX_VEC", "WOR_VEC", "REG_VEC",
        ],
        "FSM port type labels should retain their source order and NONE entry"
    );
}

#[test]
fn stack_control_codes_and_names_match_upstream() {
    assert_eq!(
        (
            [FSM_CTRL_NOP, FSM_CTRL_PUSH, FSM_CTRL_POP, FSM_MAX_CTRL],
            FSM_CTRL_NAME,
        ),
        ([0, 1, 2, 3], &["NOP", "PUSH", "POP"][..]),
        "FSM stack control codes and labels should preserve the installed values"
    );
}

#[test]
fn flag_masks_match_upstream_bits() {
    assert_eq!(
        [
            FSM_STAR_MASK,
            FSM_FIRST_MASK,
            FSM_MIXED_RTL_MASK,
            FSM_MULTI_MASK,
            FSM_MULTI_LEAF_MASK,
        ],
        [
            c_long::from(1),
            c_long::from(2),
            c_long::from(1),
            c_long::from(2),
            c_long::from(4),
        ],
        "FSM flag masks should preserve the C long bit assignments"
    );
}

#[test]
fn empty_flags_start_with_no_bits_set() {
    assert_eq!(
        FsmFlags::empty().bits(),
        c_long::from(0),
        "a new FSM flag word should start clear"
    );
}

#[test]
fn state_flag_set_and_clear_preserve_other_bits() {
    let mut flags = FsmFlags::empty();
    flags.set_first_state();
    flags.set_star_state();
    flags.clear_first_state();

    assert_eq!(
        (flags.is_first_state(), flags.is_star_state(), flags.bits()),
        (false, true, FSM_STAR_MASK),
        "clearing the first-state bit should preserve the independent star-state bit"
    );

    flags.clear_star_state();
    assert_eq!(
        (flags.is_first_state(), flags.is_star_state(), flags.bits()),
        (false, false, c_long::from(0)),
        "clearing the star-state bit should leave both state flags clear"
    );
}

#[test]
fn transition_star_flag_can_be_set_tested_and_cleared() {
    let mut flags = FsmFlags::empty();
    flags.set_star_transition();
    let is_star = flags.is_star_transition();
    flags.clear_star_transition();

    assert_eq!(
        (is_star, flags.is_star_transition(), flags.bits()),
        (true, false, c_long::from(0)),
        "transition star helpers should set and clear the shared upstream star bit"
    );
}

#[test]
fn stack_star_flag_can_be_set_tested_and_cleared() {
    let mut flags = FsmFlags::empty();
    flags.set_star_stack();
    let is_star = flags.is_star_stack();
    flags.clear_star_stack();

    assert_eq!(
        (is_star, flags.is_star_stack(), flags.bits()),
        (true, false, c_long::from(0)),
        "stack star helpers should set and clear the shared upstream star bit"
    );
}

#[test]
fn figure_flag_helpers_preserve_unrelated_figure_bits() {
    let mut flags = FsmFlags::empty();
    flags.set_mixed_rtl_figure();
    flags.set_multi_figure();
    flags.set_multi_leaf_figure();
    flags.clear_multi_figure();

    assert_eq!(
        (
            flags.is_mixed_rtl_figure(),
            flags.is_multi_figure(),
            flags.is_multi_leaf_figure(),
            flags.bits(),
        ),
        (true, false, true, FSM_MIXED_RTL_MASK | FSM_MULTI_LEAF_MASK),
        "clearing the multi-FSM bit should preserve the other figure flags"
    );

    flags.clear_mixed_rtl_figure();
    flags.clear_multi_leaf_figure();
    assert_eq!(
        (
            flags.is_mixed_rtl_figure(),
            flags.is_multi_figure(),
            flags.is_multi_leaf_figure(),
            flags.bits(),
        ),
        (false, false, false, c_long::from(0)),
        "clearing the remaining figure bits should clear the entire figure flag word"
    );
}

#[test]
fn existing_unknown_flag_bits_are_preserved() {
    let flags = FsmFlags::from_bits(c_long::from(0x20));

    assert_eq!(
        flags.bits(),
        c_long::from(0x20),
        "wrapping an existing C flag word should preserve unrecognized bits"
    );
}
