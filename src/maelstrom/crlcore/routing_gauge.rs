//! Port of the Coriolis `CRL::RoutingGauge` value type
//! (`crlcore/RoutingGauge.{h,cpp}`).
//!
//! Upstream stores `const Layer*` handles. This port is independent of the
//! Hurricane database, so every layer is represented by its owned name
//! (`String`) and two layers are "the same" when their names are equal
//! (upstream compares `Layer::getMask()`).
//!
//! Upstream resolves the VIA layer between two consecutive routing layers with
//! `Technology::getViaBetween()` and prints `cerr` messages for questionable
//! gauges. Neither the technology handle nor `cerr` exist here: the caller
//! supplies the VIA layer name to [`RoutingGauge::add_layer_gauge`] and the
//! messages are returned as [`RoutingGaugeDiagnostic`] values.
//!
//! Where upstream dereferences a null pointer (a depth out of range, no
//! horizontal gauge, ...) the Rust port returns a [`RoutingGaugeError`].
//! Layer lookups that return `NULL` upstream return [`None`], and those that
//! return `0` upstream still return `0`.
//!
//! The process-wide `AllianceFramework` routing-gauge registry is represented separately by
//! `routing_gauge_registry::RoutingGaugeMap` as caller-owned state. The JSON reader/writer, inspector
//! records and the back pointer from layer gauges to their routing gauge are not ported.

use std::fmt;

use super::constants::Direction;
use super::routing_layer_gauge::{LayerGaugeKind, RoutingLayerGauge};
use crate::maelstrom::Unit;

/// Tolerance used by upstream to decide that a pitch ratio is an integer.
const SUPER_PITCH_TOLERANCE: f32 = 0.00001;

/// Errors raised by [`RoutingGauge`] operations.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoutingGaugeError {
    /// A layer gauge for this layer already exists (`dupLayerGauge`).
    DuplicateLayerGauge {
        /// Name of the layer that is already present.
        layer: String,
        /// Name of the routing gauge.
        gauge: String,
    },
    /// A depth does not designate a layer gauge (upstream dereferences `NULL`).
    LayerGaugeDepthOutOfRange {
        /// The rejected depth.
        depth: usize,
    },
    /// No layer gauge has the `Default` type (`getFirstRoutingGauge()` is `NULL`).
    MissingDefaultLayerGauge,
    /// No layer gauge routes horizontally (`getHorizontalGauge()` is `NULL`).
    MissingHorizontalGauge,
    /// No layer gauge routes vertically (`getVerticalGauge()` is `NULL`).
    MissingVerticalGauge,
    /// A depth computation does not fit in a `usize`.
    ArithmeticOverflow,
}

impl fmt::Display for RoutingGaugeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateLayerGauge { layer, gauge } => write!(
                formatter,
                "RoutingGauge::AddLayerGauge() :\n\n    Attempt to re-define layer gauge {layer} in routing gauge {gauge}.\n"
            ),
            Self::LayerGaugeDepthOutOfRange { depth } => {
                write!(formatter, "RoutingGauge: no layer gauge at depth {depth}")
            }
            Self::MissingDefaultLayerGauge => {
                formatter.write_str("RoutingGauge: no layer gauge has the Default type")
            }
            Self::MissingHorizontalGauge => {
                formatter.write_str("RoutingGauge: no horizontal layer gauge")
            }
            Self::MissingVerticalGauge => {
                formatter.write_str("RoutingGauge: no vertical layer gauge")
            }
            Self::ArithmeticOverflow => {
                formatter.write_str("RoutingGauge: depth computation overflowed")
            }
        }
    }
}

impl std::error::Error for RoutingGaugeError {}

