//! Instance-owned registry for [`CellGauge`] values (`AllianceFramework::CellGaugeMap`).
//!
//! Upstream stores this registry on the process-wide `AllianceFramework` singleton. Rust callers
//! instead own one [`CellGaugeMap`] per database/framework instance; this module has no global state.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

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

impl CellGaugeMap {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an owned gauge under its name.
    ///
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
}
