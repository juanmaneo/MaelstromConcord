# Alliance CTL inventory

Upstream: Alliance v5.1.1 `alliance/src/ctl/src/`. The installed header is `ctl.h`, selected by `include_HEADERS` in the package `Makefile.am`. A search of CTL headers, C sources, and its installed `man5/ctl.5` documentation found no deprecation markers.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `ctlline_list`, `addctlfileline`, `addctlline` (`ctl.h:142-148, 319-320`) | `ctladd.c:388-435`; canonicalizes source names, deduplicates identical source/line pairs, and inserts a line after the last lower-numbered entry of the same source. `addctlline` uses a null source name. | `partial` — `SourceLineList` uses owned optional source names and platform `c_long` line numbers, deduplicates by source value and line, and preserves per-source ordering without global state. |
| `delctlline` (`ctl.h:286`, `ctldel.c:227-251`) | Unlinks a node identified by pointer and returns whether it was found. | `partial` — `SourceLineList::delete` removes by unique source-line value instead of node identity; remaining entries retain their order. |
| `allocctlline`, `freectlline` (`ctl.h:298, 350`) | Linked-list node allocation and release. | `partial` — Rust list ownership handles storage; no separate allocation or release API is exposed. |
| `viewctlline` (`ctl.h:363`, `ctlview.c:84-111`) | Prints `\n--> Line`, `\n\t\tLINE  : `, then `  NAME [LINE]` when the source pointer differs from the previous entry (starting from a null name) and `  [LINE]` otherwise, then `\n<-- Line`. | `implemented` — `SourceLineList::view` returns the text as an owned `String` instead of writing to stdout. An unqualified line following a named one renders the null name as `(null)`, matching glibc's `%s` of a null pointer (undefined behavior in ISO C). Name changes are detected by string value, not pointer identity. |
| CTL figure, type, symbol, declaration, and formula records and APIs (`ctl.h:150-363`) | Figure records own VEX expressions and use process-global figure/hash state; declaration/formula creation and validation report failures through CTL's fatal error path. | `missing` — not ported in this slice. |

The C routine compares interned source-name pointers; Rust uses owned string-value equality. The per-source ordered insertion and unrelated-entry relative order are retained. This slice is source-derived and covered by integration tests; it has not been Oracle-tested.
