# Coriolis routing port inventory

Pinned source: Coriolis `v2.5.4`, checkout `target/coriolis-v2.5.4`. Deprecation status is `unknown` unless the source marks an API deprecated; the reviewed Foehn registrations and declarations below contain no deprecation marker. `implemented` means local behavior is present but not Oracle-parity-tested. `partial` means only a local boundary or subset is present. `missing` means no behavior is ported.

## Foehn (`foehn`)

### `DagExtension`

Python registrations are in `foehn/src/PyDagExtension.cpp:162-171,174-217,221-243`; property semantics are in `foehn/src/foehn/DagProperty.h:106-120,126-217`.

| Declaration | Upstream source | Rust status | Deprecation |
| --- | --- | --- | --- |
| `isPresent` | `PyDagExtension.cpp:162,221` | implemented | unknown |
| `isNetOwned` | `PyDagExtension.cpp:163,223` | implemented | unknown |
| `isInstanceOwned` | `PyDagExtension.cpp:164,225` | implemented | unknown |
| `getFlags` | `PyDagExtension.cpp:165,227` | implemented | unknown |
| `setFlags` | `PyDagExtension.cpp:166,231`; `DagProperty.h:93` | implemented | unknown |
| `resetFlags` | `PyDagExtension.cpp:167,233`; `DagProperty.h:94` | implemented | unknown |
| `getMinDepth` | `PyDagExtension.cpp:168,235`; `DagProperty.h:88` | implemented | unknown |
| `getMaxDepth` | `PyDagExtension.cpp:169,237`; `DagProperty.h:89` | implemented | unknown |
| `setMinDepth` | `PyDagExtension.cpp:170,239`; `DagProperty.h:90` | implemented | unknown |
| `setMaxDepth` | `PyDagExtension.cpp:171,241`; `DagProperty.h:91` | implemented with corrected max-field assignment | unknown |
| `getDriver` | `PyDagExtension.cpp:174-193,229` | implemented | unknown |
| `setDriver` | `PyDagExtension.cpp:195-215,243` | implemented | unknown |
| Constants `Ignore`, `Reached` | `DagProperty.h:106-107`; module binding in `PyDagExtension.cpp:267-268` | implemented as `IGNORE`, `REACHED` | unknown |

The Rust surface is `maelstrom::foehn::dag_extension::{DagEntity, DagEntityKind, InstanceId, DagExtension}`. `DagEntity` is a local stand-in for Hurricane `DBo` because the shared Hurricane property-attachment API is owned by another worktree and was not assumed available. A property is explicitly attached with `DagExtension::create`; operations on entities without a property retain upstream's defaults/no-op behavior. The upstream inline `DagProperty::setMaxDepth` mistakenly assigns `_minDepth`; Rust writes `_maxDepth` according to the declaration's name and the corresponding getter. This intentional correction needs an integration decision if strict bug-for-bug parity is required.

### Other registered Foehn declarations

Registration evidence is in `foehn/src/PyFoehn.cpp:54-85`, `foehn/src/PyFoehnEngine.cpp:102-120,137-170,178-190`, and `foehn/src/PyDag.cpp:76-176,185-200`. Their deprecation status is unknown; none is marked deprecated in the reviewed binding tables.

| Class and declarations | Source | Rust status | Deprecation |
| --- | --- | --- | --- |
| `FoehnEngine`: `get`, `create`, `getDag`, `newDag`, `clear`, `destroy` | `PyFoehnEngine.cpp:102-120,137-170,178-190` | missing | unknown |
| `Dag`: `setDffRe`, `setIgnoredNetRe`, `setIgnoredMasterNetRe`, `addDStart`, `dpropagate`, `resetDepths`, `getDOrder` | `PyDag.cpp:76-176,185-200` | missing | unknown |
| `DagExtension`: listed above | `PyDagExtension.cpp:162-243` | partial at the Coriolis-object integration boundary | unknown |

## Other routing components

The existing module files `src/maelstrom/{anabatic,bora,equinox,etesian,foehn,katana,seabreeze,solstice,tramontana,unicorn}.rs` establish component namespaces only, except for the Foehn `DagExtension` slice above. The Python registration tables and declarations for the other nine components have not yet been enumerated here; their classes, methods, and per-declaration deprecation status remain unverified. Do not interpret a namespace scaffold as an API port.
