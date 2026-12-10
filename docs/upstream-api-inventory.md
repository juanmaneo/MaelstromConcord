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

**Port state:** every package namespace is scaffolded. Selected declaration-level Rust slices now
exist in `abe`, `abl`, `abt`, `abv`, `aut`, `bdd`, `beh`, `bhl`, `btr`, `bvl`, `ctl`, `druc`, `elp`,
`ftl`, `fsm`, `genpat`, `mbk`, `pat`, `rds`, `rtn`, `scl`, and `vex`; these remain partial ports rather
than package-wide parity. BEH includes owned behavior records, list operations, attribute/VHDL helpers,
diagnostics and CST sorted sets; ABT includes expression freeing, dependency collection and auxiliary
removal, while BDD/GEX construction still needs circuit and node ownership. MBK now includes the owned
logical netlist model, transistor/passive records, aliases, renaming, flattening, and partial RCN
parasitic networks; file I/O remains unported. `fks`, `ctp`, and `rtd` have per-package inventories documenting why their installed
APIs remain unported. The other package namespaces currently record their exported header surface only.
Per-slice details are tracked in
[`docs/inventory/`](inventory/). A header being installed does not establish that every contained
declaration is non-deprecated. Deprecation status must be assessed per API from upstream
source/documentation; an absent deprecation marker is not evidence that an API is current.

### ABE behavior-dictionary declaration inventory (selected family)

Source boundary: `target/alliance-v5.1.1/alliance/src/abe/src/Makefile.am:2-6` installs `abe.h`.
The record layout is declared in `abe.h:55-74`, and the dictionary functions are declared at
`abe.h:316-319`. Their implementation is in `beh_dict.c:44-48, 141-347`.

| Upstream declarations | Rust status |
| --- | --- |
| `beh_initab`, `beh_addtab`, `beh_chktab`, `beh_fretab` | Partial: `BehaviorDictionary` initializes zero-valued records, writes/reads seven `short` fields and one `long` field by key/context, returns zero for misses or invalid fields, and clears owned state. |

**Semantic note:** Alliance identifies key/context `char *` values by pointer identity; Rust uses owned string-value equality. The C implementation’s fixed 97-bucket pointer hash and pooled allocator are intentionally not reproduced. Rust `clear()` and `Drop` manage ownership instead of exposing `beh_fretab`’s allocator details. C conversion of out-of-range `long` values into `short` fields is implementation-defined; Rust narrows with `as i16`. Deprecation status is `unknown`; no ABE-local deprecation evidence was checked. This slice is source-derived and unit-tested, not yet Oracle-tested.

### VEX nine-state literal declaration inventory (selected family)

Source boundary: `target/alliance-v5.1.1/alliance/src/vex/src/Makefile.am:1-12` builds the
`vexget.c` and `vexeval.c` sources and installs `vex.h`. Literal IDs are declared in `vex.h:387-396`,
the ID-to-character order is in `vexenv.c:173-176`, and the public lookup/evaluation declarations are
in `vex.h:630, 649-652`. Lookup behavior is in `vexget.c:943-963`; truth tables and evaluators are in
`vexeval.c:69-123, 193-303`.

| Upstream declarations | Rust status |
| --- | --- |
| `VEX_*_ID`, `VEX_MAX_ID`, `getvexliteralid`, `evalvexnotliteral`, `evalvexandliteral`, `evalvexorliteral`, `evalvexxorliteral` and selected metadata families | Partial: `LogicLiteral` maps all nine IDs and exact lowercase characters and implements the four truth-table operations; `VectorRange`, width helpers, standard functions, operator/VHDL metadata, and packed node flags are also ported. Other VEX declarations remain unported. |

The Rust enum rules out invalid evaluation operands; `from_char`/`from_id` return `None` for invalid inputs. This replaces the C functions’ `-1` result and output-pointer contract without unsafe code. All nine unary outputs and all 243 binary outputs are covered by unit tests transcribed from the pinned source tables. Deprecation status is `unknown`; no VEX-local deprecation evidence was found, which is not evidence that the declarations are current. This slice is source-derived and unit-tested, not yet Oracle-tested.

