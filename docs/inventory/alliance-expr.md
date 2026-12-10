# Alliance expression slice inventory

Source boundary: Alliance v5.1.1 `alliance/src/abl/src/abl.h:63-395`, installed by
`abl/src/Makefile.am:3`. Relevant behavior is implemented in `ablcreate.c`, `ablget.c`,
`ablis.c`, `ablmap.c`, `ablvhdl.c`, and `ablview.c`. Deprecation status is `unknown`: no
ABL-local deprecation marker was checked, and absence of a marker would not establish current status.

## ABL declaration status

| Declaration | Status | Rust representation / semantic note |
| --- | --- | --- |
| `ABL_OR`, `ABL_AND`, `ABL_XOR`, `ABL_NOT`, `ABL_NOR`, `ABL_NAND`, `ABL_NXOR`, `ABL_STABLE`, `ABL_AF`, `ABL_AG`, `ABL_AX`, `ABL_AU`, `ABL_EF`, `ABL_EG`, `ABL_EX`, `ABL_EU`, `ABL_MAX_OPERATOR` | implemented | `Operator` maps codes, arities, names, negation partners, and polarity. |
| `ABL_POLAR_NEGATIVE`, `ABL_POLAR_POSITIVE` | implemented | `Polarity` maps numeric codes. |
| `ABL_VIEW_INFIX`, `ABL_VIEW_PREFIX`, `ABL_VIEW_POSTFIX`, `ABL_VIEW_VHDL` | implemented | `ViewMode` maps codes; `Expression::to_view` formats all four modes. |
| `ABL_SUPPORT_CHAIN`, `ABL_SUPPORT_PTYPE` | implemented | `SupportType` maps codes; both modes return the same owned support vector. |
| `ablexpr` | implemented | `Expression` is an owned atom/operation AST rather than a linked chain. |
| `ABL_OPERATOR_NAME`, `ABL_OPERATOR_UPPER_NAME` | implemented | Values are available through `Operator::name` and `Operator::upper_name`; globals themselves are not reproduced. |
| `ABL_ATOM_NAME_ZERO`, `ABL_ATOM_NAME_ONE`, `ABL_ATOM_NAME_DC`, `ABL_ATOM_NAME_TRISTATE` | implemented | Special literal constructors return owned strings. |
| `ablenv`, `freeablexpr` | not applicable | Rust has no package initialization or manual deallocation entry point. |
| `createablatom`, `createablatomone`, `createablatomzero`, `createablatomdc`, `createablatomtristate` | implemented | `Expression::atom`, `zero`, `one`, `dont_care`, and `tristate`. |
| `createabloper`, `createablbinexpr`, `createablnotexpr`, `createablxorbinexpr`, `createablunaryexpr` | partial | `operation`, `binary`, `unary`, `logical_not`, and `xor_binary` cover useful expression construction; C's incomplete operator-node constructor is unnecessary in the validated AST. |
| `optimablbinexpr`, `optimablnotexpr`, `optimablxorbinexpr`, `optimablunaryexpr` | implemented | Optimized binary, unary, NOT, and XOR constructors are available. |
| `addablqexpr`, `addablhexpr` | partial | `append_operand` appends to the final operand, while `prepend_operand` inserts before the first; the process-global queue pointer from `addablqexpr` is not represented. |
| `dupablexpr`, `delablexpr` | implemented / not applicable | `duplicate` returns an owned deep copy; ordinary Rust ownership replaces explicit recursive freeing. |
| `delablexprnum` | implemented | `remove_operand` removes the zero-based operand and returns `None` for atoms or invalid positions. |
| `getabloperpolar`, `getablopernot`, `getablopername`, `getabloperuppername`, `getabloperbyname` | implemented | `Operator` methods provide equivalent typed lookups; invalid C codes/names map to `None`. |
| `getablexprdepth`, `getablexprlength`, `getablexprnumatom`, `getablexprnumbinoper`, `getablexprnumocc` | implemented | Expression metrics and occurrence queries are available. |
| `getablexprnum`, `getablexprmin`, `getablexprmax` | implemented | Indexed operand access returns `Option`; min/max selection uses a callback and keeps the first tie. |
| `getablexprsupport`, `unionablexprsupport` | implemented | Support names are unique in depth-first order; special literals are excluded and existing support prefixes are preserved. |
| `isablunaryoper`, `isablbinaryoper`, `isabloperinexpr`, `isablnameinexpr` | implemented | Typed operator classification and recursive containment predicates are available. |
| `isablequalexpr`, `isablsimilarexpr`, `isablnotexpr` | implemented | Structural equality, similarity, and complement predicates are available. |
| `vhdlablname`, `vhdlablvector` | implemented | `vhdl_name` converts identifiers and escapes reserved words; `vhdl_vector` parses a vector's leading signed decimal index. Rust uses owned strings and `Option` for absent/invalid vector data. |
| `mapablexpr`, `mapabloperexpr`, `mapablanyexpr`, `mapableveryexpr` | implemented | Direct operand mapping, map construction, any, and all preserve Alliance traversal/short-circuit behavior. |
| `substablexpr`, `substdupablexpr` | implemented | Infallible atom substitution returns an owned expression and preserves malformed operator arity as-is; no mutation or pointer identity is modeled. |
| `polarablexpr`, `polardupablexpr` | implemented | Polarity conversion is typed and reports malformed/unsupported operations. |
| `devdupablxorexpr`, `devablxorexpr` | implemented | XOR/NXOR expansion is available as an owned transformation. |
| `simpablexpr`, `simpdupablexpr` | implemented | Boolean simplification is implemented with typed arity errors. |
| `normablctlexpr` | implemented | `Expression::normalize_ctl` expands AX, EF, AF, AG, and AU into Alliance's existential/Boolean normal form and recursively normalizes retained operators; malformed unary/AU arity returns `ExpressionError`. |
| `simpablctlexpr` | partial | `Expression::simplify_ctl` applies repeated temporal collapse, `AG(EG(f))`, `EF(AF(f))`, matching-prefix `AU`, `AND(AG(f), AG(g))`, and `OR(EF(f), EF(g))`; additional source patterns remain unported. |
| `flatablexpr`, `unflatablexpr` | implemented | Flattening and right-associated unflattening are available as owned transformations. |
| `strablexpr` | not implemented | The ABL expression parser remains unported. |
| `viewablexpr`, `viewablexprln`, `viewablexprfile`, `viewablexprfileln`, `viewablexprstr`, `viewablexprstrln` | partial | `Expression::to_view` returns owned text with Alliance's 50-character wrapping; `to_view_line` models `viewablexprstrln` only (`ablview.c:423-464, 510-523`). `viewablexprfile`, `viewablexprfileln` and `viewablexprln` are not ported: their wrap counter resets to zero after each wrap, while the string path counts the inserted newline, so later wrap positions differ (`ablview.c:93-106, 115-140`). |

