# Alliance MBK logical netlist inventory

Pinned upstream: Alliance VLSI 5.1.1, `alliance/src/mbk/src/`. The installed logical headers are `mlo.h`, `mlu.h`, and `rcn.h`. No formal deprecation attributes or macros were found in these headers. The comment `/* addcapa disparait */` at `mlo.h:285` explicitly marks `addcapa` as disappearing/deprecated; it is not ported.

`implemented` means the behavior is available in Concord's owned Rust model. `partial` means pointer/global behavior is intentionally replaced or only a subset is modeled. `missing` means no Rust equivalent is provided.

## `mlo.h` logical objects and operations

| Declaration family | Upstream reference | Status | Concord behavior / omissions |
|---|---|---|---|
| `lofig_list`, `losig_list`, `locon_list`, `loins_list` fields | `mlo.h:84-151` | partial | Owned figure, signal, connector, and instance records expose safe data accessors. C `NEXT`, `ROOT`, `HEAD_LOFIG`, pointer identity, and the process-global figure list are replaced by database-scoped handles and owned vectors. |
| `addlofig`, `getlofig`, `dellofig` | `mlo.h:277,286,292`; `mbk_lo.c:446` | implemented | `create_figure`, case-insensitive `get_figure_by_name`, and `delete_figure`; deletion invalidates handles without a process-global registry. |
| `addlomodel`, `getlomodel`, `freelomodel` | `mlo.h:278,287,293`; `mbk_lo.c:97,567` | partial | `create_model_figure`, `get_model_figure`, and `free_model_figures` provide a separate owned model catalog. Raw source-figure cloning/pointer ownership of `addlomodel` is not reproduced. |
| `addlosig`, `getlosig`, `dellosig` | `mlo.h:283,288,296`; `mbk_lo.c:380,596` | implemented | `create_signal`, `get_signal_by_index`, `delete_signal`, and signal accessors retain the signal index, aliases, and internal/external type. A signal's C `PRCN` is not represented (see RCN below). |
| `addlocon`, `getlocon`, `dellocon` | `mlo.h:282,291,295`; `mbk_lo.c:325,744` | implemented | `create_connector`, case-insensitive lookup, `delete_connector`, and pure-data name/signal/direction accessors. Direction codes `I/O/X/B/Z/T/P/R/L` are represented; `P/R/L` normalize to transceiver flow behavior while retaining their original code. |
| `addloins`, `getloins`, `delloins` | `mlo.h:280,289,294`; `mbk_lo.c:228,679` | implemented | `create_instance`, name lookup, and `delete_instance` preserve connector mappings in Alliance traversal order; accessors expose canonical instance/model names and terminal data. Model figure handles are invalidated on deletion, while stored model names survive. |
| `addlotrs`, `getlotrs`, `dellotrs` | `mlo.h:281,290,297`; `mbk_lo.c:137,632` | implemented | `create_transistor`, lookup, and `delete_transistor` model drain/gate/source/bulk signals, type flags, placement, and geometry as owned data. |
| `addlocap`/`dellocap`/`getlocap`/`setlocap`; resistor and inductor families | `mlo.h:311-332` | implemented | `create_passive`, lookup, deletion, and value updates represent capacitor, resistor, and inductor terminals, kinds, types, and values. |
| Figure, connector, and instance renaming | Concord-owned editing operations | implemented | `rename_figure`, `rename_connector`, and `rename_instance` keep case-insensitive indexes and handle stability consistent. |
| Signal aliases and `getsigname` | `losig_list.NAMECHAIN` (`mlo.h:145`); `getsigname` (`mlo.h:298`, `mbk_lo.c:1010`) | implemented | `add_signal_alias`, `remove_signal_alias`, and `get_signal_name` preserve aliases and the upstream shallowest-separator/first-tie display-name selection. |
| Figure model list (`MODELCHAIN`) and signal sizing/mode | `mlo.h:87,97,301-302` | implemented | `get_model_names`, `set_figure_mode`, `set_signal_size`, and `get_signal_size` expose owned model names, figure mode, and signal block size. Model names are rebuilt as instances change. |
| Signal-chain and sorting helpers | `lofigchain` (`mlo.h:299`, `mbk_lo.c:889`); `sortlocon`, `sortlosig` (`mlu.h:66-67`) | implemented | `build_signal_chains`, `sort_connectors`, and `sort_signals` produce typed owned results instead of writing `LOFIGCHAIN` ptypes into records. |
| `USER` ptype fields and `del*user` helpers | `mlo.h:99,115,125,138-149,303-307`; `mut.h` ptype APIs | partial | `set_user_value`, `get_user_value`, and `remove_user_value` use typed keys and safe integer/text/name-list payloads. Arbitrary `void *` payloads and unrelated ptype chains are deliberately not expressible; object deletion drops its owned user data. |
| Figure/connector direction utilities | `mlo.h:70-79`; `mlu.h:70-72` | partial | `LogicalDirection` converts all declared direction codes and exposes receiving/driving predicates. `restoredirvbe`, `guessextdir`, and `restorealldir` inference from external formats are not implemented. |
| `setsigsize`, `getsigsize` | `mlo.h:301-302`; `mbk_lo.c:1484-1517` | implemented | Signal block size is explicit per figure; invalid size changes return typed errors rather than terminating or mutating ptype storage. |
| `viewlo`, debug and diagnostic declarations | `mlo.h:300`; `mlu.h:53` | missing | C diagnostic output and pointer-oriented structure inspection are not modeled. |