### ABL declaration inventory (first slice)

Source boundary: `target/alliance-v5.1.1/alliance/src/abl/src/Makefile.am:3` installs `abl.h`.
The public declaration list is `target/alliance-v5.1.1/alliance/src/abl/src/abl.h:63-395`;
operator arities are defined in `ablis.c:64-81`, and constructor/special-literal behavior is in
`ablcreate.c:76-280` and `ablenv.c:69-105`.

| Header declaration family | Upstream names | Rust status |
| --- | --- | --- |
| Operator codes and count | `ABL_OR`, `ABL_AND`, `ABL_XOR`, `ABL_NOT`, `ABL_NOR`, `ABL_NAND`, `ABL_NXOR`, `ABL_STABLE`, `ABL_AF`, `ABL_AG`, `ABL_AX`, `ABL_AU`, `ABL_EF`, `ABL_EG`, `ABL_EX`, `ABL_EU`, `ABL_MAX_OPERATOR` | `Operator` maps codes and fixed arities. |
| Modes | `ABL_POLAR_NEGATIVE`, `ABL_POLAR_POSITIVE`; `ABL_VIEW_INFIX`, `ABL_VIEW_PREFIX`, `ABL_VIEW_POSTFIX`, `ABL_VIEW_VHDL`; `ABL_SUPPORT_CHAIN`, `ABL_SUPPORT_PTYPE` | `Polarity`, `ViewMode`, and `SupportType` map codes; `Operator::polarity` maps each operator's polarity. |
| Representation and globals | `ablexpr` (`chain_list` alias); `ABL_OPERATOR_NAME`, `ABL_OPERATOR_UPPER_NAME`, `ABL_ATOM_NAME_ZERO`, `ABL_ATOM_NAME_ONE`, `ABL_ATOM_NAME_DC`, `ABL_ATOM_NAME_TRISTATE` | Expression AST, four special literal constructors, and operator-name values via `Operator` methods are present; C global arrays and chain macros are not. |
| Construction and lifecycle | `ablenv`, `freeablexpr`, `createablatom`, `createablatomone`, `createablatomzero`, `createablatomdc`, `createablatomtristate`, `createabloper`, `createablbinexpr`, `createablnotexpr`, `createablxorbinexpr`, `createablunaryexpr`, `optimablbinexpr`, `optimablnotexpr`, `optimablxorbinexpr`, `optimablunaryexpr`, `addablqexpr`, `addablhexpr`, `dupablexpr`, `delablexpr`, `delablexprnum` | Atom, fixed-arity unary/binary construction, boolean literal NOT, and optimized binary/unary/NOT/XOR construction are implemented; explicit ownership/lifecycle and queue/head mutation are not. |
| Queries and support | `getabloperpolar`, `getablopernot`, `getablopername`, `getabloperuppername`, `getabloperbyname`, `getablexprdepth`, `getablexprlength`, `getablexprnumatom`, `getablexprnumbinoper`, `getablexprnumocc`, `getablexprnum`, `getablexprmin`, `getablexprmax`, `getablexprsupport`, `unionablexprsupport`, `isablunaryoper`, `isablbinaryoper`, `isabloperinexpr`, `isablnameinexpr`, `isablequalexpr`, `isablsimilarexpr`, `isablnotexpr` | Partial: depth, length, atom count, binary-operator count, occurrence count, operand-by-index, min/max direct-operand selection by callback, support extraction and union, operator containment, atom containment, operator name/uppercase-name lookup, NOT mapping, operator polarity and unary/binary classification, and equality/similarity/NOT expression predicates; the operator tables and representative predicates are manually Oracle-confirmed. |
| Transformations and formatting | `vhdlablname`, `vhdlablvector`, `mapablexpr`, `mapabloperexpr`, `mapablanyexpr`, `mapableveryexpr`, `substablexpr`, `substdupablexpr`, `polarablexpr`, `polardupablexpr`, `devdupablxorexpr`, `devablxorexpr`, `simpablexpr`, `simpdupablexpr`, `simpablctlexpr`, `normablctlexpr`, `flatablexpr`, `unflatablexpr`, `strablexpr`, `viewablexpr`, `viewablexprln`, `viewablexprfile`, `viewablexprfileln`, `viewablexprstr`, `viewablexprstrln` | Partial: direct-operand mapping and predicates, substitution, flattening, polarity, simplification, XOR development, CTL normalization/simplification, unflattening, VHDL identifier/vector naming, and prefix/postfix/infix/VHDL views (with `to_view_line` for `viewablexprstrln` only; file/stdout views wrap differently and are not ported) are implemented. Other declarations and C global/process behavior remain unported. |

