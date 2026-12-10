# Coriolis Hurricane port inventory

This is the Hurricane inventory maintained by the `port/coriolis-hurricane` worktree. It records the declaration-level slice reviewed for the database/technology/basic-layer port; it is not a replacement for the shared upstream inventory. Upstream references below are relative to `target/coriolis-v2.5.4/hurricane/src/`.

Status meanings follow `docs/upstream-api-inventory.md`: `missing` means there is no Rust surface, `partial` means only part of the declaration or behavior is represented, and `implemented` means a Rust behavior exists but is not Oracle-tested. Deprecation status is `unknown` unless the pinned active API has explicit evidence. None of the active binding declarations listed below has an explicit deprecation marker.

## DataBase

Binding source: `isobar/PyDataBase.cpp`; Rust source: `src/maelstrom/database.rs`.

| Python declaration | Rust surface | Status | Deprecation |
| --- | --- | --- | --- |
| `create()` | `DataBase::create` | partial (Rust instances are independent rather than a process-wide singleton) | unknown |
| `getDB()` | `DataBaseContext::get_db` / `get_db_mut` (owned scope, not a process-global) | partial (`DataBaseContext::create`/`destroy` replace `DataBase::create`/`_preDestroy` singleton registration; see note below) | unknown |
| `getTechnology()` | `DataBase::get_technology` (returns an ID) | partial | unknown |
| `getRootLibrary()` | `DataBase::get_root_library` (returns an ID) | partial | unknown |
| `getCell(name)` | `DataBase::get_cell` (returns an ID) | partial | unknown |
| `clear()` | `DataBase::clear` | implemented | unknown |
| `destroy()` | `DataBase::destroy` | implemented | unknown |

`DataBase::getDB()` returns the process-global `_db`, installed by `_postCreate` and cleared by `_preDestroy`; creation rejects a second database (`hurricane/src/hurricane/DataBase.cpp`, pinned commit `e5baf38a394a81eddf2337dc3779161e321a60b4`). The static Python wrapper returns `None` when absent (`hurricane/src/isobar/PyDataBase.cpp`, `PyDataBase_getDB`). Rust instead requires an explicitly owned `DataBaseContext`: each context holds at most one live database, and independent contexts and direct `DataBase::create` calls are not globally registered. Clearing preserves the database; destruction makes it absent. Duplicate creation and destruction of an empty context return typed errors. Tests are source-derived; no runtime Oracle comparison was run.

## Technology

Binding source: `isobar/PyTechnology.cpp`; Rust source: `src/maelstrom/database.rs`.

