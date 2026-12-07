/// Header files installed by the upstream Alliance `fsm` package.
pub const UPSTREAM_HEADERS: &[&str] = &["fsm.h"];

/// FSM input-port direction code.
pub const FSM_DIR_IN: u8 = b'I';
/// FSM output-port direction code.
pub const FSM_DIR_OUT: u8 = b'O';
/// FSM bidirectional-port direction code.
pub const FSM_DIR_INOUT: u8 = b'B';
/// FSM output-bus direction code.
pub const FSM_DIR_OUT_BUS: u8 = b'Z';
/// FSM bidirectional-bus direction code.
pub const FSM_DIR_INOUT_BUS: u8 = b'T';

/// FSM severity port type code.
pub const FSM_TYPE_SEVERITY: i32 = 1;
/// FSM boolean port type code.
pub const FSM_TYPE_BOOLEAN: i32 = 2;
/// FSM bit port type code.
pub const FSM_TYPE_BIT: i32 = 3;
/// FSM integer port type code.
pub const FSM_TYPE_INTEGER: i32 = 4;
/// FSM multiplexed-bit port type code.
pub const FSM_TYPE_MUX_BIT: i32 = 5;
/// FSM wired-OR bit port type code.
pub const FSM_TYPE_WOR_BIT: i32 = 6;
/// FSM registered-bit port type code.
pub const FSM_TYPE_REG_BIT: i32 = 7;
/// FSM natural-number port type code.
pub const FSM_TYPE_NATURAL: i32 = 8;
/// FSM bit-vector port type code.
pub const FSM_TYPE_BIT_VEC: i32 = 9;
/// FSM multiplexed-vector port type code.
pub const FSM_TYPE_MUX_VEC: i32 = 10;
/// FSM wired-OR vector port type code.
pub const FSM_TYPE_WOR_VEC: i32 = 11;
/// FSM registered-vector port type code.
pub const FSM_TYPE_REG_VEC: i32 = 12;
/// Number of FSM port-type table entries, including the `NONE` entry at index zero.
pub const FSM_MAX_TYPE: i32 = 13;

/// FSM no-operation stack-control code.
pub const FSM_CTRL_NOP: i32 = 0;
/// FSM push stack-control code.
pub const FSM_CTRL_PUSH: i32 = 1;
/// FSM pop stack-control code.
pub const FSM_CTRL_POP: i32 = 2;
/// Number of FSM stack-control codes.
pub const FSM_MAX_CTRL: i32 = 3;

/// Flag mask used for first states and star-marked FSM records.
pub const FSM_STAR_MASK: std::ffi::c_long = 0x0001;
/// Flag mask used for first states.
pub const FSM_FIRST_MASK: std::ffi::c_long = 0x0002;
/// Figure flag mask for mixed RTL.
pub const FSM_MIXED_RTL_MASK: std::ffi::c_long = 0x0001;
/// Figure flag mask for a multi-FSM figure.
pub const FSM_MULTI_MASK: std::ffi::c_long = 0x0002;
/// Figure flag mask for a multi-FSM leaf.
pub const FSM_MULTI_LEAF_MASK: std::ffi::c_long = 0x0004;

/// Names corresponding to the upstream FSM stack-control codes.
pub const FSM_CTRL_NAME: &[&str] = &["NOP", "PUSH", "POP"];
/// Names corresponding to the upstream FSM port-type table, including `NONE` at index zero.
pub const FSM_TYPE_NAME: &[&str] = &[
    "NONE", "SEVERITY", "BOOLEAN", "BIT", "INTEGER", "MUX_BIT", "WOR_BIT", "REG_BIT", "NATURAL",
    "BIT_VEC", "MUX_VEC", "WOR_VEC", "REG_VEC",
];

/// Owned wrapper for a C FSM record's raw `FLAGS` long.
///
/// Use only the methods corresponding to the record that owns the flag word; some upstream masks
/// intentionally have the same numeric bit in different record types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FsmFlags {
    bits: std::ffi::c_long,
}

impl FsmFlags {
    /// Creates a flag word with no bits set.
    #[must_use]
    pub const fn empty() -> Self {
        Self { bits: 0 }
    }