**Deprecation status:** `unknown` for these declarations. A source search found no ABL-local
`deprecated`/`obsolete` marker, which is not evidence that every declaration is current. Alliance's
`getablopername` returns interned lowercase names, while `getabloperuppername` preserves uppercase;
`namealloc` also makes lookup case-insensitive for these ASCII names. Operator names and NOT mappings
are implemented in `ablenv.c:71-118` and `ablget.c:73-225`. C probes compiled against `libAbl` in
the rebuilt Oracle image confirmed all 16 name pairs, NOT codes, operator polarities, and unary/binary
classifications. `isablbinaryoper` returns 2 for AU/EU and 1 for the other binary operators; Rust's
`is_binary` intentionally models the predicate as `bool`, while `arity` retains the operand count. A
second probe confirmed representative structural-predicate cases: root-atom similarity, operation
equality, differing operands under a matching operator, atom/NOT symmetry, and matching versus
mismatching OR/NOR operands. A min/max probe confirmed callback-based selection, first-child tie
behavior, and no result for an atom. A support probe confirmed that both C support modes return
unique atom names in depth-first operand order, exclude all four special literals, and preserve the
existing support prefix when adding new names. Rust represents both C support modes with the same
owned `Vec<String>` because their observable contents and order match. An XOR-construction probe
confirmed the `createablxorbinexpr` expansions for XOR, NXOR, and boolean literals in
`ablcreate.c:226-258`; the Rust constructor preserves that tree shape and rejects other operators.
An optimization probe confirmed positive OR flattening, preservation of nested NOR and AU nodes,
NOT-of-NOT removal, NOR-to-OR inversion, and literal folding in `optimablbinexpr` and related
functions (`abloptim.c:83-267`). An ABL mapping probe confirmed that callbacks visit direct
operands in source order, any/all stop at the first decisive result, and atoms yield false/true for
any/all without callback calls. `mapabloperexpr` prepends each mapped child, reversing their order in
the resulting operator (`ablmap.c:83-152`); the Rust methods preserve this observable behavior. Other
ABL behavior remains source-derived and is not yet Oracle-tested. Query behavior is defined in
`ablget.c:230-487, 523-644`; recursive equality/name/operator predicates are in `ablis.c:106-376`.
The current Rust query tests cover
metrics and recursive containment, not all declarations in this family.

### AUT hash-table declaration inventory (selected family)

Source boundary: `target/alliance-v5.1.1/alliance/src/aut/src/Makefile.am:3` installs `aut.h`.
The single-key hash-table declarations are in `aut.h:358-380`; their implementation is in
`authash.c:250-520`.

| Upstream declarations | Rust status |
| --- | --- |
| `authelem`, `authtable`, `createauthtable`, `stretchauthtable`, `destroyauthtable`, `resetauthtable`, `viewauthtable`, `viewauthelem`, `addauthelem`, `searchauthelem`, `delauthelem` and two-key table operations | Partial: `HashElement`, `HashTable`, and `TwoKeyHashTable` support add, lookup, delete, reset, and length queries. Custom hash callbacks, explicit table stretching/destruction, views, and full C allocator behavior remain unported. |

**Semantic note:** Alliance compares `char *` keys by pointer identity in `authash.c`; its clients
typically use interned names. Rust `HashTable` uses owned string-value equality. This deliberately gives
ordinary Rust callers stable key semantics but is not bit-for-bit equivalent for distinct C pointers
containing equal text. Deprecation status is `unknown`; no AUT-local deprecation evidence was checked.
This slice is source-derived and unit-tested, not yet Oracle-tested.

