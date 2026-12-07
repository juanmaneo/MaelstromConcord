# Alliance BVL inventory

Upstream: Alliance v5.1.1 `alliance/src/bvl/src/`. The installed header is `bvl.h`, selected by `include_HEADERS` in the package `Makefile.am`. No BVL deprecation markers were found in the installed header, package C sources, or package-local documentation; deprecation status is therefore unconfirmed. No BVL-specific manual or package-local documentation file was found.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `BVL_TRACE`, `BVL_KEEPAUX`, `BVL_CHECKEMPTY` (`bvl.h:17-19`) | Bit flags used by `vhdlloadbefig` in `bvl_parse.c`. | `partial` — exported as `u32` constants with the exact values. |
| `bvl_name` (`bvl.h:32-38`) | Plain name and vector-bound record with `short` bounds and scalar/array flag. | `partial` — `ObjectName` stores an owned name, `i16` bounds, and the raw flag byte. |
| `g_type` (`bvl.h:40-44`) | Plain `long` value and flag record. | `partial` — `TypeValue` stores platform `c_long` and the raw flag byte. |
| `bvl_getvers` (`bvl.h:63`, `bvl_util.c:21-28`) | Returns the static revision string `v114`. | `partial` — `revision()` returns the equivalent static string. |
| `bvl_printabl` (`bvl.h:71`, `bvl_util.c:394-415`) | Inserts line breaks by replacing the first space at or after each 60-byte boundary, scanning onward from each replacement. | `partial` — `wrap_expression` implements the in-place behavior on a Rust `String`. |
| `bvl_expr` (`bvl.h:24-30`) | Contains identifier/time/width plus a pointer to ABL chain data. | `missing` — its nested pointer-owned ABL list is not represented by a standalone safe value record. |
| BVL globals (`bvl.h:52-57`) | Parser error state, current filename, auxiliary mode, and head figure. | `missing` — process-global parser and BE figure state are not modeled. |
| `bvl_error`, `bvl_message`, `bvl_vpor`, `bvl_vaux`, `bvl_vbux`, `bvl_vreg` (`bvl.h:64-70`) | Error/message handling or access to behavior-figure records and global state. | `missing` — these require process output/error handling or BE figure ownership. |
| `bvl_abl2str` (`bvl.h:65`, `bvl_util.c:421-510`) | Converts an ABL chain using BE vector-name handling and a mutable C buffer. | `missing` — its behavior depends on ABL chain and BE naming APIs. |
| `vhdlloadbefig` (`bvl.h:74`, `bvl_parse.c`) | Opens VHDL input, runs a global parser, updates environment/global state, and validates the BE figure. | `missing` — file I/O, parser globals, error handling, and BE figure APIs are outside this slice. |
| `vhdlsavebefig` (`bvl.h:75`, `bvl_drive.c`) | Serializes a BE figure to a VHDL file and reports through BE process state. | `missing` — file I/O, global environment, and BE figure APIs are outside this slice. |

This slice is source-derived and covered by integration tests; it has not been Oracle-tested. C `short`, `long`, and `char` record members map to `i16`, platform `c_long`, and raw `u8` values respectively. The Rust formatter uses byte offsets, matching the C function's byte-oriented 60-character scan for ASCII VHDL expressions.