### Formatting semantics

Prefix/postfix/infix operator names are uppercase, matching `ablview.c`; the pre-existing
`to_infix` remains its earlier lowercase/comma-separated representation for compatibility. VHDL view
converts non-special atoms by value (C uses pointer identity for special literals), emits STABLE as
an attribute, and expresses NOR/NAND/NXOR as `NOT` of OR/AND/XOR. Name conversion follows the
ASCII transformation and reserved-word list in `ablvhdl.c`/`ablvhdl.h`; non-ASCII input behavior is
not Oracle-tested. Source-derived behavior is tested in `tests/concord_abl.rs`, not Oracle-tested in
this worktree.

## ABE declaration status

Source boundary: Alliance v5.1.1 `alliance/src/abe/src/abe.h:253-323`; the dictionary functions are
implemented in `beh_dict.c:141-333`. Deprecation status: unknown; no ABE-local deprecation marker was
audited.

| Declaration family | Status | Rust representation / semantic note |
| --- | --- | --- |
| `beh_initab`, `beh_addtab`, `beh_chktab`, `beh_fretab` | implemented | `BehaviorDictionary::new`, `add`, `check`, and `clear` provide owned dictionary operations; key and context comparison uses string value equality instead of C pointer identity. Fields 0-6 narrow to signed 16-bit values, field 7 stores a full signed 64-bit value, and missing/unsupported reads return zero. |
| `beh_addbeaux`, `beh_addbebux`, `beh_addbebus`, `beh_addbefig`, `beh_addbegen`, `beh_addbemsg`, `beh_addbeout`, `beh_addbepor`, `beh_addbereg`, `beh_addberin`, `beh_addbepgm`, `beh_addbiabl`, `beh_addbinode` | not implemented | Typed behavioral-design record construction remains unported. |
| `beh_delbeaux`, `beh_delbebux`, `beh_delbebus`, `beh_delbefig`, `beh_delbegen`, `beh_delbemsg`, `beh_delbeout`, `beh_delbepor`, `beh_delbereg`, `beh_delberin`, `beh_delbepgm`, `beh_delbiabl`, `beh_delbinode` | not implemented | Linked-list removal by name remains unported. |
| `beh_frebeaux`, `beh_frebebux`, `beh_frebebus`, `beh_frebefig`, `beh_frebegen`, `beh_frebemsg`, `beh_frebeout`, `beh_frebepor`, `beh_frebereg`, `beh_freberin`, `beh_frebepgm`, `beh_frebiabl`, `beh_frebinode` | not applicable | Rust ownership replaces manual frees; record families are not yet represented. |
| `beh_viewbefig`, `beh_viewbiabl`, `beh_viewbereg`, `beh_viewbebux`, `beh_viewbebus`, `beh_viewbeout`, `beh_viewbeaux`, `beh_viewbepor` | not implemented | Text and stdout views remain unported. |
| `beh_rmvbeaux`, `beh_rmvbebux`, `beh_rmvbebus`, `beh_rmvbefig`, `beh_rmvbegen`, `beh_rmvbemsg`, `beh_rmvbeout`, `beh_rmvbepor`, `beh_rmvbereg`, `beh_rmvberin`, `beh_rmvbepgm` | not implemented | Linked-list removal by name remains unported. |
| `beh_error`, `beh_message`, `beh_toolbug` | not implemented | C global diagnostic reporting remains unported. |