### GenPAT time-unit declaration inventory (selected family)

Source boundary: `target/alliance-v5.1.1/alliance/src/genpat/src/Makefile.am:1-8` installs `genpat.h`
and builds `SETTUNIT.c`; the related `pat.h` is installed by `pat/src/Makefile.am:3`. Unit codes and
factor globals are declared in `pat/src/pat.h:47-68`, while `d_SETTUNIT` is declared in
`genpat/src/genpat.h:72` and implemented in `genpat/src/SETTUNIT.c:47-119`.

| Upstream declarations | Rust status |
| --- | --- |
| `PAT_TU__VU`, `PAT_TU__FS`, `PAT_TU__PS`, `PAT_TU__NS`, `PAT_TU__US`, `PAT_TU__MS`, `PAT_CNV_FS`, `PAT_CNV_PS`, `PAT_CNV_NS`, `PAT_CNV_US`, `PAT_CNV_MS`, `d_SETTUNIT` | Partial: `TimeUnit` maps the six codes and seven accepted spellings (`""` and `"vu"` both select virtual units); `TimeUnitFactors` exposes the five source-defined `f32` values for each selected unit. Process-global updates, MBK environment setup, and current-pattern mutation are not modeled. |

The factors are kept in the order of the `PAT_CNV_FS` through `PAT_CNV_MS` globals. Their conversion direction is not established by the inspected consumer code, so this inventory makes no directional claim. Invalid names/codes return `None` in Rust rather than invoking Alliance’s error handler. Deprecation status is `unknown`; no deprecation evidence was found in the `pat` or `genpat` source trees, which does not establish that the API is current. This slice is source-derived and unit-tested, not yet Oracle-tested.

### PAT event-list declaration inventory (selected family)

Source boundary: `target/alliance-v5.1.1/alliance/src/pat/src/Makefile.am:1-14` installs `pat.h`.
The `paevt` record is declared in `pat.h:161-168`, and `pat_addpaevt`/`pat_frepaevt` are declared at
`pat.h:182-200`. Their implementations are in `pat_addpaevt.c:37-59` and `pat_frepaevt.c:37-59`.

| Upstream declarations | Rust status |
| --- | --- |
| `paevt`, `pat_addpaevt`, `pat_frepaevt` | Partial: `PatternEvent` stores the index and user/simulated byte values; `EventList::add` prepends without deduplicating and initializes simulated value from user value. `clear` and normal Rust drop replace explicit C freeing. |

The C constructor does not validate indices against a sequence or buffer. Rust keeps the C `unsigned short` domain as `u16` and stores `char` values as bytes. The `'*'` wildcard interpretation occurs in a driver consumer; the constructor itself stores it as-is. High-bit `char` signedness behavior is not yet Oracle-tested. Deprecation status is `unknown`; no PAT-local deprecation evidence was found, which does not establish that the declarations are current. This slice is source-derived and unit-tested, not yet Oracle-tested.

## Coriolis / Maelstrom

Coriolis is broader than the Hurricane database. There is no single authoritative install manifest in
v2.5.4: `bootstrap/build.conf:14-42` describes the legacy `ccb.py --project=coriolis` component
profile, while `builder.py:122-144` selects source directories for the Poetry/wheel build. These
profiles differ (for example, legacy includes Tramontana while the wheel profile includes Equinox and
Solstice), and `pyproject.toml` is a source packaging list, not proof that native extensions are
built. No realized `install_manifest.txt` exists in the checkout. Therefore this inventory describes
source-declared candidates and must not claim one universal installed set.

For a profile-specific native inventory, component `CMakeLists.txt` install lists and the macros in
`bootstrap/cmake_modules/FindBootstrap.cmake:412-475` must be expanded, including `includes`,
`mocIncludes`, `pyIncludes`, and generated Python-module targets. Python bindings must be traced from
active `pyCpps` source lists through module, type, method, get/set, and slot registration—not merely
by scanning filenames. Source in `deprecated/`, vendored code, tests, examples, and tutorials is not
automatically in scope.

The following native Python extension candidates have active component CMake declarations. They are
not a claim that each build profile includes them:

