//! Port of the Coriolis `CRL::RoutingLayerGauge` value type
//! (`crlcore/RoutingLayerGauge.{h,cpp}`).
//!
//! Upstream keeps `const Layer*` handles. This port is independent of the
//! Hurricane database, so a layer is represented by its owned name (`String`)
//! and two layers are "the same" when their names are equal (upstream compares
//! `Layer::getMask()`). Upstream derives `blockageLayer` from
//! `Layer::getBlockageLayer()` at construction; the caller supplies that name
//! to [`RoutingLayerGauge::new`]. The back pointer to the owning
//! `RoutingGauge`, the JSON reader/writer and the inspector records are not
//! ported.
//!
//! Track arithmetic reproduces upstream exactly, including its quirks:
//! `divide` truncates toward zero and subtracts one from the quotient whenever
//! the dividend is below the offset (so a negative exact multiple yields
//! quotient `q - 1` with modulo `0`), and `Nearest` rounding compares the
//! (possibly negative) modulo with `pitch / 2`. Where C++ signed arithmetic
//! would overflow (undefined behaviour) or divide by a zero pitch, the Rust
//! port returns an error.

use std::fmt;

use super::constants::{Direction, LayerGaugeType, RoundingMode};
use crate::maelstrom::Unit;

/// Errors raised by [`RoutingLayerGauge`] computations and conversions.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoutingLayerGaugeError {
    /// A track computation needed to divide by a zero pitch.
    ZeroPitch,
    /// An intermediate or final value does not fit in a [`Unit`].
    ArithmeticOverflow,
    /// `start > stop` in a track-number computation (`badInterval`).
    InvalidInterval {
        /// Interval lower bound as given.
        start: Unit,
        /// Interval upper bound as given.
        stop: Unit,
    },
    /// `RoundingMode::Exact` was requested for a position between two tracks
    /// (`badExactPosition`).
    InexactTrackPosition {
        /// Name of the gauge's routing layer.
        layer: String,
        /// Requested position.
        position: Unit,
    },
    /// The number of tracks exceeds `u32::MAX` (upstream silently truncates).
    TrackCountOverflow,
    /// An integer is not a `Constant::LayerGaugeType` value.
    UnknownLayerGaugeType {
        /// The rejected raw value.
        value: u32,
    },
}

impl fmt::Display for RoutingLayerGaugeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroPitch => formatter.write_str("RoutingLayerGauge: track pitch is zero"),
            Self::ArithmeticOverflow => {
                formatter.write_str("RoutingLayerGauge: track arithmetic overflowed")
            }
            Self::InvalidInterval { start, stop } => write!(
                formatter,
                "RoutingLayerGauge::getTrackNumber(): Invalid interval [{start},{stop}] given for track number calculation."
            ),
            Self::InexactTrackPosition { layer, position } => write!(
                formatter,
                "RoutingLayerGauge::getTrackIndex(): In gauge {layer}: Track position {position} do not exactly match a track."
            ),
            Self::TrackCountOverflow => {
                formatter.write_str("RoutingLayerGauge: track count exceeds u32::MAX")
            }
            Self::UnknownLayerGaugeType { value } => {
                write!(formatter, "{value} is not a Constant::LayerGaugeType value")
            }
        }
    }
}

impl std::error::Error for RoutingLayerGaugeError {}

/// Every value of the C++ `Constant::LayerGaugeType` enumeration.
///
/// [`LayerGaugeType`] only holds the two values registered by the Python
/// `Constant` module; routing gauges also use the others, so this type is the
/// complete set. `Bottom` is not a flag of `BottomPowerSupply`: both are
/// independent enumerators.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LayerGaugeKind {
    /// `Bottom`, `1 << 3` (printed as an error by upstream).
    Bottom,
    /// `Unusable`, `1 << 4`.
    Unusable,
    /// `PowerSupply`, `1 << 5`.
    PowerSupply,
    /// `PinOnly`, `1 << 6`.
    PinOnly,
    /// `Default`, `1 << 7`.
    Default,
    /// `BottomPowerSupply`, `1 << 8`.
    BottomPowerSupply,
}

impl LayerGaugeKind {
    /// Returns the integer value of the upstream enumerator.
    #[must_use]
    pub const fn value(self) -> u32 {
        match self {
            Self::Bottom => 8,
            Self::Unusable => 16,
            Self::PowerSupply => 32,
            Self::PinOnly => 64,
            Self::Default => 128,
            Self::BottomPowerSupply => 256,
        }
    }
}

