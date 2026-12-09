# Alliance MBK inventory

Upstream: Alliance v5.1.1 `alliance/src/mbk/src/`. No deprecation annotations were found on the declarations listed below. `implemented` means Concord exposes the behavior in its Rust API; `partial` means only part of a declaration family is represented; `missing` means no Concord port exists yet.

## `mut.h` / `mbk_util.c`

| Upstream declaration (header line) | Source / behavior | Status |
| --- | --- | --- |
| `namealloc`, `namefind`, `nameindex` (`mut.h`) | `mbk_util.c:774-827`; canonical lowercase process-wide interning and lookup, plus separator/index name generation. Concord returns shared `Arc<str>` (`InternedName`) values; `namefind` checks the global pool without interning a miss, and `name_index` takes the separator explicitly. `intern_name` is the exact-spelling variant; `NameTable` is a scoped compatibility helper. | `implemented` (`mbk::util::{namealloc, namefind, name_index}`) |
| `vectorize`, `vectorradical`, `vectorindex` (`mut.h:273-275`) | `mbk_util.c:893-931`; MBK vector spelling is `radical index`, radical ends at the first literal space, and index parsing follows `atoi`'s numeric-prefix behavior. | `implemented` (`mbk::util`) |
| `naturalstrcmp` (`mut.h:277`) | `mbk_util.c:933-959`; compares first whitespace-delimited fields, then full-string byte length, then text. | `implemented` (`mbk::util::natural_cmp`) |
| `downstr`, `upstr`, `instr`, `concatname` (`mut.h:269-276`) | `mbk_util.c:829-891`, `962-968`; ASCII case conversion, byte-offset substring lookup in the final separator-delimited field, and separator-based concatenation through the scoped name table. | `implemented` (`mbk::util`) |
| Chain and typed-chain operations: `addchain`, `delchain`, `freechain`, `addptype`, `delptype`, `freeptype`, `getptype`, `append`, `reverse` (`mut.h:253-266`) | Head insertion, node-identity deletion, tail append, reversal, typed lookup/deletion, traversal and clearing. Concord provides owned `mbk::list::Chain<T>` and `TypedChain<T>`; node IDs model C node-pointer identity, and clones receive fresh IDs. | `implemented` (`mbk::list`) |
| Integer-list operations: `addnum`, `freenum` (`mut.h:242-244`) | `mbk_util.c`; head-prepending signed `long` values and returning nodes to Alliance's global pool. Concord exposes `mbk::list::NumberChain` as an owned `Chain<i64>` on LP64 targets; `add` and `clear` provide the insertion/free behavior without the global node pool. | `implemented` (`mbk::list::NumberChain`) |
| Hash table operations: `addht`, `gethtitem`, `addhtitem`, `sethtitem`, `delhtitem`, `viewht`, `delht` (`mut.h:282-289`) | `mbk_util.c`; pointer-keyed open-addressed table, reserved `EMPTYHT`/`DELETEHT` values, insertion/update/removal, view and destruction. Concord exposes owned `mbk::hash_table::HashTable<K>` with Rust `Hash`/`Eq`, `Option` for missing entries, checked reserved values, caller-formatted output and automatic destruction. | `implemented` (`mbk::hash_table`) |
| `mbkenv` format, mode, and scalar geometry settings | `mbk_util.c:mbkenv`; reads logical/physical format selectors, trace/debug/fast switches, scale/grid values, power widths, and per-layer track widths/spacings. | `partial` — `mbk::environment::{MbkFormatSettings, MbkRuntimeSettings}` preserve Alliance defaults, accepted selector strings, flag matching, trace-file codes, and `atoi` numeric-prefix behavior. Remaining environment variables, process-global state, and fatal exit behavior are not modeled. |
| `mbkenv` working/read-only library paths and catalog filename | `mbk_util.c:read_lib`, `mbk_util.c:mbkenv`; reads `MBK_WORK_LIB`, colon-separated `MBK_CATA_LIB`, and `MBK_CATAL_NAME`. | `partial` — `mbk::environment::MbkLibrarySettings` preserves defaults, path order, and empty/trailing catalog components; process-global initialization is replaced with owned settings. |
| Remaining environment, allocator, file/filter, process, catalog and banner declarations (`mut.h:234-240`, `290-362`) | Includes power/clock names and filters, `mbkalloc`, `mbkrealloc`, `mbkfree`, `mbkgetenv`, `mbkfopen`, process wait/ack helpers, catalog lookup and Alliance banner calls. | `missing` |

