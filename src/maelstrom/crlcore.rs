//! Rust port of the Coriolis CRL core (crlcore) component.

/// Standard-cell gauge (`CRL::CellGauge`).
pub mod cell_gauge;
/// Instance-owned cell-gauge registry (`AllianceFramework::CellGaugeMap`).
pub mod cell_gauge_registry;
/// Values exported by the upstream `Constant` Python module.
pub mod constants;
/// Routing gauge stack (`CRL::RoutingGauge`).
pub mod routing_gauge;
/// Instance-owned routing-gauge registry (`AllianceFramework::_routingGauges`).
pub mod routing_gauge_registry;
/// Per-layer routing gauge (`CRL::RoutingLayerGauge`).
pub mod routing_layer_gauge;