## `mlu.h` utilities and flattening

| Declaration family | Upstream reference | Status | Concord behavior / omissions |
|---|---|---|---|
| `flattenlofig` | `mlu.h:48`; `mbk_lo_util.c:123` | partial | `flatten_instance` copies model signals, child instances, transistors, and passives into the containing owned figure, remaps connected external signals, and handles aliases. It omits pointer-graph side effects and clears copied user data. |
| `rflattenlofig` | `mlu.h:50`; `mbk_lo_util.c:1424` | partial | `flatten_figure` and `flatten_figure_recursive` flatten in owned traversal order. Explicit `keep_models` replaces the upstream global catalog lookup (`catal`). |
| `unflattenlofig` | `mlu.h:49`; `mbk_lo_util.c:1537` | missing | Reconstructing a hierarchy from flattened names and the optional C chain list is not implemented. |
| `loadlofig`, `savelofig` | `mlu.h:51-52` | missing | File I/O and loader/writer formats are intentionally out of scope. |
| `duplosig*`, `duplocon*`, `duploins*`, `duplotrs*`, `duplofig*` and analog duplicators | `mlu.h:54-65,76-81` | missing | Pointer-list cloning helpers are not exposed as operations over the owned graph. Flattening performs only the specific value copies it needs. |
| `sortlocon`, `sortlosig`, `givelosig` | `mlu.h:66-68` | implemented | Covered by `sort_connectors`, `sort_signals`, and `get_signal_by_index`. |
| `checkloconorder` | `mlu.h:69` | missing | C connector-order consistency diagnostics are not exposed. |

## `rcn.h` parasitic RC network

| Declaration family | Upstream reference | Status | Concord behavior / omissions |
|---|---|---|---|
| `lorcnet_list`, `lowire_list`, `lonode_list`, `loctc_list` | `rcn.h:120-165` | missing | No owned RC graph or per-signal network storage is implemented. |
| Network creation/lifecycle, node and wire operations, capacities, resistance, and coupling capacitance (`addlorcnet`, `freelorcnet`, `addonode`, `addlonode`, `addlowire`, `dellowire`, `addloctc`, `delloctc`, `addcapa`, `setcapa`, `getcapa`, `rcncalccapa`, and related helpers) | `rcn.h:171-230` | missing | RCN nodes, wires, tables, coupling lists, and derived capacities remain unported. `addcapa` is additionally marked as disappearing by the `mlo.h:285` comment. |

## Semantic and scope notes

- MBK identifiers are canonicalized to lowercase for case-insensitive lookup, matching `namealloc`-based name behavior. Signal aliases, net names, figure, instance, model, connector, and transistor/passive names are stored as shared `Arc<str>` (`InternedName`) allocations from `mbk::util::namealloc`, so repeated names such as `VDD` are allocated once per process. Name-keyed maps (`figure_names`, `connector_names`, `instance_names`) hold the same `Arc`s as the records, `create_instance` and flattening reuse the model's allocations instead of copying them, and lookups (`get_*_by_name`, `delete_*`) lowercase into a stack buffer (`util::with_canonical`) so they allocate nothing. Like Alliance's `NAME_HASHTABLE`, the pool is never freed. Sharing is covered by `tests/concord_mbk_logical_interning.rs`.
- Owned database and object handles replace `HEAD_LOFIG`, linked-list pointer identity, and process-global model catalogs. File-backed `getlofig`/loader behavior is therefore not implied by in-memory lookup.
- Typed ptype values intentionally exclude arbitrary pointers; only data with a safe owned representation is retained.
- All supported declarations were checked for deprecation markers. The only explicit marker found in these headers is the `addcapa disparait` comment; no formal deprecated annotations were present.
- The Rust logical API is implemented under `src/concord/mbk/logical.rs` and its submodules; public integration coverage is in `tests/concord_mbk_logical*.rs`.