| Python declaration | Rust surface | Status | Deprecation |
| --- | --- | --- | --- |
| `create(name)` | `DataBase::create_technology` | partial (ownership entry point differs) | unknown |
| `isMetal(layer)` | `DataBase::is_metal(technology, basic_layer)` | partial (basic-layer materials only; other `Layer` subclasses are not ported) | unknown |
| `getDataBase()` | `DataBase::get_technology_database` | implemented (validated technology handle returns its owning database; see note below) | unknown |
| `getName()` | `DataBase::get_technology_name` | implemented | unknown |
| `getLayer(name)` | `DataBase::get_layer` | partial (basic layers only; ID-based lookup resolving real names first, then layer aliases; tests in `tests/maelstrom_technology_layer_by_name.rs`) | unknown |
| `getBasicLayer(name)` | `DataBase::get_basic_layer` | partial (ID-based lookup only; resolves real names first, then layer aliases, as `Technology::getLayer(Name)` does) | unknown |
| `getRegularLayer(name)` | — | missing | unknown |
| `getViaLayer(name)` | — | missing | unknown |
| `getLayers()` | — | missing | unknown |
| `getBasicLayers(mask)` | `DataBase::get_basic_layers_by_mask(technology, u64)` | implemented (64-bit mask filtering in ascending layer-mask order; Rust IDs replace pointers) | unknown |
| `getRegularLayers()` | — | missing | unknown |
| `getViaLayers()` | — | missing | unknown |
| `addLayerAlias(reference, alias)` | `DataBase::add_layer_alias(technology, reference, alias) -> Result<bool, DatabaseError>` | implemented (basic layers only; see note below) | unknown |
| `getMetalAbove(layer)` | `DataBase::get_metal_above(technology, basic_layer) -> Result<Option<BasicLayerId>, DatabaseError>` | partial (basic layers only; nearest higher-mask `Material::Metal` layer; no `useSymbolic` argument; Python binding not ported; see note below) | unknown |
| `getMetalBelow(layer)` | `DataBase::get_metal_below(technology, basic_layer) -> Result<Option<BasicLayerId>, DatabaseError>` | partial (same scope as `getMetalAbove`; mirrors the upstream loop bound, so the lowest-mask layer is never returned; see note below) | unknown |
| `getCutAbove(layer)` | `DataBase::get_cut_above(technology, basic_layer) -> Result<Option<BasicLayerId>, DatabaseError>` | partial (same scope as `getMetalAbove`, over `Material::Cut`) | unknown |
| `getCutBelow(layer)` | `DataBase::get_cut_below(technology, basic_layer) -> Result<Option<BasicLayerId>, DatabaseError>` | partial (same scope and loop bound as `getMetalBelow`, over `Material::Cut`) | unknown |
| `getViaBetween(layer1, layer2)` | `DataBase::get_via_between(technology, basic_layer, basic_layer) -> Result<Option<BasicLayerId>, DatabaseError>` | partial (basic layers only; identical layers return that layer, distinct layers return `None` because composite masks belong to unported non-basic layer types; no `useSymbolic` argument; see note below) | unknown |
| `getNthMetal(index)` | `DataBase::get_nth_metal(technology, u32) -> Result<Option<BasicLayerId>, DatabaseError>` | partial (basic layers only; zero-based index over `Material::Metal` layers in ascending mask order; out-of-range returns `None`; the Python binding is not ported) | unknown |
| `getNthCut(index)` (C++) | `DataBase::get_nth_cut(technology, u32) -> Result<Option<BasicLayerId>, DatabaseError>` | partial (basic layers only; zero-based cut index in ascending mask order; no upstream Python binding) | unknown |
| `setName(name)` | `DataBase::set_technology_name` | implemented | unknown |
| `setSymbolicLayer(layer)` | — | missing | unknown |
| `getUnitRule(name)` | — | missing | unknown |
| `getPhysicalRule(name)` | — | missing | unknown |
| `addPhysicalRule(...)` | — | missing | unknown |
| `addUnitRule(...)` | — | missing | unknown |
| `getDeviceDescriptor(name)` | — | missing | unknown |
| `addDeviceDescriptor(...)` | — | missing | unknown |
| `destroy()` | `DataBase::destroy_technology` | implemented | unknown |

`Technology::getDataBase()` returns its stored database pointer (`hurricane/src/hurricane/hurricane/Technology.h`, inline accessor); its constructor rejects a null database (`hurricane/src/hurricane/Technology.cpp`), and the Python wrapper is registered in `hurricane/src/isobar/PyTechnology.cpp`. Rust returns a borrow of the owning database after validating the database-scoped technology handle; stale or foreign handles and a destroyed database return typed errors rather than accessing invalid pointers. Tests are source-derived; no runtime Oracle comparison was run (Coriolis commit `e5baf38a394a81eddf2337dc3779161e321a60b4`).

