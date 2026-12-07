//! Alliance BEH behavioral-figure model, ported as owned Rust values.
//!
//! Upstream chains of `struct bexxx` records become [`BehList`] values (head
//! first), and the `BEH_HEADFIG` / `BEH_TIMEUNIT` / `BEH_TIMESTEP` globals
//! become the owned [`BehLibrary`].

pub mod attribute;
pub mod cst;
pub mod diagnostic;
mod list;
mod record;
pub mod vhdl;

pub use list::{BehList, BehRecord};
pub use record::{
    BehAux, BehBus, BehBux, BehDerivative, BehDriver, BehFigure, BehGeneric, BehGex, BehInput,
    BehLibrary, BehMessage, BehNodeDriver, BehOutput, BehPort, BehQuad, BehRegister, BehSignal,
};

/// Header files installed by the upstream Alliance `beh` package.
pub const UPSTREAM_HEADERS: &[&str] = &["beh.h", "cst.h"];

/// Library version string (`beh_getvers`, not declared in `beh.h`).
pub const VERSION: &str = "v111";

/// Object type recorded in `USER` lists for generics (`BEH_GENERIC`).
pub const GENERIC: u32 = 203_698;
/// Flag of a signal using the STABLE attribute (`BEH_STABLE`).
pub const STABLE: u8 = 0x01;

/// The node field holds a BDD (`BEH_NODE_BDD`).
pub const NODE_BDD: u8 = 1;
/// The node field holds a general expression (`BEH_NODE_GEX`).
pub const NODE_GEX: u8 = 2;
/// The node field holds a variable list (`BEH_NODE_VARLIST`).
pub const NODE_VARLIST: u8 = 4;
/// The node field holds derivatives (`BEH_NODE_DERIVATE`).
pub const NODE_DERIVATE: u8 = 8;
/// The node field holds user data (`BEH_NODE_USER`).
pub const NODE_USER: u8 = 0x10;
/// The node field holds a quad (`BEH_NODE_QUAD`).
pub const NODE_QUAD: u8 = 0x20;

/// Check that drivers exist (`BEH_CHK_DRIVERS`).
pub const CHECK_DRIVERS: u8 = 1;
/// Check that the architecture is empty (`BEH_CHK_EMPTY`).
pub const CHECK_EMPTY: u8 = 2;

/// VHDL architecture target (`BEH_ARC_VHDL`).
pub const ARCHITECTURE_VHDL: u8 = 1;
/// C architecture target (`BEH_ARC_C`).
pub const ARCHITECTURE_C: u8 = 2;

/// Figure flag: dependencies were built (`BEH_FIG_DEPEND`).
pub const FIGURE_DEPEND: u8 = 4;
/// Figure flag: zero delay (`BEH_FIG_ZERODELAY`).
pub const FIGURE_ZERODELAY: u8 = 8;
/// Mask of the time unit bits of a figure flag (`BEH_FIG__TIMEUNIT`).
pub const FIGURE_TIMEUNIT_MASK: u8 = 7;

/// Condition precedence unknown (`BEH_CND_UNKNOWN`).
pub const CONDITION_UNKNOWN: u8 = 0;
/// Condition precedes (`BEH_CND_PRECEDE`).
pub const CONDITION_PRECEDE: u8 = 1;
/// Condition does not precede (`BEH_CND_NOPRECEDE`).
pub const CONDITION_NOPRECEDE: u8 = 2;

/// Inertial assignment (`BEH_ASG_INERTIAL`).
pub const ASSIGN_INERTIAL: u8 = 0x10;
/// Transport assignment (`BEH_ASG_TRANSPORT`).
pub const ASSIGN_TRANSPORT: u8 = 0x20;

/// Femtosecond time unit (`BEH_TU__FS`).
pub const TIME_FS: u8 = 1;
/// Picosecond time unit (`BEH_TU__PS`), the default.
pub const TIME_PS: u8 = 2;
/// Nanosecond time unit (`BEH_TU__NS`).
pub const TIME_NS: u8 = 3;
/// Microsecond time unit (`BEH_TU__US`).
pub const TIME_US: u8 = 4;
/// Millisecond time unit (`BEH_TU__MS`).
pub const TIME_MS: u8 = 5;