impl From<LayerGaugeType> for LayerGaugeKind {
    fn from(value: LayerGaugeType) -> Self {
        match value {
            LayerGaugeType::PinOnly => Self::PinOnly,
            LayerGaugeType::Default => Self::Default,
        }
    }
}

impl TryFrom<u32> for LayerGaugeKind {
    type Error = RoutingLayerGaugeError;

    /// Converts a raw `Constant::LayerGaugeType` integer.
    ///
    /// # Errors
    ///
    /// Returns [`RoutingLayerGaugeError::UnknownLayerGaugeType`] when `value`
    /// is not one of the six enumerator values.
    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            8 => Ok(Self::Bottom),
            16 => Ok(Self::Unusable),
            32 => Ok(Self::PowerSupply),
            64 => Ok(Self::PinOnly),
            128 => Ok(Self::Default),
            256 => Ok(Self::BottomPowerSupply),
            _ => Err(RoutingLayerGaugeError::UnknownLayerGaugeType { value }),
        }
    }
}

/// Returns the orthogonal direction (`Constant::perpandicular`).
///
/// Upstream takes an `unsigned int` and maps everything but `Horizontal` to
/// `Horizontal`; the typed [`Direction`] makes that fallback unnecessary.
#[must_use]
pub const fn perpendicular(direction: Direction) -> Direction {
    match direction {
        Direction::Horizontal => Direction::Vertical,
        Direction::Vertical => Direction::Horizontal,
    }
}

/// Numeric parameters of a [`RoutingLayerGauge`], in `RoutingLayerGauge::create` order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoutingLayerGaugeParams {
    /// Preferred routing direction.
    pub direction: Direction,
    /// Role of the layer in the gauge.
    pub kind: LayerGaugeKind,
    /// Depth of the layer in its routing gauge.
    pub depth: u32,
    /// Routing track density.
    pub density: f64,
    /// Track offset from the start position.
    pub offset: Unit,
    /// Track pitch (center to center).
    pub pitch: Unit,
    /// Wire width.
    pub wire_width: Unit,
    /// Perpendicular wire width; `0` means "same as `wire_width`".
    pub pwire_width: Unit,
    /// VIA width.
    pub via_width: Unit,
    /// Width to add to obstacles (`obsDw`).
    pub obstacle_dw: Unit,
}

/// Routing parameters of one routing layer.
#[derive(Clone, Debug, PartialEq)]
pub struct RoutingLayerGauge {
    layer: String,
    blockage_layer: Option<String>,
    direction: Direction,
    kind: LayerGaugeKind,
    depth: u32,
    density: f64,
    offset: Unit,
    pitch: Unit,
    wire_width: Unit,
    pwire_width: Unit,
    via_width: Unit,
    obstacle_dw: Unit,
}

/// Narrows a wide intermediate result back to a [`Unit`].
fn narrow(value: i128) -> Result<Unit, RoutingLayerGaugeError> {
    Unit::try_from(value).map_err(|_| RoutingLayerGaugeError::ArithmeticOverflow)
}

impl RoutingLayerGauge {
    /// Creates a layer gauge (`RoutingLayerGauge::create`).
    ///
    /// `layer` is the routing layer name and `blockage_layer` the name of its
    /// blockage layer, if any (upstream calls `Layer::getBlockageLayer()`).
    /// Like upstream, no parameter is validated.
    #[must_use]
    pub fn new(
        layer: &str,
        blockage_layer: Option<&str>,
        params: &RoutingLayerGaugeParams,
    ) -> Self {
        Self {
            layer: layer.to_owned(),
            blockage_layer: blockage_layer.map(str::to_owned),
            direction: params.direction,
            kind: params.kind,
            depth: params.depth,
            density: params.density,
            offset: params.offset,
            pitch: params.pitch,
            wire_width: params.wire_width,
            pwire_width: params.pwire_width,
            via_width: params.via_width,
            obstacle_dw: params.obstacle_dw,
        }
    }

    /// Returns whether the preferred direction is horizontal (`isHorizontal`).
    #[must_use]
    pub fn is_horizontal(&self) -> bool {
        self.direction == Direction::Horizontal
    }

