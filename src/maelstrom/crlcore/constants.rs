//! Typed forms of the integer constants exported by Coriolis's `Constant` module.

/// Routing orientation values used by CRL routing gauges.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(u32)]
pub enum Direction {
    /// Horizontal routing direction (`1 << 0`).
    Horizontal = 1,
    /// Vertical routing direction (`1 << 1`).
    Vertical = 2,
}

impl Direction {
    /// Returns the integer value exported by the upstream `Constant` module.
    #[must_use]
    pub const fn value(self) -> u32 {
        match self {
            Self::Horizontal => 1,
            Self::Vertical => 2,
        }
    }
}

/// Routing-layer roles exported by the upstream `Constant` module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(u32)]
pub enum LayerGaugeType {
    /// A pin-access-only layer (`1 << 6`).
    PinOnly = 64,
    /// A regular routing layer (`1 << 7`).
    Default = 128,
}

impl LayerGaugeType {
    /// Returns the integer value exported by the upstream `Constant` module.
    #[must_use]
    pub const fn value(self) -> u32 {
        match self {
            Self::PinOnly => 64,
            Self::Default => 128,
        }
    }
}

/// Track-position rounding modes exported by the upstream `Constant` module.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(u32)]
pub enum RoundingMode {
    /// Round toward the greater track position (`1 << 10`).
    Superior = 1024,
    /// Round toward the lesser track position (`1 << 11`).
    Inferior = 2048,
    /// Round to the nearest track position (`1 << 12`).
    Nearest = 4096,
    /// Require an exact track position (`1 << 13`).
    Exact = 8192,
}

impl RoundingMode {
    /// Returns the integer value exported by the upstream `Constant` module.
    #[must_use]
    pub const fn value(self) -> u32 {
        match self {
            Self::Superior => 1024,
            Self::Inferior => 2048,
            Self::Nearest => 4096,
            Self::Exact => 8192,
        }
    }
}