`Technology::addLayerAlias` (`hurricane/Technology.cpp`, `PyTechnology.cpp` `PyTechnology_addLayerAlias`, registered in `PyTechnology_Methods`; commit `e5baf38a394a81eddf2337dc3779161e321a60b4`) returns false, with a `cerr` error, when `alias` already resolves to a layer or alias, or when `reference` resolves to nothing; otherwise it maps `alias` to the layer `reference` resolves to (a real name or an existing alias). Rust returns the same `bool` and leaves the technology unchanged on false; the `cerr` text is not reproduced. Alias names are checked by `Layer` creation and `Layer::setName` through `getLayer`, so `create_basic_layer` and `set_basic_layer_name` now reject names held by an alias with `DatabaseError::DuplicateBasicLayer`. Upstream never removes aliases when a layer is destroyed and keeps a dangling pointer; Rust drops aliases with their target layer so lookups return `None`. No Oracle runtime comparison was run; tests are source-derived (`tests/maelstrom_technology_alias.rs`).

`get_layer` follows `Technology::getLayer(Name)` (`hurricane/Technology.cpp`, Coriolis commit `e5baf38a394a81eddf2337dc3779161e321a60b4`): real layer names first, then aliases, else null (`None`). It is currently a thin wrapper of `get_basic_layer` and its `BasicLayerId` return type is expected to widen when other layer types are ported. The Python `getLayer` also accepts a `Layer.Mask` with an optional `useSymbolic` flag (`getLayer(mask, useSymbolic)`); that overload is not ported. As noted for aliases, Rust drops an alias with its destroyed target, whereas upstream keeps a dangling pointer. Name precedence (real name over alias) cannot be exercised through the public API because creation, renaming and aliasing all refuse a taken name. Tests are source-derived; no runtime Oracle comparison was run.

`get_metal_above`, `get_metal_below`, `get_cut_above` and `get_cut_below` follow `Technology::getMetalAbove/getMetalBelow/getCutAbove/getCutBelow` in Coriolis v2.5.4 commit `e5baf38a394a81eddf2337dc3779161e321a60b4` (`hurricane/Technology.cpp`; the Python methods are `accessorLayerFromLayerOptBool` entries in `PyTechnology.cpp`). Only basic layers are modeled, so the optional `useSymbolic` argument is absent and the nearest matching layer is returned. Upstream's downward scan (`getMetalBelow`, `getCutBelow`) stops when its iterator reaches `_layerMaskMap.begin()` without examining that entry, so the lowest-mask layer of the technology is never returned; Rust reproduces this. When the queried layer is itself the lowest-mask layer, upstream decrements `begin()` (undefined behavior); Rust returns `None`. A layer handle that is stale, foreign, or not in the given technology is rejected with `DatabaseError::InvalidBasicLayer` (upstream has no such check; a null layer returns null). The tests are source-derived (`tests/maelstrom_technology_metal_cut_neighbors.rs`); no runtime Oracle comparison was run.

`get_nth_metal` follows `Technology::getNthMetal` and `Mask::nthbit` in Coriolis v2.5.4 commit `e5baf38a394a81eddf2337dc3779161e321a60b4` (`hurricane/Technology.cpp`, `hurricane/hurricane/Mask.h`, `hurricane/BasicLayer.cpp`). Only basic layers are modeled, not symbolic or other layer types. Rust takes a `u32` index and returns `None` for every out-of-range index, including `u32::MAX`. Upstream takes a signed `int` converted to unsigned in `nthbit`; for `-1`, incrementing wraps to zero, which can select mask bit zero even when it is not metal. Rust does not accept negative indices and returns `None` for `u32::MAX`. Other layer types and symbolic-layer selection are outside this Rust slice. The integration tests are source-derived; no runtime Oracle comparison was run.

`get_nth_cut` follows `Technology::getNthCut` in the same pinned commit (`hurricane/Technology.cpp`), using the cut mask instead of the metal mask. It shares the index and layer-type limitations described above. Tests in `tests/maelstrom_technology_nth_cut.rs` are source-derived; no runtime Oracle comparison was run.