    /// Returns whether the preferred direction is vertical (`isVertical`).
    #[must_use]
    pub fn is_vertical(&self) -> bool {
        self.direction == Direction::Vertical
    }

    /// Returns the routing layer name (`getLayer`).
    #[must_use]
    pub fn get_layer(&self) -> &str {
        &self.layer
    }

    /// Returns the blockage layer name, if any (`getBlockageLayer`).
    #[must_use]
    pub fn get_blockage_layer(&self) -> Option<&str> {
        self.blockage_layer.as_deref()
    }

    /// Returns the layer depth in the routing gauge (`getDepth`).
    #[must_use]
    pub const fn get_depth(&self) -> u32 {
        self.depth
    }

    /// Returns the preferred routing direction (`getDirection`).
    #[must_use]
    pub const fn get_direction(&self) -> Direction {
        self.direction
    }

    /// Returns the layer role (`getType`).
    #[must_use]
    pub const fn get_type(&self) -> LayerGaugeKind {
        self.kind
    }

    /// Returns the routing track density (`getDensity`).
    #[must_use]
    pub const fn get_density(&self) -> f64 {
        self.density
    }

    /// Returns the track offset (`getOffset`).
    #[must_use]
    pub const fn get_offset(&self) -> Unit {
        self.offset
    }

    /// Returns the track pitch (`getPitch`).
    #[must_use]
    pub const fn get_pitch(&self) -> Unit {
        self.pitch
    }

    /// Returns the pitch shifted right by one bit (`getHalfPitch`, `_pitch>>1`).
    #[must_use]
    pub const fn get_half_pitch(&self) -> Unit {
        self.pitch >> 1
    }

    /// Returns the wire width (`getWireWidth`).
    #[must_use]
    pub const fn get_wire_width(&self) -> Unit {
        self.wire_width
    }

    /// Returns the perpendicular wire width, or the wire width when it is
    /// zero (`getPWireWidth`).
    #[must_use]
    pub const fn get_pwire_width(&self) -> Unit {
        if self.pwire_width == 0 {
            self.wire_width
        } else {
            self.pwire_width
        }
    }

    /// Returns the wire width shifted right by one bit (`getHalfWireWidth`).
    #[must_use]
    pub const fn get_half_wire_width(&self) -> Unit {
        self.wire_width >> 1
    }

    /// Returns the VIA width (`getViaWidth`).
    #[must_use]
    pub const fn get_via_width(&self) -> Unit {
        self.via_width
    }

    /// Returns the VIA width shifted right by one bit (`getHalfViaWidth`).
    #[must_use]
    pub const fn get_half_via_width(&self) -> Unit {
        self.via_width >> 1
    }

    /// Returns the width added to obstacles (`getObstacleDw`).
    #[must_use]
    pub const fn get_obstacle_dw(&self) -> Unit {
        self.obstacle_dw
    }

    /// Sets the perpendicular wire width (`setPWireWidth`).
    pub const fn set_pwire_width(&mut self, pwire_width: Unit) {
        self.pwire_width = pwire_width;
    }

    /// Sets the layer role (`setType`).
    pub const fn set_type(&mut self, kind: LayerGaugeKind) {
        self.kind = kind;
    }

    /// Returns `(quotient, modulo)` of `dividend - offset` by the pitch (`divide`).
    ///
    /// The quotient is truncated toward zero then decremented when
    /// `dividend < offset`; the modulo keeps the sign of `dividend - offset`.
    ///
    /// # Errors
    ///
    /// Returns [`RoutingLayerGaugeError::ZeroPitch`] for a zero pitch and
    /// [`RoutingLayerGaugeError::ArithmeticOverflow`] when the quotient does
    /// not fit in a [`Unit`].
    pub fn divide(&self, dividend: Unit) -> Result<(i64, i64), RoutingLayerGaugeError> {
        if self.pitch == 0 {
            return Err(RoutingLayerGaugeError::ZeroPitch);
        }
        // i128 holds any difference of two i64 values and cannot overflow on a
        // non-zero divisor, so only the final narrowing can fail.
        let shifted = i128::from(dividend) - i128::from(self.offset);
        let pitch = i128::from(self.pitch);
        let quotient = shifted / pitch - i128::from(dividend < self.offset);
        let modulo = shifted % pitch;
        // The modulo is smaller than the pitch in magnitude, so only the
        // quotient can fail to narrow.
        match (Unit::try_from(quotient), Unit::try_from(modulo)) {
            (Ok(narrow_quotient), Ok(narrow_modulo)) => Ok((narrow_quotient, narrow_modulo)),
            _ => Err(RoutingLayerGaugeError::ArithmeticOverflow),
        }
    }

