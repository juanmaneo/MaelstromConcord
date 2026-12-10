# Coriolis CRL port inventory

Source baseline: Coriolis `v2.5.4`, pinned checkout `target/coriolis-v2.5.4`. Source references below are relative to that checkout. Port status uses the shared inventory's vocabulary; Rust unit/integration tests are not Oracle parity tests. No active deprecation marker was found in the cited declarations, so deprecation remains `unknown` rather than being inferred as current.

## `Constant` module (selected declarations)

The active Python binding source is `crlcore/src/pyCRL/PyConstant.cpp:51-60, 96-121`. `LoadConstants` registers exactly these eight values; their declarations and integer values are in `crlcore/src/ccore/crlcore/RoutingLayerGauge.h:31-48`.

| Upstream Python value | Upstream declaration/value | Rust declaration | Status | Deprecation |
| --- | --- | --- | --- | --- |
| `Constant.Horizontal` | `Constant::Direction::Horizontal`, `1 << 0` | `crlcore::constants::Direction::Horizontal` | implemented | unknown |
| `Constant.Vertical` | `Constant::Direction::Vertical`, `1 << 1` | `crlcore::constants::Direction::Vertical` | implemented | unknown |
| `Constant.PinOnly` | `Constant::LayerGaugeType::PinOnly`, `1 << 6` | `crlcore::constants::LayerGaugeType::PinOnly` | implemented | unknown |
| `Constant.Default` | `Constant::LayerGaugeType::Default`, `1 << 7` | `crlcore::constants::LayerGaugeType::Default` | implemented | unknown |
| `Constant.Superior` | `Constant::Round::Superior`, `1 << 10` | `crlcore::constants::RoundingMode::Superior` | implemented | unknown |
| `Constant.Inferior` | `Constant::Round::Inferior`, `1 << 11` | `crlcore::constants::RoundingMode::Inferior` | implemented | unknown |
| `Constant.Nearest` | `Constant::Round::Nearest`, `1 << 12` | `crlcore::constants::RoundingMode::Nearest` | implemented | unknown |
| `Constant.Exact` | `Constant::Round::Exact`, `1 << 13` | `crlcore::constants::RoundingMode::Exact` | implemented | unknown |

Each Rust enum has a `value()` method returning the registered integer value. The values are typed by their routing-gauge meaning instead of exposed as unstructured integers. The eight values are source-derived and integration-tested; no Oracle parity test was run.

The C++ header also contains `Bottom`, `Unusable`, `PowerSupply`, and `BottomPowerSupply`, plus `Constant::perpandicular(unsigned int)` (`RoutingLayerGauge.h:34-43, 50`). They are not registered by `PyConstant.cpp` and remain unported from the Python `Constant` API perspective. `Constant::perpandicular` is ported as `crlcore::routing_layer_gauge::perpendicular`, and the four unregistered layer-gauge types are covered by `LayerGaugeKind` (see below). The other Rust modules in `crlcore` remain namespace scaffolds: `Banner`, `Catalog`, `Environment`, the rest of `AllianceFramework` beyond the CellGauge registry slice below, tools, and the parsers/drivers have not been ported by this increment. Their active binding registrations are in `crlcore/src/pyCRL/PyCRL.cpp` and the corresponding `Py*.cpp` files; per-declaration source lists and deprecation evidence still need to be inventoried as those slices are implemented.

## Gauges: `CellGauge`, `RoutingLayerGauge`, `RoutingGauge`

Sources: `crlcore/src/ccore/crlcore/{CellGauge,RoutingLayerGauge,RoutingGauge}.h` with `crlcore/src/ccore/{CellGauge,RoutingLayerGauge,RoutingGauge}.cpp`; Python surface `crlcore/src/pyCRL/{PyCellGauge,PyRoutingLayerGauge,PyRoutingGauge}.cpp` (method tables at `PyCellGauge.cpp:116`, `PyRoutingLayerGauge.cpp:286`, `PyRoutingGauge.cpp:505`). A search of these sources found no `deprecated`/`obsolete` marker, so the gauge value-type surface was ported and deprecation stays `unknown` as above. All items are tested through the public API (`tests/maelstrom_crlcore_{cell_gauge,cell_gauge_registry,routing_layer_gauge,routing_gauge}.rs`); these are source-derived tests, not Oracle parity runs.

Design choices shared by the three types:

