# Coriolis Hurricane port inventory

This is the Hurricane inventory maintained by the `port/coriolis-hurricane` worktree. It records the declaration-level slice reviewed for the database/technology/basic-layer port; it is not a replacement for the shared upstream inventory. Upstream references below are relative to `target/coriolis-v2.5.4/hurricane/src/`.

Status meanings follow `docs/upstream-api-inventory.md`: `missing` means there is no Rust surface, `partial` means only part of the declaration or behavior is represented, and `implemented` means a Rust behavior exists but is not Oracle-tested. Deprecation status is `unknown` unless the pinned active API has explicit evidence. None of the active binding declarations listed below has an explicit deprecation marker.

## DataBase

Binding source: `isobar/PyDataBase.cpp`; Rust source: `src/maelstrom/database.rs`.

| Python declaration | Rust surface | Status | Deprecation |
| --- | --- | --- | --- |
| `create()` | `DataBase::create` | partial (Rust instances are independent rather than a process-wide singleton) | unknown |
| `getDB()` | — | missing | unknown |
| `getTechnology()` | `DataBase::get_technology` (returns an ID) | partial | unknown |
| `getRootLibrary()` | `DataBase::get_root_library` (returns an ID) | partial | unknown |
| `getCell(name)` | `DataBase::get_cell` (returns an ID) | partial | unknown |
| `clear()` | `DataBase::clear` | implemented | unknown |
| `destroy()` | `DataBase::destroy` | implemented | unknown |

## Technology

Binding source: `isobar/PyTechnology.cpp`; Rust source: `src/maelstrom/database.rs`.

| Python declaration | Rust surface | Status | Deprecation |
| --- | --- | --- | --- |
| `create(name)` | `DataBase::create_technology` | partial (ownership entry point differs) | unknown |
| `isMetal(layer)` | `DataBase::is_metal(technology, basic_layer)` | partial (basic-layer materials only; other `Layer` subclasses are not ported) | unknown |
| `getDataBase()` | — | missing | unknown |
| `getName()` | `DataBase::get_technology_name` | implemented | unknown |
| `getLayer(name)` | — | missing | unknown |
| `getBasicLayer(name)` | `DataBase::get_basic_layer` | partial (ID-based lookup only) | unknown |
| `getRegularLayer(name)` | — | missing | unknown |
| `getViaLayer(name)` | — | missing | unknown |
| `getLayers()` | — | missing | unknown |
| `getBasicLayers(mask)` | `DataBase::get_basic_layers` | partial (creation-order enumeration; layer-mask filtering is not ported) | unknown |
| `getRegularLayers()` | — | missing | unknown |
| `getViaLayers()` | — | missing | unknown |
| `addLayerAlias(name, layer)` | — | missing | unknown |
| `getMetalAbove(layer)` | — | missing | unknown |
| `getMetalBelow(layer)` | — | missing | unknown |
| `getCutAbove(layer)` | — | missing | unknown |
| `getCutBelow(layer)` | — | missing | unknown |
| `getViaBetween(layer1, layer2)` | — | missing | unknown |
| `getNthMetal(index)` | — | missing | unknown |
| `setName(name)` | `DataBase::set_technology_name` | implemented | unknown |
| `setSymbolicLayer(layer)` | — | missing | unknown |
| `getUnitRule(name)` | — | missing | unknown |
| `getPhysicalRule(name)` | — | missing | unknown |
| `addPhysicalRule(...)` | — | missing | unknown |
| `addUnitRule(...)` | — | missing | unknown |
| `getDeviceDescriptor(name)` | — | missing | unknown |
| `addDeviceDescriptor(...)` | — | missing | unknown |
| `destroy()` | `DataBase::destroy_technology` | implemented | unknown |

## BasicLayer and Material

Binding sources: `isobar/PyBasicLayer.cpp`, `isobar/PyMaterial.cpp`; Rust source: `src/maelstrom/database.rs`.

| Python declaration | Rust surface | Status | Deprecation |
| --- | --- | --- | --- |
| `BasicLayer.create(...)` | `DataBase::create_basic_layer` | partial (database-owned constructor) | unknown |
| `getMaterial()` | `DataBase::get_basic_layer_material` | implemented | unknown |
| `getBlockageLayer()` | — | missing | unknown |
| `setBlockageLayer(layer)` | — | missing | unknown |
| `setGds2Layer(code)` | `DataBase::set_basic_layer_gds2_layer` | implemented | unknown |
| `setGds2Datatype(code)` | `DataBase::set_basic_layer_gds2_datatype` | implemented | unknown |
| `setRealName(name)` | `DataBase::set_basic_layer_real_name` | implemented | unknown |
| `destroy()` | `DataBase::destroy_basic_layer` | implemented | unknown |
| `Material(code)` | `Material::from_code`, `Material::code` | implemented | unknown |

`DataBase::get_basic_layers` returns valid technology-owned handles in insertion order, rejects foreign/stale technology handles, and propagates destruction errors. The upstream `Technology.getBasicLayers` takes a `Layer::Mask`; that filtering and the other layer subclasses are not included in this increment. BasicLayer GDSII metadata setters are ported with the upstream defaults (`0` layer/datatype and `"<not associated>"` real name); Rust getter methods expose the stored values for verification and API use. The active binding registers these setters and contains no explicit deprecation marker.

## Remaining port scope

The existing `database.rs` also contains partial Rust models for `Library`, `Cell`, `Instance`, `Net`, `Component`, `Contact`, and `BasicLayer`. Those do not yet constitute complete Hurricane Python surfaces. Layer subclasses (`Layer`, `RegularLayer`, `ContactLayer`, `ViaLayer`, `DiffusionLayer`, `TransistorLayer`), `Plug`, `Pin`, `Segment`/`Horizontal`/`Vertical`/`Pad`, `Occurrence`/`Path`, `Entity`/`Quark`/`Property`, configuration (`Cfg`), analog device declarations, and utilities (`Name`, `Warning`, `Error`) remain unported or only partially represented. GUI viewer rendering is out of scope; non-GUI model types remain to be inventoried.

Source candidates for those declarations include `isobar/Py{Layer,RegularLayer,ContactLayer,ViaLayer,DiffusionLayer,TransistorLayer,Plug,Pin,Segment,Horizontal,Vertical,Pad,Occurrence,Path,Entity}.cpp`, the corresponding headers under `hurricane/hurricane/`, and the active Python bindings under `configuration/`, `analog/`, and `utilities/`. Their per-method status and deprecation evidence have not yet been audited here; do not treat the class-level summary above as declaration-complete coverage.
