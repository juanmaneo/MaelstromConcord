# Alliance RTD inventory

Upstream: Alliance v5.1.1 `alliance/src/rtd/src/`. The installed header is `rtd.h`, selected by `include_HEADERS` in the package `src/Makefile.am`. A search of the RTD headers and C sources found no deprecation markers; no RTD-specific manual or documentation file is installed in this package.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `savertlfig` (`rtd.h`) | `rtd_drive.c:426-439`; serializes a complete RTL figure to an Alliance-managed file and terminates via `rtderror` if opening fails. | `missing` — skipped because this is file I/O. |
| `loadrtlfig` (`rtd.h`) | `rtd_parse.c:685-703`; parses an Alliance-managed RTL file, mutates a figure, and terminates via `rtderror` on open or parse errors. The parser maintains process-global scanner state. | `missing` — skipped because file I/O, implicit parser state, and fatal error handling have no safe standalone equivalent. |
| `getrtlfig` (`rtd.h`) | `rtd_get.c:102-125`; searches the process-global `HEAD_RTLFIG` list and creates/loads a missing figure by calling `loadrtlfig`. | `missing` — skipped because it depends on global figure state and may perform file I/O. |
| `rtlenv` (`rtd.h`) | `rtd_get.c:92-95`; empty function. | `missing` — no behavior to port. |

The data model is provided by the separate RTN/VEX packages; this note records only RTD's installed API. The declaration-only scaffold remains until a meaningful safe API can be separated from global state and I/O.
