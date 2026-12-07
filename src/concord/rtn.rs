/// Header files installed by the upstream Alliance `rtn` package.
pub const UPSTREAM_HEADERS: &[&str] = &["rtn.h"];

/// RTL input direction code.
pub const RTL_DIR_IN: i32 = 0;
/// RTL output direction code.
pub const RTL_DIR_OUT: i32 = 1;
/// RTL bidirectional direction code.
pub const RTL_DIR_INOUT: i32 = 2;
/// Number of RTL direction codes.
pub const RTL_MAX_DIR_TYPE: i32 = 3;

/// RTL no-kind code.
pub const RTL_KIND_NONE: i32 = 0;
/// RTL bus-kind code.
pub const RTL_KIND_BUS: i32 = 1;
/// RTL register-kind code.
pub const RTL_KIND_REGISTER: i32 = 2;
/// Number of RTL kind codes.
pub const RTL_MAX_KIND_TYPE: i32 = 3;

/// RTL port declaration code.
pub const RTL_DECLAR_PORT: i32 = 0;
/// RTL signal declaration code.
pub const RTL_DECLAR_SIGNAL: i32 = 1;
/// RTL constant declaration code.
pub const RTL_DECLAR_CONSTANT: i32 = 2;
/// RTL generic declaration code.
pub const RTL_DECLAR_GENERIC: i32 = 3;
/// Number of RTL declaration codes.
pub const RTL_MAX_DECLAR_TYPE: i32 = 4;

/// RTL combinatorial assignment code.
pub const RTL_ASG_COMBINATORIAL: i32 = 0;
/// RTL multiplexor assignment code.
pub const RTL_ASG_MULTIPLEXOR: i32 = 1;
/// RTL conditional assignment code.
pub const RTL_ASG_CONDITIONAL: i32 = 2;
/// RTL register assignment code.
pub const RTL_ASG_REGISTER: i32 = 3;
/// RTL tristate assignment code.
pub const RTL_ASG_TRISTATE: i32 = 4;
/// RTL pull-up assignment code.
pub const RTL_ASG_PULL_UP: i32 = 5;
/// RTL pull-down assignment code.
pub const RTL_ASG_PULL_DOWN: i32 = 6;
/// Number of RTL assignment codes.
pub const RTL_MAX_ASG_TYPE: i32 = 7;

/// RTL no-register-mode code.
pub const RTL_ASG_REGISTER_NONE: i32 = 0;
/// RTL synchronous-register mode code.
pub const RTL_ASG_REGISTER_SYNC: i32 = 1;
/// RTL asynchronous-register mode code.
pub const RTL_ASG_REGISTER_ASYNC: i32 = 2;
/// RTL mixed-register mode code.
pub const RTL_ASG_REGISTER_MIXED: i32 = 3;
/// Number of RTL register-mode codes.
pub const RTL_MAX_ASG_REGISTER_TYPE: i32 = 4;

/// RTL no-BiVex code.
pub const RTL_BIVEX_NONE: i32 = 0;
/// RTL falling-edge BiVex code.
pub const RTL_BIVEX_FALLING_EDGE: i32 = 1;
/// RTL rising-edge BiVex code.
pub const RTL_BIVEX_RISING_EDGE: i32 = 2;
/// RTL asynchronous-reset BiVex code.
pub const RTL_BIVEX_ASYNC_RESET: i32 = 3;
/// RTL asynchronous-set BiVex code.
pub const RTL_BIVEX_ASYNC_SET: i32 = 4;
/// RTL asynchronous-write-enable BiVex code.
pub const RTL_BIVEX_ASYNC_WEN: i32 = 5;
/// RTL synchronous-reset BiVex code.
pub const RTL_BIVEX_SYNC_RESET: i32 = 6;
/// RTL synchronous-set BiVex code.
pub const RTL_BIVEX_SYNC_SET: i32 = 7;
/// RTL synchronous-write-enable BiVex code.
pub const RTL_BIVEX_SYNC_WEN: i32 = 8;
/// RTL multiplexor BiVex code.
pub const RTL_BIVEX_MULTIPLEXOR: i32 = 9;
/// RTL conditional BiVex code.
pub const RTL_BIVEX_CONDITIONAL: i32 = 10;
/// Number of RTL BiVex codes.
pub const RTL_MAX_BIVEX_TYPE: i32 = 11;

/// RTL standard FSM code.
pub const RTL_FSM_STANDARD: i32 = 0;
/// RTL registered-output FSM code.
pub const RTL_FSM_REGOUT: i32 = 1;
/// Number of RTL FSM codes.
pub const RTL_MAX_FSM_TYPE: i32 = 2;

/// Names corresponding to the upstream `RTL_DIR_*` codes.
pub const RTL_DIR_TYPE: &[&str] = &["IN", "OUT", "INOUT"];
/// Names corresponding to the upstream `RTL_KIND_*` codes.
pub const RTL_KIND_TYPE: &[&str] = &["NONE", "BUS", "REGISTER"];
/// Names corresponding to the upstream `RTL_DECLAR_*` codes.
pub const RTL_DECLAR_TYPE: &[&str] = &["PORT", "SIGNAL", "CONSTANT", "GENERIC"];
/// Names corresponding to the upstream `RTL_BIVEX_*` codes.
pub const RTL_BIVEX_TYPE: &[&str] = &[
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
];
/// Names corresponding to the upstream `RTL_ASG_*` codes.
pub const RTL_ASG_TYPE: &[&str] = &[
    "COMBINATORIAL",
    "MULTIPLEXOR",
    "CONDITIONAL",
    "REGISTER",
    "TRISTATE",
    "PULL_UP",
    "PULL_DOWN",
];
/// Names corresponding to the upstream `RTL_ASG_REGISTER_*` codes.
pub const RTL_ASG_REGISTER_TYPE: &[&str] = &["NONE", "SYNC", "ASYNC", "MIXED"];
