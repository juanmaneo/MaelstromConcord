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

The C++ header also contains `Bottom`, `Unusable`, `PowerSupply`, and `BottomPowerSupply`, plus `Constant::perpandicular(unsigned int)` (`RoutingLayerGauge.h:34-43, 50`). They are not registered by `PyConstant.cpp` and remain unported from the Python `Constant` API perspective. The other Rust modules in `crlcore` remain namespace scaffolds: `Banner`, `Catalog`, `Environment`, `AllianceFramework`, `CellGauge`, `RoutingGauge`, `RoutingLayerGauge`, tools, and the parsers/drivers have not been ported by this increment. Their active binding registrations are in `crlcore/src/pyCRL/PyCRL.cpp` and the corresponding `Py*.cpp` files; per-declaration source lists and deprecation evidence still need to be inventoried as those slices are implemented.
