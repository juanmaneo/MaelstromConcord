# Alliance RTN inventory

Upstream: Alliance v5.1.1 `alliance/src/rtn/src/`. The installed header is `rtn.h`, selected by `include_HEADERS` in the package `Makefile.am`. No deprecation markers were found in the installed header, package C sources, or package-local documentation; deprecation status is therefore unconfirmed. No RTN-specific manual or package-local documentation file was found.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| RTL direction, kind, declaration, assignment, register-mode, BiVex, and FSM code constants (`rtn.h:64-149`) | Integer discriminants and family sizes used in RTL records. | `partial` — exported with the exact integer values and family counts. |
| `RTL_DIR_TYPE`, `RTL_KIND_TYPE`, `RTL_DECLAR_TYPE`, `RTL_BIVEX_TYPE`, `RTL_ASG_TYPE`, `RTL_ASG_REGISTER_TYPE` (`rtn.h:408-413`, initialized in `rtnadd.c`) | Fixed uppercase label arrays indexed by the corresponding code constants. | `partial` — exported as immutable string slices with the source order and labels. |
| `GetRtlFsmTrans` (`rtn.h:155`) | Casts a chain payload to a mutable FSM-transition pointer. | `missing` — it depends on raw linked-list pointer representation. |
| RTL linked records (`rtn.h:163-404`): `rtlsym`, `rtldecl_list`, `rtlbivex_list`, `rtlasg_list`, `rtlfsmasg_list`, `rtlfsmstate_list`, `rtlfsmtrans_list`, `rtlfsm_list`, `rtlgen_list`, `rtlport_list`, `rtlmod_list`, `rtlmap_list`, `rtlins_list`, `rtlfig_list` | RTL graph nodes contain VEX pointers, linked-list pointers, reverse links, allocator-managed arrays, and opaque user data. | `missing` — not modeled as C-shaped raw-pointer records; a safe RTL graph needs ownership-aware VEX and figure types. |
| `HEAD_RTLFIG` and mutable name arrays (`rtn.h:406-413`) | Process-global current figure and global label tables. | `missing` — global mutable figure state is not modeled. |
| Allocation/free families (`allocrtl*`, `freertl*`; `rtn.h:426-462`) | Allocate and recursively release allocator-managed RTL nodes and their VEX expressions. | `missing` — Rust ownership should replace these C allocation/free pairs. |
| Add family (`addrtlfig`, `addrtldecl`, `addrtlasg`, `addrtlasgafter`, `addrtlasgbivex`, `addrtlfsm*`, `addrtlmod*`, `addrtlins*`; `rtn.h:470-488`) | Mutates the global or supplied RTL figure and links records containing VEX expressions. | `missing` — depends on the unported owned RTL/VEX graph. |
| Delete family (`delrtlfig`, `delrtlasg`; `rtn.h:496-497`) | Removes and frees globally or figure-linked assignments. | `missing` — depends on C global figure state and graph ownership. |
| Search family (`searchrtlfig`, `searchrtldecl`, `searchrtlsym`, `searchrtlfsmstate`, `searchrtlmod`, `searchrtlins`, `searchrtlmodport`; `rtn.h:505-512`) | Looks up records in the global figure or its C hash tables/lists. | `missing` — depends on unported RTL records and global/hash-table representation. |
| Get family (`getrtlsymdecl`, `getrtlsymdeclpos`; `rtn.h:520-521`) | Resolves a symbol through VEX vector positions and reports invalid indices through RTL error handling. | `missing` — depends on VEX state and process error reporting. |
| View family (`viewrtlsym`, `viewrtldecl`, `viewrtlbivex`, `viewrtlasg`, `viewrtlfig`, `viewrtlfsm`, `viewrtlins`, `viewrtlmod`, `viewrtlport`, `viewrtlmap`, `viewrtlgen`; `rtn.h:529-540`) | Prints RTL records through Alliance logging/output facilities. | `missing` — process output and the unported RTL graph are outside this slice. |

This constants/name-table slice is source-derived and covered by integration tests; it has not been Oracle-tested. The mutable C name arrays are represented as immutable Rust slices because the inspected package initializes them once with fixed labels and does not modify them.
