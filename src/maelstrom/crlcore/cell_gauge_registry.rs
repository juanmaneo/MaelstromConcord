//! Instance-owned registry for [`CellGauge`] values (`AllianceFramework::CellGaugeMap`).
//!
//! Upstream stores this registry on the process-wide `AllianceFramework` singleton. Rust callers
//! instead own one [`CellGaugeMap`] per database/framework instance; this module has no global state.

use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt;

use super::cell_gauge::CellGauge;
use crate::maelstrom::Unit;

/// An owned, name-keyed cell-gauge registry.
///
/// Keep one map with each database/framework instance that needs cell gauges. Unlike the upstream
/// process-wide framework singleton, separate maps do not share registrations. The map is ordered
/// lexically by gauge name, matching the upstream `std::map<Name, CellGauge*>` iteration order.
/// The first successfully added gauge is the default, matching `AllianceFramework::addCellGauge`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellGaugeMap {
    gauges_by_name: BTreeMap<String, CellGauge>,
    default_gauge_name: Option<String>,
}

/// The resulting gauge and any missing-name diagnostic from [`CellGaugeMap::set_cell_gauge`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellGaugeSelection<'a> {
    /// The selected gauge, or the existing default retained after a failed selection.
    pub gauge: Option<&'a CellGauge>,
    /// Diagnostic corresponding to upstream's `cerr` message; Rust returns it instead of printing.
    pub diagnostic: Option<CellGaugeSelectionDiagnostic>,
}

/// A non-fatal diagnostic produced while selecting a cell-gauge default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CellGaugeSelectionDiagnostic {
    /// No gauge existed under the requested name. An empty name means the default was unset.
    MissingName {
        /// The requested name, empty when the default lookup found no current default.
        name: String,
    },
}

/// The division performed by an AllianceFramework cell-gauge match helper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CellGaugeMatchOperation {
    /// `width / slice_step` in `matchCellGauge`.
    WidthBySliceStep,
    /// `height / slice_height` in either matching helper.
    HeightBySliceHeight,
}

/// Safe failures while evaluating source-derived cell-gauge match predicates.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CellGaugeMatchError {
    /// Upstream divides by a zero slice step without checking it.
    ZeroSliceStep {
        /// Name of the gauge whose slice step was zero.
        gauge_name: String,
    },
    /// Upstream divides by a zero slice height without checking it.
    ZeroSliceHeight {
        /// Name of the gauge whose slice height was zero.
        gauge_name: String,
    },
    /// A signed division such as `i64::MIN / -1` overflowed.
    DivisionOverflow {
        /// Name of the gauge being evaluated.
        gauge_name: String,
        /// Division that overflowed.
        operation: CellGaugeMatchOperation,
    },
}

impl fmt::Display for CellGaugeMatchError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroSliceStep { gauge_name } => {
                write!(formatter, "cell gauge {gauge_name:?} has a zero slice step")
            }
            Self::ZeroSliceHeight { gauge_name } => {
                write!(
                    formatter,
                    "cell gauge {gauge_name:?} has a zero slice height"
                )
            }
            Self::DivisionOverflow {
                gauge_name,
                operation,
            } => write!(
                formatter,
                "cell-gauge match division {operation:?} overflowed for {gauge_name:?}"
            ),
        }
    }
}

impl std::error::Error for CellGaugeMatchError {}

impl CellGaugeMap {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an owned gauge under its name (`addCellGauge`).
    ///
    /// The first successfully added gauge becomes the default. If the name is already present,
    /// returns `Err(gauge)` and leaves the existing gauge and default unchanged. Upstream warns and
    /// ignores a duplicate; returning the incoming value preserves ownership in Rust.
    pub fn add_cell_gauge(&mut self, gauge: CellGauge) -> Result<(), CellGauge> {
        let name = gauge.get_name().to_owned();
        match self.gauges_by_name.entry(name.clone()) {
            Entry::Vacant(entry) => {
                entry.insert(gauge);
                if self.default_gauge_name.is_none() {
                    self.default_gauge_name = Some(name);
                }
                Ok(())
            }
            Entry::Occupied(_) => Err(gauge),
        }
    }

    /// Looks up a named gauge, or the current default for an omitted/empty name (`getCellGauge`).
    ///
    /// `None` and `Some("")` select the default. A non-empty name is looked up exactly; a missing
    /// name, or a default lookup before any gauge is added, returns `None`.
    #[must_use]
    pub fn get_cell_gauge(&self, name: Option<&str>) -> Option<&CellGauge> {
        match name {
            Some(name) if !name.is_empty() => self.gauges_by_name.get(name),
            _ => self
                .default_gauge_name
                .as_deref()
                .and_then(|name| self.gauges_by_name.get(name)),
        }
    }

