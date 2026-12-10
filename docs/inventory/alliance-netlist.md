# Alliance netlist slice inventory

Pinned upstream: Alliance VLSI 5.1.1. Source references are relative to the corresponding package's `src/` directory in the pinned checkout. This inventory records implemented, partial, and missing declarations for the whole assigned slice.

## `ftl`

Installed header: `ftl.h`. No declarations in this header are marked deprecated by Alliance 5.1.1.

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

## `elp`

Installed header: `elp.h`. No declarations in this header are marked deprecated by Alliance 5.1.1.

| Declaration | Upstream reference | Status | Notes |
|---|---|---|---|
| `elpLang` and language codes/default | `elp.h:29,36-38`; `elp.c:35` | partial | Typed `Language` and `DEFAULT_LANGUAGE` capture the English/French codes and default; mutable global language state is not reproduced. |
| Table sizes and named indices for transistor, shrink, model, voltage, capacitance, and general parameters | `elp.h:30-35,53-64,67-94,100-108` | implemented | Rust enums and `*_PARAMETER_COUNT` constants preserve all upstream table indices. |
| `elpShrink` | `elp.h:54`; `elp.c:30` | partial | Owned values in `TechnologyParameters`; upstream defaults (multipliers 1.0, reductions 0.0) are preserved. |
| `elpModel`, `elpVoltage`, `elpCapa`, `elpGeneral` | `elp.h:68,76,84,105`; `elp.c:31-34` | partial | Typed value accessors preserve their table shapes and zero/default values. No parser-populated global state. |
| `elpTechnoName`, `elpTechnoFile`, `elpTechnoVersion` | `elp.h:48-50`; `elp.c:23-25` | partial | `ElpEnvironment::technology_file` is the owned equivalent of the filename written by `elpenv`; technology name/version metadata and mutable globals remain unported. |
| `elpEsimName`, `elpModelName`, `elpEsimLevel` | `elp.h:97-101`; `elp.c:26-29` | partial | `SimulatorModel` and `DEFAULT_MODEL` model the documented MOS default; simulator identity and level remain unported. |
| `elpenv()` | `elp.h:112`; `elp.c:51-65`; `Makefile.am:1` | implemented | `ElpEnvironment::{from_environment, from_lookup}` select an owned technology filename. Present `ELP_TECHNO_NAME` wins (including empty); otherwise append literal `/etc/prol.elp` to environment `ALLIANCE_TOP`, or the explicitly supplied build-time `ALLIANCE_TOP` fallback. Lookup is lazy and ordered, non-UTF-8 OS strings are preserved, and empty/trailing-slash roots are not normalized. See parity notes below and `tests/concord_elp_environment.rs`. |
| `elpLoadElp()` | `elp.h:113`; `elp.c:82-165` | missing | Loads through the Yacc parser, validates required values, and derives optional voltages. |
| `elpLotrsShrink`, `elpLotrsCapaDrain`, `elpLotrsCapaSource` | `elp.h:114-116`; `elp.c:182-369` | missing | Depend on mutable MBK transistor geometry; shrink also depends on global model type, scale, and ACM mode. |
| `elpLotrsCapaGrid` | `elp.h:117`; `elp.c:370-416` | partial | `TechnologyParameters::grid_capacitance` implements the pure formula from explicit model, polarity, width, length, nonzero `SCALE_X`, and gate-to-diffusion short flags (the C `GRID->SIG != DRAIN/SOURCE->SIG` tests). MOS uses the `CGS` area and `CGP` width-perimeter terms; MES uses `CSGD`/`CSGS` area terms only for unshorted terminals. It returns the `f64` sum as `f32`, matching C's float return. The global `elpModelType` is an explicit `SimulatorModel` argument and the MBK `TRANSN`/`TRANSP` type is a `ChannelPolarity` argument; together they select the row as in `elp.c:376-396` (MOS: NMOS/PMOS rows; MES: EMES/DMES rows), so callers can pass different models per call but Alliance's single global model is not stored. C squares `SCALE_X` as a `long` before the `double` cast (signed overflow is undefined) while Rust squares it as `f64`; results agree for in-range scales. A zero `SCALE_X` (C division by zero) is unrepresentable via `NonZeroI64`. The MBK adapter and Oracle comparison are not implemented; covered by `tests/concord_elp_grid_capacitance.rs`. |
| `elpLofigCapaDiff`, `elpLofigCapaGrid`, `elpLofigShrink` | `elp.h:118-120`; `elp.c:418-519` | missing | Depend on the MBK logical-figure graph and the unported transistor operations. |
| `elpError(short, ...)` | `elp.h:121`; `elperror.c:38-114` | missing | Variadic diagnostic formatting is not represented by the parameter-model increment. |

The implemented Rust parameter and environment APIs are in `src/concord/elp.rs`; integration tests cover all enum indices, default table values, independent table updates, and technology-file selection.

### `elpenv` provenance and parity limits

The filename selector is source-derived from Alliance commit `683e3296471174273d4234f43550bf15b29e77ca`, `alliance/src/elp/src/elp.c:51-65`. `Makefile.am:1` defines `TECHNOLOGY` as `etc/prol.elp`. The caller supplies the build-specific `ALLIANCE_TOP` macro value rather than baking in a developer's installation prefix. The C function always returns zero; the Rust constructors return the selected settings directly, with no fallible operation or error channel to erase. Existing typed errors elsewhere are unchanged.

Owned `OsString` storage replaces `elpTechnoFile[256]` and process-global mutation. Paths longer than the C buffer are supported safely instead of reproducing unchecked `strcpy`/`sprintf` overflow; inputs are NUL-free OS environment strings. No existence checks, file opening, parser calls, name interning, or path normalization occur. The lookup wrapper does not reproduce `mbkgetenv` tracing. Each call produces a fresh snapshot rather than updating Alliance globals. `tests/concord_elp_environment.rs` exercises the public API separately from implementation tests; no built-Oracle differential comparison has been run.

## Remaining assigned packages

`fks`, `rtd`, `scl`, `vpn`, `ctl`, `ctp`, `abt`, `rtn`, `fsm`, `bvl`, `fvh`, `vbh`, and `asimut` have not yet been inventoried or ported in this worktree.