- **Layers are owned names.** Upstream stores Hurricane `Layer*` / `ContactLayer*` handles. The Rust value types store layer names as `String` (`&str` parameters, `&str`/`Option<&str>` getters) so they do not depend on `maelstrom::database`. Name lookups replace pointer-identity lookups. Upstream resolves the VIA layer with `Technology::getViaBetween`, which is not ported, so `RoutingGauge::add_layer_gauge` takes the via layer name from the caller (`Option<&str>`, `None` for the first layer).
- **Clone is `getClone`.** `CellGauge`, `RoutingLayerGauge` and `RoutingGauge` implement `Clone` with copy semantics; the `RoutingGauge` clone copies the stored via names rather than re-resolving them.
- **Typed constants.** Directions reuse `constants::Direction`. `LayerGaugeKind` is a new `#[non_exhaustive]` enum with all six `RoutingLayerGauge.h:34-43` values (`Bottom`, `PinOnly`, `Default`, `Unusable`, `PowerSupply`, `BottomPowerSupply`), with `value()`, `From<constants::LayerGaugeType>` and `TryFrom<u32>`, because `constants::LayerGaugeType` only holds the two Python-registered values while `PyRoutingLayerGauge.cpp` also exports `Unusable`, `PowerSupply` and `BottomPowerSupply` (`Bottom` is not Python-registered).
- **Substituted failure modes.** Upstream null dereferences on out-of-range depths become `Err` (`RoutingGaugeError`), constructor misuse becomes `CellGaugeError`/`RoutingLayerGaugeError`, `cerr` diagnostics become a returned `RoutingGaugeDiagnostic` list, and silent truncation or signed-overflow undefined behavior in track arithmetic becomes `ArithmeticOverflow` errors. Upstream quirks of the track computations (rounding modes via `Constant::Round`, unused `_stop` parameter of `getTrackIndex`, the offset-relative floor/ceil division) are preserved.

| Upstream item | Rust declaration | Status | Deprecation |
| --- | --- | --- | --- |
| `CellGauge::create`, `getClone` | `cell_gauge::CellGauge::new`, `Clone` | implemented | unknown |
| `CellGauge::isPad`, `getName`, `getFlags`, `getPitch`, `getSliceHeight`, `getSliceStep` (+ Python `isPad/getName/getPitch/getSliceHeight/getSliceStep`) | `CellGauge::is_pad`, `get_name`, `get_flags`, `get_pitch`, `get_slice_height`, `get_slice_step` | implemented | unknown |
| `CellGauge::getPinLayer` | `CellGauge::get_pin_layer_name` (layer name) | implemented (name instead of handle) | unknown |
| `CellGauge::setFlags`, `resetFlags`, `setPitch`, `setSliceHeight`, `setSliceStep`; flags `NoFlags`, `Pad` | `CellGauge::set_flags`, `reset_flags`, `set_pitch`, `set_slice_height`, `set_slice_step`; `NO_FLAGS`, `PAD` | implemented | unknown |
| `AllianceFramework::CellGaugeMap`, `addCellGauge`, `getCellGauge` | `cell_gauge_registry::CellGaugeMap::{add_cell_gauge, get_cell_gauge(Option<&str>)}` | implemented (instance-owned; first-added default; duplicate rejected without replacement) | unknown |
| `AllianceFramework::setCellGauge` | `cell_gauge_registry::CellGaugeMap::set_cell_gauge` (`CellGaugeSelection`) | implemented (returns selected/current default and a safe diagnostic on misses) | unknown |
| `RoutingLayerGauge::create`, `getClone` | `routing_layer_gauge::RoutingLayerGauge::new` (with `RoutingLayerGaugeParams`), `Clone` | implemented | unknown |
| `RoutingLayerGauge::isHorizontal`, `isVertical`, `getLayer`, `getBlockageLayer`, `getDepth`, `getDirection`, `getType`, `getDensity` | `is_horizontal`, `is_vertical`, `get_layer`, `get_blockage_layer`, `get_depth`, `get_direction`, `get_type`, `get_density` | implemented (layers as names) | unknown |
| `getOffset`, `getPitch`, `getHalfPitch`, `getWireWidth`, `getPWireWidth`, `getHalfWireWidth`, `getViaWidth`, `getHalfViaWidth`, `getObstacleDw` | `get_offset`, `get_pitch`, `get_half_pitch`, `get_wire_width`, `get_pwire_width`, `get_half_wire_width`, `get_via_width`, `get_half_via_width`, `get_obstacle_dw` | implemented | unknown |
| `getTrackNumber`, `getTrackIndex`, `getTrackPosition` (two overloads), `divide` | `get_track_number`, `get_track_index`, `get_track_position`, `get_track_position_at`, `divide` | implemented (checked arithmetic) | unknown |
| `setPWireWidth`, `setType` | `set_pwire_width`, `set_type` | implemented | unknown |
| `Constant::perpandicular` | `routing_layer_gauge::perpendicular` | implemented | unknown |
| `RoutingGauge::create`, `getClone` | `routing_gauge::RoutingGauge::new`, `Clone` | implemented | unknown |
| `isSymbolic`, `isTwoMetals`, `isSuperPitched`, `isHV`, `isVH`, `hasPowerSupply`, `hasLayer`, `setSymbolic` | `is_symbolic`, `is_two_metals`, `is_super_pitched`, `is_hv`, `is_vh`, `has_power_supply`, `has_layer`, `set_symbolic` | implemented | unknown |
| `getName`, `getDepth`, `getHorizontalPitch`, `getVerticalPitch`, `getFirstRoutingGauge`, `getHorizontalGauge`, `getVerticalGauge`, `getPowerSupplyGauge`, `getLayerGauges` | `get_name`, `get_depth`, `get_horizontal_pitch`, `get_vertical_pitch`, `get_first_routing_gauge`, `get_horizontal_gauge`, `get_vertical_gauge`, `get_power_supply_gauge`, `get_layer_gauges` | implemented | unknown |
| `getLayerGauge` (by layer / by depth), `getViaDepth`, `getLayerDepth`, `getLayerType`, `getLayerDirection`, `getPitch`, `getOffset`, `getWireWidth`, `getPWireWidth`, `getViaWidth` (layer-keyed) | `get_layer_gauge_by_layer`, `get_layer_gauge_by_depth`, `get_via_depth`, `get_layer_depth`, `get_layer_type`, `get_layer_direction`, `get_pitch`, `get_offset`, `get_wire_width`, `get_pwire_width`, `get_via_width` | implemented | unknown |
| `getRoutingLayer`, `getContactLayer`, `getLayerType`/`getLayerDirection`/`getLayerPitch`/`getLayerOffset`/`getLayerWireWidth`/`getLayerPWireWidth`/`getViaWidth` (depth-keyed), `toRoutingDepth` | `get_routing_layer`, `get_contact_layer`, `get_layer_type_at_depth`, `get_layer_direction_at_depth`, `get_layer_pitch`, `get_layer_offset`, `get_layer_wire_width`, `get_layer_pwire_width`, `get_via_width_at_depth`, `to_routing_depth` | implemented (depth errors are `Err`) | unknown |
| `addLayerGauge`, `checkConnexity` | `add_layer_gauge`, `check_connexity`; `NLAYERDEPTH` | implemented (`cerr` becomes `RoutingGaugeDiagnostic`) | unknown |