    /// Selects the default gauge by name (`setCellGauge`).
    ///
    /// A registered non-empty name becomes the default. `None` or an empty name keeps and returns
    /// the current default. An unknown name leaves the default unchanged and returns the current
    /// default with a [`CellGaugeSelectionDiagnostic::MissingName`] diagnostic. If no gauge is
    /// available, the returned gauge is `None`; an empty-name selection also carries that
    /// diagnostic, matching the upstream error path. The diagnostic is returned rather than
    /// written to stderr.
    pub fn set_cell_gauge(&mut self, name: Option<&str>) -> CellGaugeSelection<'_> {
        let name = name.filter(|name| !name.is_empty());
        let diagnostic = match name {
            Some(name) if self.gauges_by_name.contains_key(name) => {
                self.default_gauge_name = Some(name.to_owned());
                None
            }
            Some(name) => Some(CellGaugeSelectionDiagnostic::MissingName {
                name: name.to_owned(),
            }),
            None if self.default_gauge_name.is_none() => {
                Some(CellGaugeSelectionDiagnostic::MissingName {
                    name: String::new(),
                })
            }
            None => None,
        };

        CellGaugeSelection {
            gauge: self.get_cell_gauge(None),
            diagnostic,
        }
    }

    /// Finds the first gauge satisfying `AllianceFramework::matchCellGauge`'s geometry checks.
    ///
    /// Entries are tested in lexical name order, matching upstream `std::map<Name, ...>` order.
    /// The source computes all quotient/remainder pairs before testing the predicates.
    ///
    /// # Errors
    ///
    /// Returns [`CellGaugeMatchError`] for a zero slice divisor or signed division overflow.
    /// Upstream does not guard these operations; Rust reports them instead of invoking undefined
    /// behavior or panicking.
    pub fn match_cell_gauge(
        &self,
        width: Unit,
        height: Unit,
    ) -> Result<Option<&CellGauge>, CellGaugeMatchError> {
        for gauge in self.gauges_by_name.values() {
            let name = gauge.get_name();
            let (width_count, width_remainder) = checked_quotient_and_remainder(
                width,
                gauge.get_slice_step(),
                name,
                CellGaugeMatchOperation::WidthBySliceStep,
            )?;
            let (height_count, height_remainder) = checked_quotient_and_remainder(
                height,
                gauge.get_slice_height(),
                name,
                CellGaugeMatchOperation::HeightBySliceHeight,
            )?;

            if width_count != 0
                && width_remainder == 0
                && height_count == 1
                && height_remainder == 0
            {
                return Ok(Some(gauge));
            }
        }

        Ok(None)
    }

    /// Finds the first gauge whose slice height exactly equals `height`.
    ///
    /// This implements `AllianceFramework::matchCellGaugeByHeight` in lexical name order.
    ///
    /// # Errors
    ///
    /// Returns [`CellGaugeMatchError`] for a zero slice height or signed division overflow.
    pub fn match_cell_gauge_by_height(
        &self,
        height: Unit,
    ) -> Result<Option<&CellGauge>, CellGaugeMatchError> {
        for gauge in self.gauges_by_name.values() {
            let (height_count, height_remainder) = checked_quotient_and_remainder(
                height,
                gauge.get_slice_height(),
                gauge.get_name(),
                CellGaugeMatchOperation::HeightBySliceHeight,
            )?;

            if height_count == 1 && height_remainder == 0 {
                return Ok(Some(gauge));
            }
        }

        Ok(None)
    }
}

fn checked_quotient_and_remainder(
    value: Unit,
    divisor: Unit,
    gauge_name: &str,
    operation: CellGaugeMatchOperation,
) -> Result<(Unit, Unit), CellGaugeMatchError> {
    if divisor == 0 {
        return Err(match operation {
            CellGaugeMatchOperation::WidthBySliceStep => CellGaugeMatchError::ZeroSliceStep {
                gauge_name: gauge_name.to_owned(),
            },
            CellGaugeMatchOperation::HeightBySliceHeight => CellGaugeMatchError::ZeroSliceHeight {
                gauge_name: gauge_name.to_owned(),
            },
        });
    }

    let quotient =
        value
            .checked_div(divisor)
            .ok_or_else(|| CellGaugeMatchError::DivisionOverflow {
                gauge_name: gauge_name.to_owned(),
                operation,
            })?;
    let remainder =
        value
            .checked_rem(divisor)
            .ok_or_else(|| CellGaugeMatchError::DivisionOverflow {
                gauge_name: gauge_name.to_owned(),
                operation,
            })?;

    Ok((quotient, remainder))
}