## AUT declaration status

Source boundary: Alliance v5.1.1 `alliance/src/aut/src/aut.h:263-450`; two-key hash table operations
are represented in the same Rust module as the single-key family. Deprecation status: unknown; no
AUT-local deprecation marker was audited.

| Declaration family | Status | Rust representation / semantic note |
| --- | --- | --- |
| `createauthtable`, `addauthelem`, `searchauthelem`, `delauthelem`, `resetauthtable`, `destroyauthtable` | partial | `HashTable` owns key/value elements with value equality and supports construction, add/update, lookup, deletion, reset, length, borrowed iteration for read-only views, and `Drop`; explicit stretch, formatted view, test, and statistics functions remain unported. |
| `createauth2table`, `addauth2elem`, `searchauth2elem`, `delauth2elem`, `resetauth2table`, `destroyauth2table` | partial | `HashTable2` owns key-pair entries with value equality and supports construction, add/update, lookup, deletion, reset, length, borrowed iteration for read-only views, and `Drop`; explicit stretch, formatted view, and test functions remain unported. |
| `allocauthelem`, `allocauthtable`, `allocauth2elem`, `allocauth2table`, `freeauthelem`, `freeauthtable`, `freeauth2elem`, `freeauth2table` | not implemented | Low-level table allocation APIs remain unported; table-owned Rust storage handles allocation for the implemented hash families. |
| `getauthsize`, `getauthkey`, `getauthindex`, `getauth2size`, `getauth2key`, `getauth2index`, `setauthfunc`, `setauth2func`, `checkauthkey`, `checkauth2key` | not implemented | Custom hash sizing/index callbacks and key validation remain unported. |
| `testauthtable`, `testauth2table`, `viewauthtable`, `viewauthelem`, `viewauth2table`, `viewauth2elem` | partial | Borrowed `iter` access is available for both owned table types; formatted display and explicit invariant checks remain unported. |
| `createautgraph`, `searchautgraphnode`, `searchautgrapharc`, `addautgraphnode`, `addautgrapharc`, `delautgraphnode`, `delautgrapharc`, `destroyautgraph`, `viewautgraph` | not implemented | Graph and callback-based view APIs remain unported. |
| `autalloc`, `autresize`, `autfree`, `autallocblock`, `autallocheap`, `autresizeblock`, `autfreeblock`, `autfreeheap` | not applicable | Rust's typed allocation and ownership replace the C raw-memory allocator facade. |
| `autenv`, `autexit`, `HEAD_AUTDEBUG`, `AUT_DEBUG_ON`, `AUT_HASH_PRIME_NUMBER`, `AUT_HASH_MAX_SCAN`, `AUT_HASH_STRETCH_FACTOR`, `autdebug`, `addautdebug`, `delautdebug`, `allocautdebug`, `freeautdebug`, `autbegin`, `autend` | not implemented | Initialization, process exit, mutable globals, and debug-stack behavior remain unported. |
| `autbasename` | implemented (`aut::aut_basename`) | Source-derived from `autenv.c:116-145` (glibc `basename` plus Alliance's dot-extension stripping); returns an owned `String`, and the C copy-and-free step is replaced by Rust ownership. Input is truncated at the first NUL like the C strings. Covered by `tests/concord_aut.rs`; not Oracle-tested. |
| `sortautcompare`, `sortautarray` | implemented (`aut::sort_aut_array`, `aut::sort_aut_array_by`) | Source-derived from `autsort.c:79-189`: the two-phase heap sort and its tie order are reproduced and returned as an owned `Vec<usize>` (descending), with the default comparison overflow-free instead of C subtraction and the callback a Rust closure. Input values are never modified; the C output array is replaced by the return value. Covered by `tests/concord_aut_sort.rs` (expected orders recorded from the upstream C); not Oracle-tested. |
| `autnamealloc` | implemented (`aut::aut_namealloc`) | Source-derived from `autname.c:84-130`: interns exact, case-sensitive spelling up to the first NUL and maps NULL to `None`. Equal spellings share a process-lifetime allocation from a separate process-wide AUT pool (`Mutex<HashSet>` behind a `OnceLock`, poison-tolerant), never shared with MBK's pool, as in C. The C fixed buffer limit and pointer cache are not reproduced. Covered by `tests/concord_aut_namealloc.rs`; not Oracle-tested. |

## BDD declaration status

Source boundary: Alliance v5.1.1 `alliance/src/bdd/src/bdd.h:51-169`; type aliases and structs at
`bdd.h:259-543`; public declarations at `bdd.h:576-1108`. Deprecation status is unknown; no BDD-local
deprecation marker was audited.

| Declaration family | Status | Rust representation / semantic note |
| --- | --- | --- |
| `BDD_OPER_RESTRICT` through `BDD_OPER_REL_PROD`, `BDD_OPER_MASK` | implemented | `Operation` represents all eleven exact operation codes and `MASK` reproduces the upstream mask literal; the upstream mask excludes the relational-product bit and is preserved as written. |
| `bddindex`, `BDD_INDEX_ZERO`, `BDD_INDEX_ONE`, `BDD_INDEX_MIN`, `BDD_MAX_INDEX` | implemented | `Index` is an owned `u16` newtype with the sentinel constants and terminal check. |
| `bddref`, `bddmark`, `bddflag`, `bddvar`, `bddshort`, `BDD_MAX_SHORT`, `BDD_MAX_VAR`, `BDD_MIN_VAR`, `BDD_MAX_REF` | implemented | Rust scalar aliases and constants preserve the header's 8-/16-bit widths and reserved variable sentinel. |
| `BDD_FLAG_NUM_MASK`, `BDD_MAX_FLAG`, `BDD_FUNC_RESET_HASH_OPER` | implemented | Numeric flag mask, maximum flag, and callback reset code are represented by typed scalar constants. |
| `BDD_HASH_NODE_EMPTY`, `BDD_HASH_NODE_DELETED` | implemented | `HashNodeSentinel` maps the reserved null/one pointer values to typed tags without exposing raw pointers. |
| `BDD_SUPPORT_CHAIN`, `BDD_SUPPORT_PTYPE`, `BDD_IN_MODE_FIRST` through `BDD_IN_MODE_IMPOSE`, `BDD_AUX_MODE_SINGLE`, `BDD_AUX_MODE_GLOBAL` | implemented | Typed `SupportType`, `InputMode`, and `AuxiliaryMode` values map the header codes and return `None` for unsupported codes. |
| `BDD_SYSTEM_REORDER_ON_MASK` through `BDD_SYSTEM_NO_WARNING_MASK` | implemented | `SystemFlag::mask` returns the corresponding independent bit values; mutable C system globals are not reproduced. |
| BDD structs, allocation info, node flags, and system macros | not implemented | Pointer-linked graph storage, callback data, and C macro state remain unported. |
| `bddenv`, all `allocbdd*`, `resizebdd*`, and `freebdd*` functions, `viewbddallocinfo` | not implemented | Global initialization, raw allocation, and manual deallocation remain unported. |
| Circuit and system APIs (`createbddcircuit` through `optimizebddcircuit`; `createbddsystem` through `viewbddsysteminfo`) | not implemented | Circuit construction, named I/O, variable/node creation, ABL conversions, statistics, and system lifecycle remain unported. |
| Block, user-function, variable, auxiliary-variable, node, list, reference, association, mark, flag, and check APIs | not implemented | Mutable BDD ownership, reference management, association lifecycle, and diagnostic checks remain unported. |
| Hash sizing/key/index callbacks, hash tables, hash nodes/operators, and view functions | not implemented | The C hash tables and callback interfaces remain unported. |
| BDD apply, support, substitution, quantification, relational product, implication, intersection, fraction, satisfying assignments, cofactor, reduction, and don't-care simplification functions | not implemented | BDD algorithms are not represented by the current typed metadata surface. |
| Heap, ABL conversion, garbage collection, variable reordering, explosion handling, circuit dump/restore, stable names, and global-log APIs | not implemented | Conversion, persistence, global mutable state, and dynamic reordering remain unported. |

## BHL declaration status

Source boundary: Alliance v5.1.1 `alliance/src/bhl/src/bhl.h:39-71`; name-list behavior is from
`beh_namelist.c:47-127` and `beh_unamlist.c:49-90`. No deprecation markers appear in the public
header; deprecation status is audited as none marked.

| Declaration family | Status | Rust representation / semantic note |
| --- | --- | --- |
| `BEH_STA_REPLACE_OUT` through `BEH_STA_REPLACE_REG` | implemented | Typed `ReplacementFlags` constants preserve all six independent bit values. |
| `beh_namelist`, `beh_unamlist` | implemented | `terminal_names` preserves traversal order and duplicates; `unique_terminal_names` deduplicates by string value while retaining first occurrence. Both omit `'0'`, `'1'`, and `'d'`; STABLE emits `name'delayed` before `name`. Malformed STABLE shapes return a typed error instead of relying on invalid C chain layout. |
| `beh_gettimeunit` (`bhl.h:64`, `beh_gettu.c:45-69`) | implemented | `bhl::time_unit(&BehFigure)` returns `fs`/`ps`/`ns`/`us`/`ms` for `TIME_FS`..`TIME_MS`. Upstream reports an unknown code with `beh_error(70, NULL)` (non-fatal) and returns `""`; Rust returns `TimeUnitError { code }`, whose text is not the `beh_error` line (see `beh::diagnostic::error_message(70, ..)`). Covered by `tests/concord_bhl_time_unit.rs`; not Oracle-tested. |
| `beh_chkbefig`, `beh_debug`, `beh_makbdd`, `beh_makgex`, `beh_makquad`, `beh_makderiv`, `beh_makvarlist`, `beh_freabl`, `beh_depend`, `beh_dly2sta`, `beh_sta2dly`, `beh_indexbdd` | not implemented | Figure validation, debugging, BDD/expression conversion, dependency and delay mutation require further work; see `alliance-abt.md` for the implemented ABT dependency and expression-release operations. |

## ABV declaration status

Source boundary: Alliance v5.1.1 `alliance/src/abv/src/abv.h:52-61`. The public header has no
deprecation markers; deprecation status is audited as none marked.

| Declaration family | Status | Rust representation / semantic note |
| --- | --- | --- |
| `ABV_TRACE_MASK`, `ABV_KEEP_AUX_MASK`, `ABV_SYNTH_MASK` | implemented | Typed `VhdlFlags` constants preserve the three independent option bits. |
| `vhdlloadbefig`, `vhdlsavebefig` | not implemented | VHDL file parsing/serialization and behavioral-figure mutation require figure ownership and parser/writer support not yet represented. |

## Other assigned packages

No declarations from `btr` have been audited yet; its status remains pending and will be recorded
here as that package is ported.

## VEX declaration status (audited family)

Source boundary: Alliance v5.1.1 `alliance/src/vex/src/vex.h:60-85, 93-165, 241-242, 250-379, 475, 595, 626, 630-631`,
with operator names in `vexenv.c:68-118`, type/scalar mappings in `vexget.c:124-256`, classification
tables in `vexis.c:68-223, 230-340, 349-435`, and standard-function lookup in
`vexget.c:1065-1085`. Integer width behavior is from `vexget.c:177-237`. Deprecation status:
unknown; no VEX-local deprecation marker was audited.

| Declaration | Status | Rust representation / semantic note |
| --- | --- | --- |
| `VEX_STD_TO_BIT` through `VEX_STD_UNSIGNED`, `VEX_MAX_STD_FUNC` | implemented | `StandardFunction` maps all 32 IDs and exact uppercase names. |
| `VEX_TYPE_SEVERITY` through `VEX_TYPE_ARRAY`, `VEX_MAX_TYPE` | implemented | `VhdlType` maps all 27 IDs/names, scalar element types, and Alliance vector/divisibility classifications. |
| `VEX_TYPE_NAME`, `getvextypescalar`, `isvextypedivisible`, `isvextypevector` | implemented | Typed `VhdlType` methods replace mutable globals and `-1` invalid-code results with `Option` conversion. |
| `VEX_STD_FUNC_NAME`, `VEX_STD_FUNC_UPPER_NAME`, `getvexstdfuncid` | implemented | `StandardFunction::name` and case-sensitive `from_name` provide static owned-free names and `Option` lookup. |
| `VEX_LITERAL_BY_ID`, `VEX_MAX_ID`, `getvexliteralid` | implemented | `LogicLiteral::from_id`, `id`, `from_char`, and `as_char` model lookup without mutable C globals. |
| `evalvexnotliteral`, `evalvexandliteral`, `evalvexorliteral`, `evalvexxorliteral` | partial | `LogicLiteral` evaluates all operations against Alliance's truth tables; these C output-parameter status codes are not duplicated. |
| `getvexintnumbit`, `getvexintervalnumbit` | implemented | `integer_bit_width` and `interval_bit_width` preserve Alliance's 32-bit magnitude cap and signed interval sizing; the Rust interval implementation safely handles `i64::MIN`. |
| `getvexvectorpos`, `getvexvectorindex`, `getvexvectormin`, `getvexvectormax` | implemented | `VectorRange` preserves declared ascending/descending bounds and maps indexes and storage positions, returning `None` outside the range. |
| `VEX_CONCAT` through `VEX_IMPLY`, `VEX_MAX_OPERATOR` | implemented | `Operator` preserves all 50 codes and exact uppercase names, with bidirectional code/name lookup. |
| `isvexunaryoper`, `isvexbinaryoper`, `isvexternaryoper`, `isvexpositiveoper`, `isvexnegativeoper` | implemented | `Operator` exposes typed unary/binary/variadic/array operand classes plus unary/non-unary/ternary markers and polarity; `is_non_unary` preserves the C binary predicate's truthiness for variadic and ARRAY markers. |
| `VEX_OPER_VERILOG_NAME`, `getvexoperverilogname` | implemented | `Operator::verilog_name` maps defined symbols and represents upstream null entries with `None`. |
| VHDL and Verilog view-language constants | implemented | `ViewLanguage` maps language codes `0` and `1`, with invalid values represented by `None`. |
| VEX node type, kind, and property masks/macros | implemented | `NodeFlags` preserves the packed 16-bit type word; typed kind and property methods update selected masks without losing unrelated bits. Reserved embedded VHDL type codes remain representable as raw codes and decode to `None`. |
| Remaining VEX expression construction, query, transform, node mutation, and view APIs | not implemented | Allocation and mutation require a complete VEX expression-node model; traversal and view APIs depend on those nodes. |

## CTL normalization semantics

`normablctlexpr` rewrites AX as NOT EX NOT(f), EF as EU(1, f), AF as NOT EG NOT(f), and AG as
NOT EU(1, NOT(f)). AU is expanded as NOT EU(NOT(g), AND(NOT(f), NOT(g))) AND NOT EG NOT(g).
Unchanged operators retain their structure after recursive operand normalization. The implementation
is tested against these source-derived formulas in `tests/concord_abl.rs`; no Oracle comparison was
available.