`CellGaugeMap` is an owned Rust value rather than the upstream process-wide framework registry; callers keep one map per database/framework instance. The upstream type is `map<Name,CellGauge*>` (`crlcore/src/ccore/crlcore/CellGauge.h:92`); the singleton accessor, CellGauge lookup/selection/add declarations, and map/default fields are in `AllianceFramework.h:65,107,112-115,138-149`. The constructor initializes the map and default to empty/NULL (`AllianceFramework.cpp:186-197`), and `get()` returns the singleton (`AllianceFramework.cpp:245-268`). `getCellGauge` returns the default for an empty name, otherwise performs a name lookup and returns NULL on a miss (`AllianceFramework.cpp:795-804`); `addCellGauge` warns and leaves the registry unchanged for NULL or duplicate inputs, inserts a new name, and makes the first inserted gauge the default (`AllianceFramework.cpp:807-823`). `setCellGauge` selects a found gauge; for a missing name it writes an error to `cerr` and returns the unchanged default (`AllianceFramework.cpp:783-791`). Its Python wrapper requires one string and returns `None` (`PyAllianceFramework.cpp:542-562`), while the C++ declaration supplies an empty-name default (`AllianceFramework.h:113`). Rust represents the resulting gauge and missing-name diagnostic as `CellGaugeSelection` instead of writing to stderr; `None` and `Some("")` select the current default, and an empty selection with no default returns `None` plus the diagnostic for the empty name. The Python `addCellGauge`/`getCellGauge` bindings and no-name lookup documentation are at `PyAllianceFramework.cpp:502-539,671-676`. The Rust duplicate path returns the rejected owned gauge in `Err` rather than dropping it. These are source-derived semantics; no Oracle runtime comparison was run.

Unported gauge surface (recorded, not silently dropped):

- Remaining `AllianceFramework` surface: `RoutingLayerGaugeMap`, `addRoutingGauge`/`getRoutingGauge`, and file loading.
- JSON: `toJson`, `JsonCellGauge`, `JsonRoutingLayerGauge`, `JsonRoutingGauge`.
- Inspector support: `_getTypeName`, `_getString`, `_getRecord`.
- `RoutingGauge::getTechnology` and the `Technology` handle, `Technology::getViaBetween`, and the `RoutingLayerGauge` to `RoutingGauge` back pointer (`setRoutingGauge`).
- Python runtime bindings (`PyCellGauge`, `PyRoutingLayerGauge`, `PyRoutingGauge`, iterators/vector methods) and their create-time argument validation (Bottom-type rejection, single-value mode), which typed arguments make moot.
