/// Header files installed by the upstream Alliance `abv` package.
pub const UPSTREAM_HEADERS: &[&str] = &["abv.h"];

/// The upstream VHDL load/save option mask type.
pub type VhdlFlags = u32;

/// Enable parser trace messages (`ABV_TRACE_MASK`).
pub const TRACE: VhdlFlags = 0x0000_0001;
/// Keep internal signals when loading (`ABV_KEEP_AUX_MASK`).
pub const KEEP_AUXILIARY: VhdlFlags = 0x0000_0002;
/// Enable special synthesis parsing mode (`ABV_SYNTH_MASK`).
pub const SYNTHESIS: VhdlFlags = 0x0000_0004;
