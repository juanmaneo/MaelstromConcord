//! Port of the Coriolis `CRL::CellGauge` value type (`crlcore/CellGauge.{h,cpp}`).
//!
//! Upstream stores the gauge name and the pin layer name as Hurricane `Name`
//! objects; they are plain owned `String`s here. The `AllianceFramework`
//! registry is available as the instance-owned [`super::cell_gauge_registry::CellGaugeMap`].
//! Explicit default selection, the JSON reader/writer and the inspector records are not ported.

use std::fmt;

use crate::maelstrom::Unit;

/// Errors raised while building a [`CellGauge`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CellGaugeError {
    /// The gauge name was empty (`CellGauge::create() : Empty name.`).
    EmptyName,
}

impl fmt::Display for CellGaugeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => formatter.write_str("CellGauge::create() : Empty name."),
        }
    }
}

impl std::error::Error for CellGaugeError {}

/// Standard-cell gauge: slice geometry and pin layer shared by a cell family.
///
/// Upstream's `CellGauge::getClone()` is [`Clone::clone`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellGauge {
    name: String,
    pin_layer_name: String,
    pitch: Unit,
    slice_height: Unit,
    slice_step: Unit,
    flags: u64,
}

impl CellGauge {
    /// Flag value `CellGauge::Flags::NoFlags`.
    pub const NO_FLAGS: u64 = 0;
    /// Flag value `CellGauge::Flags::Pad` (`1 << 0`): the gauge is for IO pads.
    pub const PAD: u64 = 1;

    /// Creates a gauge with no flags set (`CellGauge::create`).
    ///
    /// Upstream defaults `pitch`, `slice_height` and `slice_step` to `0` in
    /// C++; Rust has no default arguments, so pass `0` explicitly.
    ///
    /// # Errors
    ///
    /// Returns [`CellGaugeError::EmptyName`] when `name` is empty.
    pub fn new(
        name: &str,
        pin_layer_name: &str,
        pitch: Unit,
        slice_height: Unit,
        slice_step: Unit,
    ) -> Result<Self, CellGaugeError> {
        if name.is_empty() {
            return Err(CellGaugeError::EmptyName);
        }
        Ok(Self {
            name: name.to_owned(),
            pin_layer_name: pin_layer_name.to_owned(),
            pitch,
            slice_height,
            slice_step,
            flags: Self::NO_FLAGS,
        })
    }

    /// Returns whether the [`Self::PAD`] flag is set (`isPad`).
    #[must_use]
    pub const fn is_pad(&self) -> bool {
        self.flags & Self::PAD != 0
    }

    /// Returns the gauge name (`getName`).
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns the raw flag bits (`getFlags`).
    #[must_use]
    pub const fn get_flags(&self) -> u64 {
        self.flags
    }

    /// Returns the name of the pin layer (`getPinLayerName`).
    #[must_use]
    pub fn get_pin_layer_name(&self) -> &str {
        &self.pin_layer_name
    }

    /// Returns the smallest common pitch (`getPitch`).
    #[must_use]
    pub const fn get_pitch(&self) -> Unit {
        self.pitch
    }

    /// Returns the slice height (`getSliceHeight`).
    #[must_use]
    pub const fn get_slice_height(&self) -> Unit {
        self.slice_height
    }

    /// Returns the slice step (`getSliceStep`).
    #[must_use]
    pub const fn get_slice_step(&self) -> Unit {
        self.slice_step
    }

    /// Sets the given flag bits, keeping the others (`setFlags`).
    pub const fn set_flags(&mut self, flags: u64) {
        self.flags |= flags;
    }

    /// Clears the given flag bits, keeping the others (`resetFlags`).
    pub const fn reset_flags(&mut self, flags: u64) {
        self.flags &= !flags;
    }

    /// Sets the pitch (`setPitch`).
    pub const fn set_pitch(&mut self, pitch: Unit) {
        self.pitch = pitch;
    }

    /// Sets the slice height (`setSliceHeight`).
    pub const fn set_slice_height(&mut self, height: Unit) {
        self.slice_height = height;
    }

    /// Sets the slice step (`setSliceStep`).
    pub const fn set_slice_step(&mut self, step: Unit) {
        self.slice_step = step;
    }
}
