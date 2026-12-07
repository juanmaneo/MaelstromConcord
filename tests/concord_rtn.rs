use maelstrom_concord::concord::rtn::*;

#[test]
fn direction_codes_and_names_match_upstream() {
    assert_eq!(
        (
            RTL_DIR_TYPE,
            [RTL_DIR_IN, RTL_DIR_OUT, RTL_DIR_INOUT, RTL_MAX_DIR_TYPE]
        ),
        (&["IN", "OUT", "INOUT"][..], [0, 1, 2, 3]),
        "RTL direction codes and labels should preserve the installed header and source"
    );
}

#[test]
fn kind_codes_and_names_match_upstream() {
    assert_eq!(
        (
            RTL_KIND_TYPE,
            [
                RTL_KIND_NONE,
                RTL_KIND_BUS,
                RTL_KIND_REGISTER,
                RTL_MAX_KIND_TYPE
            ]
        ),
        (&["NONE", "BUS", "REGISTER"][..], [0, 1, 2, 3]),
        "RTL kind codes and labels should preserve the installed header and source"
    );
}

#[test]
fn declaration_codes_and_names_match_upstream() {
    assert_eq!(
        (
            RTL_DECLAR_TYPE,
            [
                RTL_DECLAR_PORT,
                RTL_DECLAR_SIGNAL,
                RTL_DECLAR_CONSTANT,
                RTL_DECLAR_GENERIC,
                RTL_MAX_DECLAR_TYPE,
            ]
        ),
        (
            &["PORT", "SIGNAL", "CONSTANT", "GENERIC"][..],
            [0, 1, 2, 3, 4]
        ),
        "RTL declaration codes and labels should preserve the installed header and source"
    );
}

#[test]
fn assignment_codes_and_names_match_upstream() {
    assert_eq!(
        (
            RTL_ASG_TYPE,
            [
                RTL_ASG_COMBINATORIAL,
                RTL_ASG_MULTIPLEXOR,
                RTL_ASG_CONDITIONAL,
                RTL_ASG_REGISTER,
                RTL_ASG_TRISTATE,
                RTL_ASG_PULL_UP,
                RTL_ASG_PULL_DOWN,
                RTL_MAX_ASG_TYPE,
            ]
        ),
        (
            &[
                "COMBINATORIAL",
                "MULTIPLEXOR",
                "CONDITIONAL",
                "REGISTER",
                "TRISTATE",
                "PULL_UP",
                "PULL_DOWN",
            ][..],
            [0, 1, 2, 3, 4, 5, 6, 7]
        ),
        "RTL assignment codes and labels should preserve the installed header and source"
    );
}

#[test]
fn register_mode_codes_and_names_match_upstream() {
    assert_eq!(
        (
            RTL_ASG_REGISTER_TYPE,
            [
                RTL_ASG_REGISTER_NONE,
                RTL_ASG_REGISTER_SYNC,
                RTL_ASG_REGISTER_ASYNC,
                RTL_ASG_REGISTER_MIXED,
                RTL_MAX_ASG_REGISTER_TYPE,
            ]
        ),
        (&["NONE", "SYNC", "ASYNC", "MIXED"][..], [0, 1, 2, 3, 4]),
        "RTL register-mode codes and labels should preserve the installed header and source"
    );
}

#[test]
fn bivex_codes_and_names_match_upstream() {
    assert_eq!(
        (
            RTL_BIVEX_TYPE,
            [
                RTL_BIVEX_NONE,
                RTL_BIVEX_FALLING_EDGE,
                RTL_BIVEX_RISING_EDGE,
                RTL_BIVEX_ASYNC_RESET,
                RTL_BIVEX_ASYNC_SET,
                RTL_BIVEX_ASYNC_WEN,
                RTL_BIVEX_SYNC_RESET,
                RTL_BIVEX_SYNC_SET,
                RTL_BIVEX_SYNC_WEN,
                RTL_BIVEX_MULTIPLEXOR,
                RTL_BIVEX_CONDITIONAL,
                RTL_MAX_BIVEX_TYPE,
            ]
        ),
        (
            &[
                "NONE",
                "FALLING_EDGE",
                "RISING_EDGE",
                "ASYNC_RESET",
                "ASYNC_SET",
                "ASYNC_WEN",
                "SYNC_RESET",
                "SYNC_SET",
                "SYNC_WEN",
                "MULTIPLEXOR",
                "CONDITIONAL",
            ][..],
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
        ),
        "RTL BiVex codes and labels should preserve the installed header and source"
    );
}

#[test]
fn fsm_codes_match_upstream() {
    assert_eq!(
        (RTL_FSM_STANDARD, RTL_FSM_REGOUT, RTL_MAX_FSM_TYPE),
        (0, 1, 2),
        "RTL FSM codes should preserve the installed header values"
    );
}