`get_via_between` follows `Technology::getViaBetween` in Coriolis v2.5.4 commit `e5baf38a394a81eddf2337dc3779161e321a60b4` (`hurricane/Technology.cpp`). Upstream returns null for a null argument and `metal1` when both arguments are the same layer; otherwise it orders the pair, takes `getCutBelow(upper)`, and returns `getLayer(mask1 | mask2 | cutMask, useSymbolic)`. Only basic layers are modeled and each owns a single mask bit, so no modeled layer can hold that union mask (composite masks belong to non-basic layer types such as `ViaLayer`, which are not ported): Rust returns `None` for distinct basic layers (including when no cut exists). Null arguments are not representable; a stale, foreign, or out-of-technology layer handle is rejected with `DatabaseError::InvalidBasicLayer` (upstream has no such check). The tests in `tests/maelstrom_technology_via_between.rs` are source-derived; no runtime Oracle comparison was run.

## BasicLayer and Material

Binding sources: `isobar/PyBasicLayer.cpp`, `isobar/PyMaterial.cpp`; C++ sources: `hurricane/BasicLayer.cpp`, `hurricane/hurricane/BasicLayer.h`; Rust source: `src/maelstrom/database.rs`.

| Python declaration | Rust surface | Status | Deprecation |
| --- | --- | --- | --- |
| `BasicLayer.create(...)` | `DataBase::create_basic_layer` | partial (database-owned constructor) | unknown |
| `getMaterial()` | `DataBase::get_basic_layer_material` | implemented | unknown |
| `getBlockageLayer()` | `DataBase::get_basic_layer_blockage_layer` | implemented (returns an optional database-scoped handle and validates stored ownership) | unknown |
| `setBlockageLayer(layer)` | `DataBase::set_basic_layer_blockage_layer` | implemented (validates live same-technology handles and mirrors target blockage/routing-layer updates) | unknown |
| `setGds2Layer(code)` | `DataBase::set_basic_layer_gds2_layer` | implemented | unknown |
| `setGds2Datatype(code)` | `DataBase::set_basic_layer_gds2_datatype` | implemented | unknown |
| `setRealName(name)` | `DataBase::set_basic_layer_real_name` | implemented | unknown |
| `destroy()` | `DataBase::destroy_basic_layer` | implemented | unknown |
| `Material(code)` | `Material::from_code`, `Material::code` | implemented | unknown |

`DataBase::get_basic_layers` returns valid technology-owned handles in ascending layer-mask order, rejects foreign/stale technology handles, and propagates destruction errors. `DataBase::get_basic_layers_by_mask` uses a `u64` (`Layer::Mask`) and returns layers whose assigned lowest-free bit intersects the query mask; zero returns no layers, and results retain ascending mask order. Destroying a basic layer makes its bit available for reuse. Creating a layer when all 64 bits are occupied returns `DatabaseError::BasicLayerMaskExhausted`. Rust database-scoped `BasicLayerId` handles and Rust string names replace Hurricane object/name pointers. Other layer subclasses remain outside this increment. BasicLayer GDSII metadata setters are ported with the upstream defaults (`0` layer/datatype and `"<not associated>"` real name); Rust getter methods expose the stored values for verification and API use. The active binding registers these setters and contains no explicit deprecation marker.

Source review of the pinned v2.5.4 `BasicLayer.cpp` and `BasicLayer.h` confirms that the getter returns the stored pointer and the inline setter stores its argument, marks the target with `Layer::setBlockage(true)`, and records the source as the target's routing layer. `PyBasicLayer_Methods` actively registers both methods; the setter takes a `BasicLayer` and has no deprecation guard. Rust represents an unset pointer as `None`, mirrors the target-side updates, and rejects stale, foreign, or cross-technology handles with `DatabaseError::InvalidBasicLayer`; that handle/ownership validation is a safe Rust boundary around the unchecked C++ pointers. `is_basic_layer_blockage` exposes the target flag (`Layer.isBlockage` in Python), and `get_basic_layer_routing_layer` exposes the C++ routing pointer; the latter is not registered in Python. Replacement leaves the previous target marked and self-association is accepted. A runtime comparison against the pinned Oracle Python binding confirmed initial state, replacement, target flags, and self-association; routing pointers and invalid-handle behavior were checked against source and Rust integration tests in `tests/maelstrom_basic_layer_metadata.rs`. After target destruction Rust reports a stale association rather than exposing an unchecked dangling pointer.