## `mlo.h` / `mlu.h`

| Upstream declaration family | Source / behavior | Status |
| --- | --- | --- |
| `lofig_list`, `losig_list`, `locon_list`, `loins_list`, `lotrs_list` (`mlo.h:84-160`) | Logical figure, instance, connector, signal, transistor, and passive records; C links these by pointers and stores global name/handle state. | `partial` — Concord models these records with owned data and scoped handles; C pointer fields/global registries are replaced, and signal `PRCN` data remains in the separate unported RCN layer. |
| `addlofig`, `addlomodel`, `addloins`, `addlotrs`, `addlocon`, `addlosig` (`mlo.h:277-283`) | Logical object creation and signal/connector association. | `partial` — figure, instance, connector, signal, transistor and passive creation are implemented; raw `addlomodel` pointer-cloning/global catalog behavior is not reproduced. |
| `dellofig`, `dellosig`, `delloins`, `dellotrs`, `dellocon` (`mlo.h:286-291`) | Logical object deletion and reference cleanup. | `partial` — figure deletion invalidates descendant handles, and individual signal, instance, transistor, passive and connector deletion are implemented; raw pointer side effects are replaced by owned cleanup. |
| `getlofig`, `getlomodel`, `getloins`, `getlocon`, `getlosig`, `getlotrs` (`mlo.h:292-297`) | Name/index-based lookup. | `partial` — figure, instance, connector, signal, transistor and passive lookup are implemented; the process-global model-list/catalog lookup semantics remain partial. |
| Logical user-list operations, signal/connector utilities and `mlu.h` model/figure helpers | C `USER` fields and associated operations are pointer-oriented and need explicit Concord handle semantics. | `partial` — safe typed user data, signal-chain construction and ordering utilities are present; arbitrary `void *` payloads and several hierarchy/file/diagnostic helpers remain missing. |

## Remaining MBK headers

| Header / declaration family | Status |
| --- | --- |
| Physical figure, instance, reference, connector, segment and via model (`mph.h`; implemented in `src/concord/mbk.rs`) | `partial` — core database-scoped CRUD, enum/code mappings and stale/foreign handle validation are present. Figure, instance, model, connector, reference, segment and via names are lowercased and interned through `mbk::util::namealloc` as in `addphfig`/`addphins`/`addphcon`/`addphref`/`addphseg`/`addphvia` (`mbk_ph.c`), so repeated names such as `VDD` share one allocation and lookups ignore ASCII case. Other `mph.h` declarations remain unported. |
| `rcn.h` RC network and parasitic operations | `missing` |
| `mpu.h` physical utility declarations | `missing` |
| `msl.h` signal/list utility declarations | `missing` |

## Semantic notes and next work

- `namealloc` uses a process-wide, case-sensitive intern table and returns shared `Arc<str>` storage, matching Alliance's single-allocation behavior for repeated names. `NameTable` remains a scoped helper for compatibility; it is not used by `namealloc`. `instr` returns an optional byte offset in place of its C pointer, and `concat_name` receives the configured separator explicitly instead of relying on Alliance's mutable global.
- `MbkFormatSettings`, `MbkRuntimeSettings`, and `MbkLibrarySettings` reproduce the format selectors, trace/debug/fast switches, scalar geometry settings, and library paths read by `mbkenv`. Unsupported format selectors return `MbkFormatError` instead of terminating the process; power/clock names, filters, other `mbkenv` globals, and process signal initialization remain unported.
- Concord represents C pointer identity with owned string equality and C null/`-1` lookup outcomes with `Option`. MBK chains own their payloads instead of using Alliance's node pool; `Chain::delete` requires a node ID, and typed-chain lookup/deletion select the first matching type from the head. `NumberChain` reuses `Chain<i64>`; `clear` retains per-list deque capacity rather than returning nodes to Alliance's process-wide pool. `HashTable<K>` uses Rust key hashing/equality (use pointer/ID keys to reproduce C pointer identity), rejects Alliance's reserved values with an error, and drops storage through normal ownership rather than an explicit `delht`.
- Logical object handles reject foreign/stale database IDs. Instances require signal-map count to match model connectors; positional mappings follow Alliance's connector-list prepend order (reverse of creation order).
- The logical slice still lacks raw C pointer/global-registry behavior, full model-catalog semantics, arbitrary pointer-valued `USER` fields, `viewlo` diagnostics, `unflattenlofig`, loader/writer helpers, and the separate RCN network APIs.
