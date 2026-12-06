# Upstream API inventory and port status

This inventory is tied to the source trees used by the Oracle build. Rust Concord is the port of
Alliance; Rust Maelstrom is the port of the complete Coriolis suite. Hurricane is Coriolis's C++
database component, not a synonym for the whole Rust Maelstrom project. The Hurricane Python binding
name `Box` is therefore represented in Rust as `maelstrom::HardwareBox`.

## Pinned source provenance

| Upstream | Version | Verified commit | Checkout |
| --- | --- | --- | --- |
| Alliance | `v5.1.1` | `683e3296471174273d4234f43550bf15b29e77ca` | `target/alliance-v5.1.1` |
| Coriolis | `v2.5.4` | `e5baf38a394a81eddf2337dc3779161e321a60b4` | `target/coriolis-v2.5.4` |

These source trees are ignored under `target/`. The Dockerfile independently clones the same tagged
releases into the Oracle image. Do not commit the checkouts or push any changes.

## Alliance / Concord

The source of truth for the installed C header surface is each `include_HEADERS` assignment in
`alliance/src/*/Makefile.am`. At the pinned revision there are **31 packages and 52 installed
headers**. Concord's package scaffolding and exact per-package header names are in
[`src/concord.rs`](../src/concord.rs) and [`src/concord/mbk.rs`](../src/concord/mbk.rs); the
regression test [`tests/concord_scaffold.rs`](../tests/concord_scaffold.rs) checks the package and
header totals as well as the source-derived names.

| Concord package | Installed Alliance headers |
| --- | --- |
| `abe` | `abe.h` |
| `abl` | `abl.h` |
| `abt` | `abt.h` |
| `abv` | `abv.h` |
| `asimut` | `sch.h` |
| `aut` | `aut.h` |
| `bdd` | `bdd.h` |
| `beh` | `beh.h`, `cst.h` |
| `bhl` | `bhl.h` |
| `btr` | `btr.h` |
| `bvl` | `bvl.h` |
| `ctl` | `ctl.h` |
| `ctp` | `ctp.h` |
| `druc` | `vrd.h` |
| `elp` | `elp.h` |
| `fks` | `fks.h` |
| `fsm` | `fsm.h` |
| `ftl` | `ftl.h` |
| `fvh` | `fvh.h` |
| `genlib` | `mgn.h`, `mbkgen.h`, `genlib.h`, `dgn.h` |
| `genpat` | `genpat.h` |
| `log` | `log.h` |
| `mbk` | `mlu.h`, `mlo.h`, `mpu.h`, `mph.h`, `mut.h`, `rcn.h`, `msl.h` |
| `pat` | `pat.h`, `ppt.h`, `phl.h` |
| `rds` | `rds.h`, `rfm.h`, `rtl.h`, `rwi.h`, `rpr.h`, `rut.h` |
| `rtd` | `rtd.h` |
| `rtn` | `rtn.h` |
| `scl` | `scl.h` |
| `vbh` | `vbh.h`, `vbl.h`, `vvh.h`, `vtl.h`, `vpd.h` |
| `vex` | `vex.h` |
| `vpn` | `vpn.h` |

**Port state:** every package namespace is scaffolded; `mbk` contains an existing partial physical
model, and `abl` now has a first declaration-level Rust slice. The other package namespaces currently
record their exported header surface only and do not claim declaration-level Rust parity. A header
being installed does not establish that every contained declaration is non-deprecated. Deprecation
status must be assessed per API from upstream source/documentation; an absent deprecation marker is
not evidence that an API is current.

### ABL declaration inventory (first slice)

Source boundary: `target/alliance-v5.1.1/alliance/src/abl/src/Makefile.am:3` installs `abl.h`.
The public declaration list is `target/alliance-v5.1.1/alliance/src/abl/src/abl.h:63-395`;
operator arities are defined in `ablis.c:64-81`, and constructor/special-literal behavior is in
`ablcreate.c:76-280` and `ablenv.c:69-105`.

