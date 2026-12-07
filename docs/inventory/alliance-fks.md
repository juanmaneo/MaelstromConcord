# Alliance FKS inventory

Upstream: Alliance v5.1.1 `alliance/src/fks/src/`. The installed header is `fks.h`, selected by the package `Makefile.am`. A search of the FKS headers and C sources found no deprecation markers; the package installs no FKS-specific manual or documentation file.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `kissloadfsmfig` (`fks.h:68`) | `fksparse.c:208-537`; reads a named KISS file through `mbkfopen`, mutates an FSM figure, and uses process-global parser buffers and line state. Parse/open failures call the fatal `fkserror` path. | `missing` — skipped because file I/O and implicit parser globals are required. |
| `kisssavefsmfig` (`fks.h:69`) | `fksdrive.c:341-396`; writes a KISS file, constructs/destroys FSM BDD state, and temporarily switches process-global BDD system/circuit pointers. Open and invalid-stack failures use the fatal error path. | `missing` — skipped because file I/O, global BDD state, and fatal error handling have no meaningful safe equivalent in this isolated slice. |

No other declarations are installed by FKS. The parser's internal helpers are not part of `fks.h` and are not treated as installed APIs.
