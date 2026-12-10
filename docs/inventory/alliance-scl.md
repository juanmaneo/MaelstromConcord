# Alliance SCL inventory

Upstream: Alliance v5.1.1 `alliance/src/scl/src/`. The installed header is `scl.h`, selected by `include_HEADERS` in the package `Makefile.am`. No deprecation markers were found in the installed header or package C sources. SCL has no package-local manual or documentation directories, so no deprecation status is reported by local documentation.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `SCP_*` layout values (`scl.h:58-72`) | Box, connector, cell, and clustered-routing dimensions and steps. | `partial` — exported as constants with the exact header values. |
| `SCH_FROM_*`, `SCH_*_TYPE`, `SCH_ROOT_CON_*`, `SCH_SOURCE_*` (`scl.h:80-90`, `129-145`) | Source kinds, property identifiers, connector root kinds, and source codes stored in SCL records. | `partial` — exported with integer widths matching the corresponding source declarations. |
| `SCH_BOX_*`, `Is/Set/ClearSchBox*` (`scl.h:98-105`, `158-184`) | Bit masks and operations on box `FLAGS`. | `partial` — `SchBoxFlags` wraps the C `long` and preserves unrelated bits. |
| `SCH_CON_IN` through `SCH_CON_VEC_LAST`, `Is/Set/ClearSchCon*` (`scl.h:113-119`, `192-218`) | Connector direction/type bits stored in the C `unsigned short TYPE`. | `partial` — `SchConnectorType` keeps the upstream field width and provides typed bit operations. |
| `SCH_CON_TAGED`, `SCH_CON_PLACED`, connector flag macros (`scl.h:121-123`, `220-226`) | Connector placement/tag bits stored separately in the C `long FLAGS`. | `partial` — `SchConnectorFlags` models that separate field. |
| `SCH_NET_*`, net flag macros (`scl.h:124-127`, `234-242`) | Canal and output-direction bits stored in net `FLAGS`; direction query masks off unrelated flags. | `partial` — `SchNetFlags` preserves the C `long` and mirrors the upstream bit operations. |
| `schwir_list`, `schnet_list`, `schcon_list`, `schbox_list`, `schfig_list` (`scl.h:267-376`) | Linked graph records with raw pointers to nets, connectors, boxes, source records, and user data. | `missing` — graph ownership and pointer relationships need a broader safe representation. |
| `HEAD_SCHFIG`, `SCH_IN`, `schenv` (`scl.h:384-398`, `schalloc.c:70`) | Process-global schematic figure list and input environment. | `missing` — mutable process-global state has no standalone safe equivalent. |
| `allocsch*`, `freesch*`, `addsch*`, `delschfig`, add-connector convenience macros (`scl.h:406-447`, `250-254`) | Allocate, free, and mutate process-managed graph records. | `missing` — these depend on pointer ownership, linked graph state, or global state. |
| `viewsch*` (`scl.h:455-459`) | Print schematic records to process output. | `missing` — process-output behavior is outside this data-only slice. |
| `getschvectorname` (`scl.h:467`, `schget.c:84-109`) | Splits a vector name at the first space, interns the radical via `namealloc`, and parses the index with `atoi`; returns null when there is no space. The C code copies into a fixed 128-byte buffer. | `partial` — `scl::get_vector_name` returns `Ok(None)` for no space, the interned radical and `atoi`-compatible index otherwise (via `mbk::util::vector_index`). Out-of-`int` indices return `VectorNameError::IndexOutOfRange`, where C is undefined. Names longer than 127 bytes are not truncated, so the C overflow is not reproduced. The index parser skips ASCII whitespace but not vertical tab, unlike C `isspace`. Not Oracle-tested; source-derived from the pinned `schget.c`. |
| `lofig2schfig`, `befig2schfig`, `placerouteschfig` (`scl.h:475-484`) | Convert logical/behavior figures or place and route a schematic figure. | `missing` — these depend on other Alliance graph packages and mutable schematic state. |

This slice is source-derived and covered by integration tests; it has not been Oracle-tested. The Rust wrappers keep box flags, connector type bits, connector flags, and net flags in separate types because the C header stores them in distinct record fields with different widths.