| Header declaration family | Upstream names | Rust status |
| --- | --- | --- |
| Operator codes and count | `ABL_OR`, `ABL_AND`, `ABL_XOR`, `ABL_NOT`, `ABL_NOR`, `ABL_NAND`, `ABL_NXOR`, `ABL_STABLE`, `ABL_AF`, `ABL_AG`, `ABL_AX`, `ABL_AU`, `ABL_EF`, `ABL_EG`, `ABL_EX`, `ABL_EU`, `ABL_MAX_OPERATOR` | `Operator` maps codes and fixed arities. |
| Modes | `ABL_POLAR_NEGATIVE`, `ABL_POLAR_POSITIVE`; `ABL_VIEW_INFIX`, `ABL_VIEW_PREFIX`, `ABL_VIEW_POSTFIX`, `ABL_VIEW_VHDL`; `ABL_SUPPORT_CHAIN`, `ABL_SUPPORT_PTYPE` | `Polarity`, `ViewMode`, and `SupportType` map codes. |
| Representation and globals | `ablexpr` (`chain_list` alias); `ABL_OPERATOR_NAME`, `ABL_OPERATOR_UPPER_NAME`, `ABL_ATOM_NAME_ZERO`, `ABL_ATOM_NAME_ONE`, `ABL_ATOM_NAME_DC`, `ABL_ATOM_NAME_TRISTATE` | Expression AST and four special literal constructors are present; operator name tables and C chain macros are not. |
| Construction and lifecycle | `ablenv`, `freeablexpr`, `createablatom`, `createablatomone`, `createablatomzero`, `createablatomdc`, `createablatomtristate`, `createabloper`, `createablbinexpr`, `createablnotexpr`, `createablxorbinexpr`, `createablunaryexpr`, `optimablbinexpr`, `optimablnotexpr`, `optimablxorbinexpr`, `optimablunaryexpr`, `addablqexpr`, `addablhexpr`, `dupablexpr`, `delablexpr`, `delablexprnum` | Atom, fixed-arity unary/binary construction, and boolean literal NOT are scaffolded; optimization, ownership/lifecycle, queue/head mutation, and XOR-specialized behavior are not. |
| Queries and support | `getabloperpolar`, `getablopernot`, `getablopername`, `getabloperuppername`, `getabloperbyname`, `getablexprdepth`, `getablexprlength`, `getablexprnumatom`, `getablexprnumbinoper`, `getablexprnumocc`, `getablexprnum`, `getablexprmin`, `getablexprmax`, `getablexprsupport`, `unionablexprsupport`, `isablunaryoper`, `isablbinaryoper`, `isabloperinexpr`, `isablnameinexpr`, `isablequalexpr`, `isablsimilarexpr`, `isablnotexpr` | Partial: depth, length, atom count, binary-operator count, occurrence count, operand-by-index, operator containment, and atom containment. Operator-name/polarity queries, support sets, min/max callbacks, and structural predicates remain. |
| Transformations and formatting | `vhdlablname`, `vhdlablvector`, `mapablexpr`, `mapabloperexpr`, `mapablanyexpr`, `mapableveryexpr`, `substablexpr`, `substdupablexpr`, `polarablexpr`, `polardupablexpr`, `devdupablxorexpr`, `devablxorexpr`, `simpablexpr`, `simpdupablexpr`, `simpablctlexpr`, `normablctlexpr`, `flatablexpr`, `unflatablexpr`, `strablexpr`, `viewablexpr`, `viewablexprln`, `viewablexprfile`, `viewablexprfileln`, `viewablexprstr`, `viewablexprstrln` | Not ported. |

**Deprecation status:** `unknown` for these declarations. A source search found no ABL-local
`deprecated`/`obsolete` marker, which is not evidence that every declaration is current. The Rust
slice is source-derived and unit-tested, not yet Oracle-tested. Query behavior is defined in
`ablget.c:230-341, 523-529, 615-644`; recursive equality/name/operator predicates are in
`ablis.c:106-376`. The current Rust query tests cover metrics and recursive containment, not all
declarations in this family.

## Coriolis / Maelstrom

Coriolis is broader than the Hurricane database. Its source tree contains multiple separately built
EDA components and Python modules. The inventory must include the installed C/C++ headers and public
Python module registrations from every non-deprecated component, not only
`hurricane/src/isobar/PyHurricane.cpp`. Build/install manifests (`CMakeLists.txt` and the shared
`bootstrap/cmake_modules/FindBootstrap.cmake`) define the installed native surface; `PyMODINIT_FUNC`
registrations and their module method/type tables define the native Python surface. Source beneath
`deprecated/`, vendored third-party code, tests, examples, and documentation are not automatically
part of the public port scope.

The following native Python extension entrypoints were found outside `deprecated/` in the pinned
source checkout. This is a module-level index, not a declaration-by-declaration inventory:

| Python extension | Registration source | Rust status |
| --- | --- | --- |
| `Anabatic` | `anabatic/src/PyAnabatic.cpp` | missing |
| `Bora` | `bora/src/PyBora.cpp` | missing |
| `Constant` | `crlcore/src/pyCRL/PyConstant.cpp` | missing |
| `CRL` | `crlcore/src/pyCRL/PyCRL.cpp` | missing |
| `Etesian` | `etesian/src/PyEtesian.cpp` | missing |
| `Flute` | `flute/src/3.1/PyFlute.cpp` | missing |
| `Foehn` | `foehn/src/PyFoehn.cpp` | missing |
| `Analog` | `hurricane/src/analog/PyAnalog.cpp` | missing |
| `Cfg` | `hurricane/src/configuration/PyCfg.cpp` | missing |
| `Hurricane3` | `hurricane/src/configuration/PyHurricane3.cpp` | missing |
| `Hurricane` | `hurricane/src/isobar/PyHurricane.cpp` | partial (selected core types) |
| `Viewer` | `hurricane/src/viewer/PyViewer.cpp` | missing |
| `Katana` | `katana/src/PyKatana.cpp` | missing |
| `Seabreeze` | `Seabreeze/src/PySeabreeze.cpp` | missing |
| `Tramontana` | `tramontana/src/PyTramontana.cpp` | missing |
| `Tutorial` | `tutorial/src/PyTutorial.cpp` | auxiliary; scope to verify |
| `Unicorn` | `unicorn/src/PyUnicorn.cpp` | missing |

Maelstrom currently contains geometry/value types and a growing Hurricane database model. Those are
not evidence of complete Coriolis API coverage. In particular, the module-level index above still
needs its source-derived class/function/method declarations, installed-header expansion, and
per-declaration deprecation evidence before the overall Coriolis inventory is complete.

## Status vocabulary

- `missing`: no Rust surface exists.
- `scaffolded`: namespace and source API entry have been identified, but behavior is not ported.
- `partial`: only some declarations or behavior are represented.
- `implemented`: Rust behavior is implemented but not yet shown to match the pinned Oracle.
- `oracle-tested`: named behavior has a passing parity test against the pinned upstream build.

Deprecation evidence is tracked separately from port status. `deprecated` is used only when the
pinned upstream marks or documents the API as deprecated; `unknown` remains unknown until checked.
Rust tests that encode expected values are not Oracle parity tests unless they actually execute
against the pinned upstream implementation.