/// A non-fatal finding upstream prints on `cerr`.
///
/// Returned to the caller instead of being written to a global stream.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoutingGaugeDiagnostic {
    /// No VIA was found between two consecutive gauge layers.
    MissingViaLayer {
        /// Layer below.
        lower_layer: String,
        /// Layer above.
        upper_layer: String,
    },
    /// A `BottomPowerSupply` or `Unusable` layer was added above a usable one.
    MisplacedBottomLayer {
        /// Name of the offending layer.
        layer: String,
    },
    /// Two consecutive layers are not joined by a VIA (`checkConnexity`).
    DisconnectedLayers {
        /// Layer below.
        lower_layer: String,
        /// Layer above.
        upper_layer: String,
    },
    /// A `PinOnly` layer sits above the bottom of the gauge (`checkConnexity`).
    PinOnlyAboveBottom {
        /// Name of the offending layer.
        layer: String,
        /// Its depth in the routing gauge.
        depth: usize,
    },
}

impl fmt::Display for RoutingGaugeDiagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingViaLayer {
                lower_layer,
                upper_layer,
            } => write!(
                formatter,
                "RoutingGauge::addLayerGauge(): Can't find a VIA between Gauge layers {lower_layer} and {upper_layer}."
            ),
            Self::MisplacedBottomLayer { layer } => write!(
                formatter,
                "RoutingGauge::addLayerGauge(): BottomPowerSupply & Unusable must be at the bottom {layer}."
            ),
            Self::DisconnectedLayers {
                lower_layer,
                upper_layer,
            } => write!(
                formatter,
                "Gap in routing gauge: {lower_layer} and {upper_layer} are not contiguous."
            ),
            Self::PinOnlyAboveBottom { layer, depth } => write!(
                formatter,
                "In routing gauge: only first layer can be PinOnly.\n          ({layer}  at depth {depth})"
            ),
        }
    }
}

/// An ordered stack of [`RoutingLayerGauge`] with the VIA layers between them.
///
/// Upstream's `RoutingGauge::getClone()` is [`Clone::clone`]; unlike upstream's
/// copy constructor it copies the VIA layers instead of looking them up again.
#[derive(Clone, Debug, PartialEq)]
pub struct RoutingGauge {
    name: String,
    layer_gauges: Vec<RoutingLayerGauge>,
    via_layers: Vec<Option<String>>,
    symbolic: bool,
    super_pitched: bool,
    first_routing_layer: usize,
    usable_layers: usize,
}

impl RoutingGauge {
    /// Upstream `RoutingGauge::nlayerdepth`, the "no such depth" marker.
    ///
    /// The Rust lookups return [`None`] instead; the value is kept for callers
    /// that exchange raw depths with C++.
    pub const NLAYERDEPTH: usize = usize::MAX;