    /// Wraps an existing C-compatible flag word without changing its bits.
    #[must_use]
    pub const fn from_bits(bits: std::ffi::c_long) -> Self {
        Self { bits }
    }

    /// Returns the underlying platform C `long` flag word.
    #[must_use]
    pub const fn bits(self) -> std::ffi::c_long {
        self.bits
    }

    /// Tests the first-state bit used by FSM state records.
    #[must_use]
    pub const fn is_first_state(self) -> bool {
        self.bits & FSM_FIRST_MASK != 0
    }

    /// Sets the first-state bit used by FSM state records.
    pub fn set_first_state(&mut self) {
        self.bits |= FSM_FIRST_MASK;
    }

    /// Clears the first-state bit used by FSM state records.
    pub fn clear_first_state(&mut self) {
        self.bits &= !FSM_FIRST_MASK;
    }

    /// Tests the star bit used by FSM state records.
    #[must_use]
    pub const fn is_star_state(self) -> bool {
        self.bits & FSM_STAR_MASK != 0
    }

    /// Sets the star bit used by FSM state records.
    pub fn set_star_state(&mut self) {
        self.bits |= FSM_STAR_MASK;
    }

    /// Clears the star bit used by FSM state records.
    pub fn clear_star_state(&mut self) {
        self.bits &= !FSM_STAR_MASK;
    }

    /// Tests the star bit used by FSM transition records.
    #[must_use]
    pub const fn is_star_transition(self) -> bool {
        self.bits & FSM_STAR_MASK != 0
    }

    /// Sets the star bit used by FSM transition records.
    pub fn set_star_transition(&mut self) {
        self.bits |= FSM_STAR_MASK;
    }

    /// Clears the star bit used by FSM transition records.
    pub fn clear_star_transition(&mut self) {
        self.bits &= !FSM_STAR_MASK;
    }

    /// Tests the star bit used by FSM stack records.
    #[must_use]
    pub const fn is_star_stack(self) -> bool {
        self.bits & FSM_STAR_MASK != 0
    }

    /// Sets the star bit used by FSM stack records.
    pub fn set_star_stack(&mut self) {
        self.bits |= FSM_STAR_MASK;
    }

    /// Clears the star bit used by FSM stack records.
    pub fn clear_star_stack(&mut self) {
        self.bits &= !FSM_STAR_MASK;
    }

    /// Tests the mixed-RTL bit used by FSM figure records.
    #[must_use]
    pub const fn is_mixed_rtl_figure(self) -> bool {
        self.bits & FSM_MIXED_RTL_MASK != 0
    }

    /// Sets the mixed-RTL bit used by FSM figure records.
    pub fn set_mixed_rtl_figure(&mut self) {
        self.bits |= FSM_MIXED_RTL_MASK;
    }

    /// Clears the mixed-RTL bit used by FSM figure records.
    pub fn clear_mixed_rtl_figure(&mut self) {
        self.bits &= !FSM_MIXED_RTL_MASK;
    }

    /// Tests the multi-FSM bit used by FSM figure records.
    #[must_use]
    pub const fn is_multi_figure(self) -> bool {
        self.bits & FSM_MULTI_MASK != 0
    }

    /// Sets the multi-FSM bit used by FSM figure records.
    pub fn set_multi_figure(&mut self) {
        self.bits |= FSM_MULTI_MASK;
    }

    /// Clears the multi-FSM bit used by FSM figure records.
    pub fn clear_multi_figure(&mut self) {
        self.bits &= !FSM_MULTI_MASK;
    }

    /// Tests the multi-leaf bit used by FSM figure records.
    #[must_use]
    pub const fn is_multi_leaf_figure(self) -> bool {
        self.bits & FSM_MULTI_LEAF_MASK != 0
    }

    /// Sets the multi-leaf bit used by FSM figure records.
    pub fn set_multi_leaf_figure(&mut self) {
        self.bits |= FSM_MULTI_LEAF_MASK;
    }

    /// Clears the multi-leaf bit used by FSM figure records.
    pub fn clear_multi_leaf_figure(&mut self) {
        self.bits &= !FSM_MULTI_LEAF_MASK;
    }
}
