# Alliance BTR inventory

Upstream: Alliance v5.1.1 `alliance/src/btr/src/`. The installed header is `btr.h`, selected by `include_HEADERS` in the package `Makefile.am`. A search of the installed header and BTR C source found no deprecation markers; no BTR-specific manual or documentation file is installed in this package.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `btrvarorder` (`btr.h:68`); `allocbtrvarorder`, `freebtrvarorder`, `resizebtrvarorder` (`btr.h:133, 146, 158`) | `btralloc.c`, `btrfree.c`, and `btrresize.c`; a zero-initialized `long` array whose overlapping prefix survives resize and whose newly added entries are zeroed by `autresize`. | `partial` — Rust `VariableOrder` owns platform `c_long` entries, provides checked allocation/resizing and mutable/immutable slices, and preserves the C initialization/resize behavior. Ownership replaces the paired C allocation/free calls. |
| BTR transition-function and transition-relation structs and operations (`btr.h:70-208`) | BDD nodes and associations are tied to the C BDD system's reference management, global local-system selection and callback API. | `missing` — not ported in this slice; safe Rust ownership semantics need a Concord BDD API for these handles. |
| Other BTR allocation/free/resize declarations (`btr.h:131-160`) | Arrays contain BDD node pointers or the C transition structs. | `missing` — not ported in this slice. |

The port uses a fallible Rust reserve operation and reports capacity/allocation failure instead of invoking Alliance's fatal allocator error path. The BDD-coupled API remains unported rather than exposing raw pointers or reproducing the C global state. This slice is source-derived and covered by integration tests; it has not been Oracle-tested.