    /// Counts the tracks strictly usable between `start` and `stop`
    /// (`getTrackNumber`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingLayerGaugeError::InvalidInterval`] when `start > stop`,
    /// the errors of [`Self::divide`], and
    /// [`RoutingLayerGaugeError::TrackCountOverflow`] when the count exceeds
    /// `u32::MAX`.
    pub fn get_track_number(&self, start: Unit, stop: Unit) -> Result<u32, RoutingLayerGaugeError> {
        if start > stop {
            return Err(RoutingLayerGaugeError::InvalidInterval { start, stop });
        }
        let (start_quotient, start_modulo) = self.divide(start)?;
        let (stop_quotient, stop_modulo) = self.divide(stop)?;
        let mut count = i128::from(stop_quotient) - i128::from(start_quotient) + 1;
        if start_modulo != 0 {
            count -= 1;
        }
        if stop_modulo == 0 {
            count -= 1;
        }

        if count > 0 {
            u32::try_from(count).map_err(|_| RoutingLayerGaugeError::TrackCountOverflow)
        } else {
            Ok(0)
        }
    }

    /// Returns the index of the track at `position`, rounded per `mode`
    /// (`getTrackIndex`).
    ///
    /// Tracks are counted from `start`; `_stop` is accepted for signature
    /// compatibility but, as upstream, does not take part in the computation.
    /// Negative indexes are returned as is.
    ///
    /// # Errors
    ///
    /// Returns [`RoutingLayerGaugeError::InexactTrackPosition`] for
    /// `RoundingMode::Exact` when the position is not on a track, the errors
    /// of [`Self::divide`], and [`RoutingLayerGaugeError::ArithmeticOverflow`]
    /// when `position - start` overflows.
    pub fn get_track_index(
        &self,
        start: Unit,
        _stop: Unit,
        position: Unit,
        mode: RoundingMode,
    ) -> Result<i64, RoutingLayerGaugeError> {
        let relative = narrow(i128::from(position) - i128::from(start))?;
        let (index, modulo) = self.divide(relative)?;
        // An increment only happens when |pitch| >= 2 or the modulo is
        // non-zero, which bounds |index| well below i64::MAX.
        match mode {
            RoundingMode::Exact if modulo != 0 => {
                Err(RoutingLayerGaugeError::InexactTrackPosition {
                    layer: self.layer.clone(),
                    position,
                })
            }
            RoundingMode::Superior if modulo != 0 => Ok(index.saturating_add(1)),
            RoundingMode::Nearest if modulo > self.pitch / 2 => Ok(index.saturating_add(1)),
            RoundingMode::Exact
            | RoundingMode::Superior
            | RoundingMode::Nearest
            | RoundingMode::Inferior => Ok(index),
        }
    }

    /// Returns the position of the track at `index` counted from `start`
    /// (`getTrackPosition(start, index)`): `index * pitch + offset + start`.
    ///
    /// # Errors
    ///
    /// Returns [`RoutingLayerGaugeError::ArithmeticOverflow`] when the result
    /// does not fit in a [`Unit`].
    pub fn get_track_position(
        &self,
        start: Unit,
        index: i64,
    ) -> Result<Unit, RoutingLayerGaugeError> {
        narrow(
            i128::from(index) * i128::from(self.pitch)
                + i128::from(self.offset)
                + i128::from(start),
        )
    }

    /// Returns the position of the track nearest to `position` under `mode`
    /// (`getTrackPosition(start, stop, position, mode)`).
    ///
    /// # Errors
    ///
    /// Returns the errors of [`Self::get_track_index`] and
    /// [`Self::get_track_position`].
    pub fn get_track_position_at(
        &self,
        start: Unit,
        stop: Unit,
        position: Unit,
        mode: RoundingMode,
    ) -> Result<Unit, RoutingLayerGaugeError> {
        self.get_track_position(start, self.get_track_index(start, stop, position, mode)?)
    }
}
