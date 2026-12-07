# Alliance CTP inventory

Upstream: Alliance v5.1.1 `alliance/src/ctp/src/`. The installed header is `ctp.h`, selected by `include_HEADERS` in the package `src/Makefile.am`. A search of the CTP headers and C sources found no deprecation markers; the package installs no CTP-specific manual or documentation file.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `loadctlfig` (`ctp.h`) | `ctp_parse.c:82-109`; opens and parses a `.ctl` input file, mutates and returns global `CTP_HEADFIG`, and uses process-global error flag, filename, and line number state from `ctp_util.c:52-58`. | `missing` — skipped because file I/O and implicit parser globals are required. |

The other CTP headers and routines are parser implementation details and are not installed APIs. The parser's accumulated diagnostics are stored in global state; its failure path does not expose a typed Rust result independently of that state.
