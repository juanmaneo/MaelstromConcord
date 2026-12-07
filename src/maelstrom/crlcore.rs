//! Rust port of the Coriolis CRL core (crlcore) component.

/// Standard-cell gauge (`CRL::CellGauge`).
pub mod cell_gauge;
/// Values exported by the upstream `Constant` Python module.
pub mod constants;
/// Routing gauge stack (`CRL::RoutingGauge`).
pub mod routing_gauge;
/// Per-layer routing gauge (`CRL::RoutingLayerGauge`).
pub mod routing_layer_gauge;