| Extension candidate | CMake source declaration | Rust status |
| --- | --- | --- |
| `Anabatic` | `anabatic/src/CMakeLists.txt:101` | missing |
| `Bora` | `bora/src/CMakeLists.txt:111` | missing |
| `Constant`, `CRL` | `crlcore/src/pyCRL/CMakeLists.txt:40-65, 103-117` | partial (registered constants and `CellGauge`, `RoutingLayerGauge`, and `RoutingGauge` APIs) |
| `Etesian` | `etesian/src/CMakeLists.txt:38-70` | missing |
| `Flute` | `flute/src/3.1/CMakeLists.txt:30-41` | partial (Rust routing-tree core: LUT, low/medium degree, local refinement, and high-degree MR through accuracy 6; native Python extension surface and high-degree accuracy >6 remain unported) |
| `Foehn` | `foehn/src/CMakeLists.txt:18-54` | partial (DAG extension metadata, labeled DAG registry, and standalone typed-handle DAG propagation) |
| `Analog` | `hurricane/src/analog/CMakeLists.txt:170` | missing |
| `Cfg`, `Hurricane3` | `hurricane/src/configuration/CMakeLists.txt:61-105` | missing |
| `Hurricane` | `hurricane/src/isobar/CMakeLists.txt:11-88, 175-181` | partial (database, technology, BasicLayer metadata, components, segments, pads, plugs, and net queries) |
| `Viewer` | `hurricane/src/viewer/CMakeLists.txt:160` | missing |
| `Katana` | `katana/src/CMakeLists.txt:86-121` | missing |
| `Seabreeze` | `Seabreeze/src/CMakeLists.txt:61` | missing |
| `Tramontana` | `tramontana/src/CMakeLists.txt:66` | missing |
| `Unicorn` | `unicorn/src/CMakeLists.txt:91` | missing |
| Optional `coloquinte_pybind` | `coloquinte/CMakeLists.txt:6-8, 58-61` | missing |

The Hurricane database slice now models database-scoped handles and selected `DataBase`, `Technology`,
`BasicLayer`, `Component`, `Segment`, `Horizontal`, `Vertical`, `Pad`, `Plug`, and `Net` behavior. Its
technology slice also ports `Technology::addLayerAlias` for basic-layer names, with alias-aware
`get_basic_layer` lookup. It still lacks Hook/Occurrence/Path and the complete Layer hierarchy;
RoutingPad and Pin are not ported.
The CRL gauge slice covers CellGauge, RoutingLayerGauge, RoutingGauge and their checked track arithmetic,
while registries, JSON, Technology/via resolution and Python bindings remain unported. These ports have
source-derived integration tests but no Oracle parity tests yet; per-declaration details are in
[`docs/inventory/coriolis-hurricane.md`](inventory/coriolis-hurricane.md) and
[`docs/inventory/coriolis-crl.md`](inventory/coriolis-crl.md).

Header-install candidates are declared in component CMake files for Hurricane
core/utilities/configuration/viewer/analog
(`hurricane/src/{hurricane,utilities,configuration,viewer,analog}/CMakeLists.txt`), CRL
(`crlcore/src/{ccore,LibraryManager,pyCRL}/CMakeLists.txt`), LEF/DEF (`lefdef/src/lef`), Flute,
Anabatic, Etesian, Katana, Tramontana, Bora, Unicorn, Equinox, Solstice, Foehn, and Seabreeze. Each
component's `includes`/`mocIncludes`/`pyIncludes` values still need expansion into an exact
installed-header list.

The candidate extension list is not a declaration-level API inventory. In particular, exported
class/method declarations, native installed headers, profile membership, and per-declaration
deprecation evidence remain to be enumerated. The active native sources contain no global
deprecation annotation; unmarked declarations remain `unknown`. `hurricane/src/viewer/obsoletes/`
and unregistered `crlcore/src/pyCRL/PyIspd05.cpp` are not active API sources. `RoutingPad.setPosition`
has a `THIS_IS_DEPRECATED` guard in `hurricane/src/isobar/PyRoutingPad.cpp:186`; because the macro
is not defined in-tree, its active status is conditional/unknown.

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