    /// Creates an empty symbolic, super-pitched gauge (`RoutingGauge::create`).
    #[must_use]
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            layer_gauges: Vec::new(),
            via_layers: Vec::new(),
            symbolic: true,
            super_pitched: true,
            first_routing_layer: 0,
            usable_layers: 0,
        }
    }

    /// Returns whether the gauge is symbolic (`isSymbolic`).
    #[must_use]
    pub const fn is_symbolic(&self) -> bool {
        self.symbolic
    }

    /// Returns whether fewer than three layers are usable (`isTwoMetals`).
    #[must_use]
    pub const fn is_two_metals(&self) -> bool {
        self.usable_layers < 3
    }

    /// Returns whether every pitch is an integer multiple of the pitch two
    /// layers below (`isSuperPitched`).
    #[must_use]
    pub const fn is_super_pitched(&self) -> bool {
        self.super_pitched
    }

    /// Returns whether the first `Default` layer routes horizontally (`isHV`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::MissingDefaultLayerGauge`] when no layer
    /// has the `Default` type.
    pub fn is_hv(&self) -> Result<bool, RoutingGaugeError> {
        Ok(self.required_first_routing_gauge()?.is_horizontal())
    }

    /// Returns whether the first `Default` layer routes vertically (`isVH`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::MissingDefaultLayerGauge`] when no layer
    /// has the `Default` type.
    pub fn is_vh(&self) -> Result<bool, RoutingGaugeError> {
        Ok(self.required_first_routing_gauge()?.is_vertical())
    }

    /// Returns whether a `PowerSupply` layer exists (`hasPowerSupply`).
    #[must_use]
    pub fn has_power_supply(&self) -> bool {
        self.get_power_supply_gauge().is_some()
    }

    /// Returns whether `layer` belongs to the gauge (`hasLayer`).
    ///
    /// For a VIA layer, pass the name of its bottom layer as `via_bottom`
    /// (upstream resolves it with `ViaLayer::getBottom()`); for any other layer
    /// pass [`None`].
    #[must_use]
    pub fn has_layer(&self, layer: &str, via_bottom: Option<&str>) -> bool {
        self.get_layer_gauge_by_layer(layer).is_some()
            || self.get_via_depth(via_bottom.unwrap_or(layer)).is_some()
    }

    /// Returns the gauge name (`getName`).
    #[must_use]
    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// Returns the number of layer gauges (`getDepth`).
    #[must_use]
    pub fn get_depth(&self) -> usize {
        self.layer_gauges.len()
    }

    /// Returns the number of `Default` layers (`getUsableLayers`).
    #[must_use]
    pub const fn get_usable_layers(&self) -> usize {
        self.usable_layers
    }

    /// Returns the depth of the first routing layer (`getFirstRoutingLayer`).
    #[must_use]
    pub const fn get_first_routing_layer(&self) -> usize {
        self.first_routing_layer
    }

    /// Converts a routing depth to a layer gauge depth (`toRoutingDepth`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::ArithmeticOverflow`] when the sum does not
    /// fit in a `usize`.
    pub fn to_routing_depth(&self, depth: usize) -> Result<usize, RoutingGaugeError> {
        self.first_routing_layer
            .checked_add(depth)
            .ok_or(RoutingGaugeError::ArithmeticOverflow)
    }

    /// Returns the pitch of the horizontal gauge (`getHorizontalPitch`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::MissingHorizontalGauge`] when no layer
    /// routes horizontally.
    pub fn get_horizontal_pitch(&self) -> Result<Unit, RoutingGaugeError> {
        Ok(self
            .get_horizontal_gauge()
            .ok_or(RoutingGaugeError::MissingHorizontalGauge)?
            .get_pitch())
    }

    /// Returns the pitch of the vertical gauge (`getVerticalPitch`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::MissingVerticalGauge`] when no layer
    /// routes vertically.
    pub fn get_vertical_pitch(&self) -> Result<Unit, RoutingGaugeError> {
        Ok(self
            .get_vertical_gauge()
            .ok_or(RoutingGaugeError::MissingVerticalGauge)?
            .get_pitch())
    }

    /// Returns the first layer gauge of type `Default` (`getFirstRoutingGauge`).
    #[must_use]
    pub fn get_first_routing_gauge(&self) -> Option<&RoutingLayerGauge> {
        self.layer_gauges
            .iter()
            .find(|gauge| gauge.get_type() == LayerGaugeKind::Default)
    }

    /// Returns the first horizontal gauge from the first routing layer up
    /// (`getHorizontalGauge`).
    ///
    /// A `PinOnly` gauge is only returned when no other horizontal gauge exists.
    #[must_use]
    pub fn get_horizontal_gauge(&self) -> Option<&RoutingLayerGauge> {
        self.directional_gauge(Direction::Horizontal)
    }

    /// Returns the first vertical gauge from the first routing layer up
    /// (`getVerticalGauge`).
    ///
    /// A `PinOnly` gauge is only returned when no other vertical gauge exists.
    #[must_use]
    pub fn get_vertical_gauge(&self) -> Option<&RoutingLayerGauge> {
        self.directional_gauge(Direction::Vertical)
    }

    /// Returns the topmost `PowerSupply` layer gauge (`getPowerSupplyGauge`).
    #[must_use]
    pub fn get_power_supply_gauge(&self) -> Option<&RoutingLayerGauge> {
        self.layer_gauges
            .iter()
            .rev()
            .find(|gauge| gauge.get_type() == LayerGaugeKind::PowerSupply)
    }

    /// Returns the gauge of the routing layer named `layer`
    /// (`getLayerGauge(const Layer*)`).
    #[must_use]
    pub fn get_layer_gauge_by_layer(&self, layer: &str) -> Option<&RoutingLayerGauge> {
        self.layer_gauges
            .iter()
            .find(|gauge| gauge.get_layer() == layer)
    }

    /// Returns the gauge at `depth` (`getLayerGauge(size_t)`).
    #[must_use]
    pub fn get_layer_gauge_by_depth(&self, depth: usize) -> Option<&RoutingLayerGauge> {
        self.layer_gauges.get(depth)
    }

    /// Returns the depth of the layer named `layer` (`getViaDepth`).
    ///
    /// For a VIA layer, pass the name of its bottom layer, as upstream does
    /// through `ViaLayer::getBottom()`.
    #[must_use]
    pub fn get_via_depth(&self, layer: &str) -> Option<usize> {
        self.get_layer_depth(layer)
    }

    /// Returns the depth of the layer named `layer` (`getLayerDepth`).
    #[must_use]
    pub fn get_layer_depth(&self, layer: &str) -> Option<usize> {
        self.layer_gauges
            .iter()
            .position(|gauge| gauge.get_layer() == layer)
    }

    /// Returns the role of the layer named `layer` (`getLayerType`).
    #[must_use]
    pub fn get_layer_type(&self, layer: &str) -> Option<LayerGaugeKind> {
        self.get_layer_gauge_by_layer(layer)
            .map(RoutingLayerGauge::get_type)
    }

    /// Returns the preferred direction of the layer named `layer`
    /// (`getLayerDirection`).
    #[must_use]
    pub fn get_layer_direction(&self, layer: &str) -> Option<Direction> {
        self.get_layer_gauge_by_layer(layer)
            .map(RoutingLayerGauge::get_direction)
    }

    /// Returns the pitch of the layer named `layer`, `0` when absent (`getPitch`).
    #[must_use]
    pub fn get_pitch(&self, layer: &str) -> Unit {
        self.get_layer_gauge_by_layer(layer)
            .map_or(0, RoutingLayerGauge::get_pitch)
    }

    /// Returns the offset of the layer named `layer`, `0` when absent (`getOffset`).
    #[must_use]
    pub fn get_offset(&self, layer: &str) -> Unit {
        self.get_layer_gauge_by_layer(layer)
            .map_or(0, RoutingLayerGauge::get_offset)
    }

    /// Returns the wire width of the layer named `layer`, `0` when absent
    /// (`getWireWidth`).
    #[must_use]
    pub fn get_wire_width(&self, layer: &str) -> Unit {
        self.get_layer_gauge_by_layer(layer)
            .map_or(0, RoutingLayerGauge::get_wire_width)
    }

    /// Returns the perpendicular wire width of the layer named `layer`, `0`
    /// when absent (`getPWireWidth`).
    #[must_use]
    pub fn get_pwire_width(&self, layer: &str) -> Unit {
        self.get_layer_gauge_by_layer(layer)
            .map_or(0, RoutingLayerGauge::get_pwire_width)
    }

    /// Returns the VIA width of the layer named `layer`, `0` when absent
    /// (`getViaWidth(const Layer*)`).
    #[must_use]
    pub fn get_via_width(&self, layer: &str) -> Unit {
        self.get_layer_gauge_by_layer(layer)
            .map_or(0, RoutingLayerGauge::get_via_width)
    }

    /// Returns the routing layer name at `depth` (`getRoutingLayer`).
    #[must_use]
    pub fn get_routing_layer(&self, depth: usize) -> Option<&str> {
        self.layer_gauges
            .get(depth)
            .map(RoutingLayerGauge::get_layer)
    }

    /// Returns the name of the VIA layer between `depth` and `depth + 1`
    /// (`getContactLayer`), or [`None`] when out of range or unresolved.
    #[must_use]
    pub fn get_contact_layer(&self, depth: usize) -> Option<&str> {
        self.via_layers.get(depth).and_then(Option::as_deref)
    }

    /// Returns the role of the layer at `depth` (`getLayerType(size_t)`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::LayerGaugeDepthOutOfRange`] when `depth`
    /// is not a valid depth.
    pub fn get_layer_type_at_depth(
        &self,
        depth: usize,
    ) -> Result<LayerGaugeKind, RoutingGaugeError> {
        Ok(self.layer_gauge_at(depth)?.get_type())
    }

    /// Returns the direction of the layer at `depth` (`getLayerDirection(size_t)`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::LayerGaugeDepthOutOfRange`] when `depth`
    /// is not a valid depth.
    pub fn get_layer_direction_at_depth(
        &self,
        depth: usize,
    ) -> Result<Direction, RoutingGaugeError> {
        Ok(self.layer_gauge_at(depth)?.get_direction())
    }

    /// Returns the pitch of the layer at `depth` (`getLayerPitch`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::LayerGaugeDepthOutOfRange`] when `depth`
    /// is not a valid depth.
    pub fn get_layer_pitch(&self, depth: usize) -> Result<Unit, RoutingGaugeError> {
        Ok(self.layer_gauge_at(depth)?.get_pitch())
    }

    /// Returns the offset of the layer at `depth` (`getLayerOffset`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::LayerGaugeDepthOutOfRange`] when `depth`
    /// is not a valid depth.
    pub fn get_layer_offset(&self, depth: usize) -> Result<Unit, RoutingGaugeError> {
        Ok(self.layer_gauge_at(depth)?.get_offset())
    }

    /// Returns the wire width of the layer at `depth` (`getLayerWireWidth`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::LayerGaugeDepthOutOfRange`] when `depth`
    /// is not a valid depth.
    pub fn get_layer_wire_width(&self, depth: usize) -> Result<Unit, RoutingGaugeError> {
        Ok(self.layer_gauge_at(depth)?.get_wire_width())
    }

    /// Returns the perpendicular wire width of the layer at `depth`
    /// (`getLayerPWireWidth`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::LayerGaugeDepthOutOfRange`] when `depth`
    /// is not a valid depth.
    pub fn get_layer_pwire_width(&self, depth: usize) -> Result<Unit, RoutingGaugeError> {
        Ok(self.layer_gauge_at(depth)?.get_pwire_width())
    }

    /// Returns the VIA width of the layer at `depth` (`getViaWidth(size_t)`).
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::LayerGaugeDepthOutOfRange`] when `depth`
    /// is not a valid depth.
    pub fn get_via_width_at_depth(&self, depth: usize) -> Result<Unit, RoutingGaugeError> {
        Ok(self.layer_gauge_at(depth)?.get_via_width())
    }

    /// Returns every layer gauge, bottom first (`getLayerGauges`).
    #[must_use]
    pub fn get_layer_gauges(&self) -> &[RoutingLayerGauge] {
        &self.layer_gauges
    }

    /// Appends a layer gauge on top of the stack (`addLayerGauge`).
    ///
    /// `via_layer` is the name of the VIA layer between the previous top gauge
    /// and `gauge` (upstream asks `Technology::getViaBetween()`); it is ignored
    /// for the first gauge. [`None`] records an unresolved VIA and is reported
    /// in the returned diagnostics. A `BottomPowerSupply` or `Unusable` gauge
    /// added while usable layers exist is also reported, and is not counted as
    /// a bottom layer.
    ///
    /// # Errors
    ///
    /// Returns [`RoutingGaugeError::DuplicateLayerGauge`] when a gauge for the
    /// same layer already exists; the routing gauge is left unchanged.
    pub fn add_layer_gauge(
        &mut self,
        gauge: RoutingLayerGauge,
        via_layer: Option<&str>,
    ) -> Result<Vec<RoutingGaugeDiagnostic>, RoutingGaugeError> {
        if self.get_layer_gauge_by_layer(gauge.get_layer()).is_some() {
            return Err(RoutingGaugeError::DuplicateLayerGauge {
                layer: gauge.get_layer().to_owned(),
                gauge: self.name.clone(),
            });
        }
        let mut diagnostics = Vec::new();

        if let Some(previous) = self.layer_gauges.last() {
            self.via_layers.push(via_layer.map(str::to_owned));
            if via_layer.is_none() {
                diagnostics.push(RoutingGaugeDiagnostic::MissingViaLayer {
                    lower_layer: previous.get_layer().to_owned(),
                    upper_layer: gauge.get_layer().to_owned(),
                });
            }
        }

        if let [_, .., reference, _] = self.layer_gauges.as_slice()
            && self.super_pitched
        {
            // WHY: upstream computes the ratio in single precision, casting
            // each pitch to float; the rounding of that cast is part of the
            // behavior being reproduced.
            let ratio = gauge.get_pitch() as f32 / reference.get_pitch() as f32;
            // A zero reference pitch gives NaN or infinity, which compare as
            // "not different enough" and keep the flag, like upstream.
            if (ratio.round() - ratio).abs() > SUPER_PITCH_TOLERANCE {
                self.super_pitched = false;
            }
        }

        match gauge.get_type() {
            LayerGaugeKind::BottomPowerSupply | LayerGaugeKind::Unusable => {
                if self.usable_layers == 0 {
                    self.first_routing_layer += 1;
                } else {
                    diagnostics.push(RoutingGaugeDiagnostic::MisplacedBottomLayer {
                        layer: gauge.get_layer().to_owned(),
                    });
                }
            }
            LayerGaugeKind::Default => self.usable_layers += 1,
            LayerGaugeKind::Bottom | LayerGaugeKind::PowerSupply | LayerGaugeKind::PinOnly => {}
        }
        self.layer_gauges.push(gauge);
        Ok(diagnostics)
    }

    /// Checks that consecutive layers are joined by VIAs and that only the
    /// first layer is `PinOnly` (`checkConnexity`).
    ///
    /// Upstream prints each finding on `cerr`; they are returned here.
    #[must_use]
    pub fn check_connexity(&self) -> Vec<RoutingGaugeDiagnostic> {
        let mut diagnostics = Vec::new();
        let upper_gauges = self.layer_gauges.iter().skip(1);
        let pairs = self.layer_gauges.iter().zip(upper_gauges);
        for (index, ((lower, upper), via)) in pairs.zip(&self.via_layers).enumerate() {
            if via.is_none() {
                diagnostics.push(RoutingGaugeDiagnostic::DisconnectedLayers {
                    lower_layer: lower.get_layer().to_owned(),
                    upper_layer: upper.get_layer().to_owned(),
                });
            }
            if upper.get_type() == LayerGaugeKind::PinOnly {
                diagnostics.push(RoutingGaugeDiagnostic::PinOnlyAboveBottom {
                    layer: upper.get_layer().to_owned(),
                    depth: index + 1,
                });
            }
        }
        diagnostics
    }

    /// Sets whether the gauge is symbolic (`setSymbolic`).
    pub const fn set_symbolic(&mut self, symbolic: bool) {
        self.symbolic = symbolic;
    }

    fn required_first_routing_gauge(&self) -> Result<&RoutingLayerGauge, RoutingGaugeError> {
        self.get_first_routing_gauge()
            .ok_or(RoutingGaugeError::MissingDefaultLayerGauge)
    }

    fn layer_gauge_at(&self, depth: usize) -> Result<&RoutingLayerGauge, RoutingGaugeError> {
        self.layer_gauges
            .get(depth)
            .ok_or(RoutingGaugeError::LayerGaugeDepthOutOfRange { depth })
    }

    fn directional_gauge(&self, direction: Direction) -> Option<&RoutingLayerGauge> {
        let mut pin_only = None;
        for gauge in self.layer_gauges.iter().skip(self.first_routing_layer) {
            if gauge.get_direction() != direction {
                continue;
            }
            if gauge.get_type() != LayerGaugeKind::PinOnly {
                return Some(gauge);
            }
            pin_only = pin_only.or(Some(gauge));
        }
        pin_only
    }
}
