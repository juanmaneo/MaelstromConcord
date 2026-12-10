//! Instance-owned registry for [`CellGauge`] values (`AllianceFramework::CellGaugeMap`).
//!
//! Upstream stores this registry on the process-wide `AllianceFramework` singleton. Rust callers
//! instead own one [`CellGaugeMap`] per database/framework instance; this module has no global state.

use std::collections::{HashMap, hash_map::Entry};

use super::cell_gauge::CellGauge;

/// An owned, name-keyed cell-gauge registry.
///
/// Keep one map with each database/framework instance that needs cell gauges. Unlike the upstream
/// process-wide framework singleton, separate maps do not share registrations. The first
/// successfully added gauge is the default, matching `AllianceFramework::addCellGauge`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellGaugeMap {
    gauges_by_name: HashMap<String, CellGauge>,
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
}
