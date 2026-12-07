# Alliance netlist slice inventory

Pinned upstream: Alliance VLSI 5.1.1. Source references below are relative to `alliance/src/ftl/src/` in the pinned checkout. This is the first increment of the netlist slice; other assigned packages remain scaffold-only.

## `ftl`

Installed header: `ftl.h`.

| Declaration | Upstream reference | Status | Notes |
|---|---|---|---|
| `FSM_IN`, `FSM_OUT`, `FSM_KISS_FORMAT`, `FSM_VHDL_FORMAT` globals | `ftl.h:63-67`; initialization in `ftlacces.c:95-113` | partial | Represented by typed `FsmFormats` selections, using string-value equality and Alliance defaults; process-global mutable state and environment binding are intentionally not reproduced. |
| `fsmenv()` | `ftl.h:76`; `ftlacces.c:95-113` | partial | `FsmFormats::new` models default selection and validates explicit values; reading the C `mbkgetenv` variables is not implemented. |
| `getfsmfig(char *Name)` | `ftl.h:77`; `ftlacces.c:172-195` | missing | Depends on the shared FSM figure registry and KISS/VHDL loaders. |
| `loadfsmfig(fsmfig_list *Figure, char *Name)` | `ftl.h:78`; `ftlacces.c:121-139` | missing | Dispatches to the format-specific loaders; those parsers and the `fsmfig_list` type are not ported in this increment. |
| `savefsmfig(fsmfig_list *Figure)` | `ftl.h:79`; `ftlacces.c:147-164` | missing | Dispatches to the format-specific writers; those writers and the `fsmfig_list` type are not ported in this increment. |

The Rust equivalents `FsmFormat`, `FsmFormats`, and `FtlError` live in `src/concord/ftl.rs`. Unsupported selectors preserve the upstream input-vs-output distinction while returning a typed error instead of terminating through `ftlerror`.

### Internal, non-installed FTL headers

`ftlacces.h` declares defaults (`FTL_DEFAULT_IN` and `FTL_DEFAULT_OUT`, both `"fsm"`) and four format-specific functions at lines 54-55 and 78-81: `kissloadfsmfig`, `kisssavefsmfig`, `vhdlloadfsmfig`, and `vhdlsavefsmfig`. They are not part of the installed `ftl.h` API and remain unported with the figure readers/writers.

`ftlerror.h` declares numeric codes `FTL_UNKNOWN_FSM_IN = 0` and `FTL_UNKNOWN_FSM_OUT = 1` plus `ftl_error` at lines 57-58 and 84. The Rust `FtlError` keeps input/output as typed variants rather than exposing the C numeric codes; file/line diagnostic formatting is unported.

## Remaining assigned packages

`elp`, `fks`, `rtd`, `scl`, `vpn`, `ctl`, `ctp`, `abt`, `rtn`, `fsm`, `bvl`, `fvh`, `vbh`, and `asimut` have not yet been inventoried or ported in this worktree.