## Component, Segment, Horizontal, Vertical, Pad, and Plug

Binding sources: `isobar/Py{Component,Segment,Horizontal,Vertical,Pad,Plug}.cpp`; C++ sources: `hurricane/{Component,Segment,Horizontal,Vertical,Pad,Plug}.cpp`; Rust sources: `src/maelstrom/database/{component,segment,pad,plug}.rs` and `src/maelstrom/database.rs`.

| Python/C++ declaration | Rust surface | Status | Deprecation / coverage notes |
| --- | --- | --- | --- |
| `Component.getBodyHook()` | — | missing | Hook objects and raw hook traversal are not modeled. |
| `Component.getX()`, `getY()`, `getPosition()`, `getCenter()` | `get_component_x`, `get_component_y`, `get_component_position`, `get_component_center` | implemented | Position semantics preserve Hurricane's zero free-coordinate for segments. |
| `Component.getNet()`, `getLayer()` | `get_component_net`, `get_component_layer` | partial | Net and layer associations are typed handles; the complete `Layer` hierarchy is not represented. |
| `Component.getBoundingBox([basicLayer])`, `getContour()` | `get_component_bounding_box`, `get_component_bounding_box_on_layer`, `get_component_contour` | partial | The optional layer filter accepts `BasicLayerId`; other `Layer` subclasses are absent. |
| `Component.getSlaveComponents()`, `getConnexComponents()` | `get_slave_components`, `get_connex_components` | implemented | Traversal uses the owned anchor graph rather than Hurricane Hook instances. |
| `Component.destroy()` | subtype-specific `destroy_contact`, `destroy_segment`, `destroy_pad`, `destroy_plug` | partial | Destruction invalidates typed handles and removes anchored component trees; there is no generic public `destroy_component` entry point. |
| `Segment.getSourceHook()`, `getTargetHook()`, `getOppositeHook()` | — | missing | Hook-level APIs are not represented. |
| `Segment.getSource()`, `getTarget()`, `getOppositeAnchor()` | `get_segment_source`, `get_segment_target`, `get_segment_opposite_anchor` | implemented | Endpoints are optional component handles; an absent endpoint remains a free segment end. |
| `Segment.getSourcePosition()`, `getTargetPosition()`, endpoint coordinate getters, `getWidth()`, `invert()` | `get_segment_*` accessors, `get_segment_length`, `set_segment_width`, `invert_segment` | implemented | Rust additionally exposes length and typed endpoint positions. |
| `Segment.destroy()` | `destroy_segment` | implemented | Destruction also invalidates segments anchored on the destroyed segment. |
| `Horizontal.create()`, `getY()`, `getDxSource()`, `getDxTarget()`, matching setters, `translate()` | `create_horizontal`, `create_horizontal_between`, `get/set_horizontal_*`, `translate_horizontal` | implemented | Horizontal geometry computes its x-span from endpoint anchor coordinates and source/target offsets. |
| `Vertical.create()`, `getX()`, `getDySource()`, `getDyTarget()`, matching setters, `translate()` | `create_vertical`, `create_vertical_between`, `get/set_vertical_*`, `translate_vertical` | implemented | Vertical geometry computes its y-span from endpoint anchor coordinates and source/target offsets. |
| `Pad.create()`, `getX()`, `getY()`, `getBoundingBox()`, `setBoundingBox()`, `translate()` | `create_pad`, component position accessors, `get/set_pad_bounding_box`, `translate_pad` | implemented | Pads retain an axis-aligned box and a basic-layer handle. |
| `Plug.getInstance()`, `getMasterNet()`, `getNet()`, `isConnected()`, `setNet()` | `get_plug_instance`, `get_plug_master_net`, `get_plug_net`, `is_plug_connected`, `set_plug_net` | implemented | `create_instance` implicitly creates plugs for external master nets; net externalization and master replacement maintain those plugs. |
| `Net.getComponents()` | `get_net_components` | partial | Enumerates represented components in net insertion order and validates membership links; `Pin` and `RoutingPad` are not modeled. |
| `Net.getExternalComponents()` | `get_net_external_components` | implemented | Lists the net's represented components marked external, in net insertion order; an internal net is rejected with `NotExternalNet`. Marks are set with `set_external_component`, the Rust form of the static `NetExternalComponents::setExternal`/`setInternal` (no Python binding). Divergence: a component that leaves its net (plug re-netting) or is destroyed drops out of the list, whereas upstream's relation can keep listing it; `NetExternalComponents::isExternal(component)` is ported as `is_external_component` (pinned `NetExternalComponents.cpp`: false on an internal net, otherwise whether the component carries the relation property; a net-detached component returns `InvalidComponent` instead of upstream's null dereference; source-derived, not Oracle-tested). Like upstream, a net made internal keeps its marks for when it becomes external again. |
| `Net.getPlugs()`, `getSegments()` | `get_plugs`, `get_segments` | partial | Enumerates represented typed components; pins and routing pads remain absent. |
| C++ `Net::getBoundingBox()` | `get_net_bounding_box` | implemented | Aggregates the union of component boxes; the method is not registered in the active `PyNet_Methods` table. |
| Segment bounding box extensions | `get_component_bounding_box` | partial | The upstream extension formula is used. Hurricane base `Layer` extension cap/width default to zero, and only `BasicLayer` is modeled, so richer layer-subclass extension settings are not available. |

Destroying an owner net disconnects its connected plugs but retains them on their instances; destroying a master net destroys the corresponding slave plugs. Destroyed objects are removed from their owner's collections and their handles become invalid. The Rust database replaces upstream global registries and singleton access with database-scoped typed handles.

## RoutingPad and Rubber omissions

`isobar/PyRoutingPad.cpp` registers `RoutingPad.create`, occurrence and plug-occurrence accessors, position/source/target accessors, `translate`, `setExternalComponent`, `setOnBestComponent`, `restorePlugOccurrence`, and `destroy`. These remain unported because they depend on Hurricane `Occurrence`/`Path` and plug-occurrence machinery. `setPosition` is commented out under the `THIS_IS_DEPRECATED` guard and is intentionally skipped. `Rubber.cpp` has no corresponding active `PyRubber.cpp` binding in the pinned tree; Rubber and its Hook-dependent behavior remain unported.

## Remaining port scope

Other existing database models include `Library`, `Cell`, `Instance`, `Net`, `Contact`, and `BasicLayer`; these still do not constitute complete Hurricane Python surfaces. Hurricane's interned, case-sensitive `Name` is represented for library, cell, instance, net, technology and basic-layer names by shared `Arc<str>` allocations from `mbk::util::intern_name`, so identical names across a large netlist (for example `VDD` in thousands of cells) are stored once; the name-keyed maps hold the same allocations as the records. Layer subclasses (`Layer`, `RegularLayer`, `ContactLayer`, `ViaLayer`, `DiffusionLayer`, `TransistorLayer`), `Pin`, `Occurrence`/`Path`, `Hook`, `Entity`/`Quark`/`Property`, configuration (`Cfg`), analog device declarations, and utilities (`Name`, `Warning`, `Error`) remain unported or only partially represented. GUI viewer rendering, Python runtime bindings, file I/O, and process-global singletons without safe database-scoped equivalents are out of scope.
