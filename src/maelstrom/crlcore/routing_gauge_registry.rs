//! Instance-owned registry for routing gauges (`AllianceFramework::_routingGauges`).
//!
//! Upstream keeps the map and current default on the process-wide `AllianceFramework` singleton.
//! Rust callers instead own one [`RoutingGaugeMap`] per framework/database instance.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::routing_gauge::RoutingGauge;

/// An owned, name-keyed routing-gauge registry with a current default.
///
/// Every successful addition becomes the default, matching `AllianceFramework::addRoutingGauge`.
/// Separate maps do not share registrations or default selection.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoutingGaugeMap {
    gauges_by_name: HashMap<String, RoutingGauge>,
    default_gauge_name: Option<String>,
}

/// The selected gauge or preserved current default, plus any non-fatal diagnostic.
#[must_use = "inspect the selected gauge and any diagnostic"]
#[derive(Clone, Debug, PartialEq)]
pub struct RoutingGaugeSelection<'a> {
    /// The selected gauge, or the existing default after a failed selection.
    pub gauge: Option<&'a RoutingGauge>,
    /// Diagnostic corresponding to upstream's `cerr` message; Rust returns it instead of printing.
    pub diagnostic: Option<RoutingGaugeRegistryDiagnostic>,
}

/// A non-fatal diagnostic produced while selecting the routing-gauge default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoutingGaugeRegistryDiagnostic {
    /// No gauge existed under the requested name. An empty name means the default was unset.
    MissingName {
        /// The requested name, empty when a default lookup found no current default.
        name: String,
    },
}

impl RoutingGaugeMap {
    /// Creates an empty registry with no current default.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an owned gauge under its name (`addRoutingGauge`).
    ///
    /// Every successful addition becomes the current default. A duplicate is rejected as
    /// `Err(gauge)` without replacing either the existing gauge or the default. This matches
    /// upstream's warning-and-return behavior while preserving the rejected value in Rust. A null
    /// pointer, which upstream also rejects, is unrepresentable with this owned argument.
    ///
    /// Upstream checks duplicates through `getRoutingGauge(gauge->getName())`. Since an empty name
    /// means the current default, an empty-named gauge is rejected whenever a default already
    /// exists; `RoutingGauge::create` itself does not reject empty names.
    pub fn add_routing_gauge(&mut self, gauge: RoutingGauge) -> Result<(), RoutingGauge> {
        let name = gauge.get_name().to_owned();
        if self.get_routing_gauge(Some(&name)).is_some() {
            return Err(gauge);
        }

        match self.gauges_by_name.entry(name.clone()) {
            Entry::Vacant(entry) => {
                entry.insert(gauge);
                self.default_gauge_name = Some(name);
                Ok(())
            }
            Entry::Occupied(_) => Err(gauge),
        }
    }

    /// Looks up a named gauge, or the current default for an omitted/empty name (`getRoutingGauge`).
    ///
    /// `None` and `Some("")` select the current default. Non-empty names are looked up exactly;
    /// misses and default lookups before any successful addition return `None`.
    #[must_use]
    pub fn get_routing_gauge(&self, name: Option<&str>) -> Option<&RoutingGauge> {
        match name {
            Some(name) if !name.is_empty() => self.gauges_by_name.get(name),
            _ => self
                .default_gauge_name
                .as_deref()
                .and_then(|name| self.gauges_by_name.get(name)),
        }
    }

    /// Selects the default gauge by name (`setRoutingGauge`).
    ///
    /// A registered non-empty name becomes the default. `None` or an empty name keeps and returns
    /// the current default. An unknown name leaves the default unchanged and returns the current
    /// default with a [`RoutingGaugeRegistryDiagnostic::MissingName`] diagnostic. If no gauge is
    /// available, the returned gauge is `None`; an empty-name selection also carries that
    /// diagnostic, matching the upstream error path. The diagnostic is returned rather than
    /// written to stderr.
    pub fn set_routing_gauge(&mut self, name: Option<&str>) -> RoutingGaugeSelection<'_> {
        let name = name.filter(|name| !name.is_empty());
        let diagnostic = match name {
            Some(name) if self.gauges_by_name.contains_key(name) => {
                self.default_gauge_name = Some(name.to_owned());
                None
            }
            Some(name) => Some(RoutingGaugeRegistryDiagnostic::MissingName {
                name: name.to_owned(),
            }),
            None if self.default_gauge_name.is_none() => {
                Some(RoutingGaugeRegistryDiagnostic::MissingName {
                    name: String::new(),
                })
            }
            None => None,
        };

        RoutingGaugeSelection {
            gauge: self.get_routing_gauge(None),
            diagnostic,
        }
    }
}
