# Alliance MBK inventory

Upstream: Alliance v5.1.1 `alliance/src/mbk/src/`. No deprecation annotations were found on the declarations listed below. `implemented` means Concord exposes the behavior in its Rust API; `partial` means only part of a declaration family is represented; `missing` means no Concord port exists yet.

## `mut.h` / `mbk_util.c`

| Upstream declaration (header line) | Source / behavior | Status |
| --- | --- | --- |
| `namealloc`, `namefind` (`mut.h:267-268`) | `mbk_util.c:774-827`; canonical lowercase interning and lookup. Concord returns owned strings, so pointer identity is represented by string equality; `NameTable` is scoped instead of process-global. | `implemented` (`mbk::util::NameTable`) |
| `vectorize`, `vectorradical`, `vectorindex` (`mut.h:273-275`) | `mbk_util.c:893-931`; MBK vector spelling is `radical index`, radical ends at the first literal space, and index parsing follows `atoi`'s numeric-prefix behavior. | `implemented` (`mbk::util`) |
| `naturalstrcmp` (`mut.h:277`) | `mbk_util.c:933-959`; compares first whitespace-delimited fields, then full-string byte length, then text. | `implemented` (`mbk::util::natural_cmp`) |
| `downstr`, `upstr`, `instr`, `concatname` (`mut.h:269-276`) | `mbk_util.c:829-891`, `962-968`; case conversion, separator-aware substring search, and separator-based concatenation. | `missing` |
| Chain and typed-chain operations: `addchain`, `delchain`, `freechain`, `addptype`, `delptype`, `freeptype`, `getptype`, `append`, `reverse` (`mut.h:253-266`) | Linked-list allocation, insertion/deletion, and traversal. | `missing` |
| Integer-list operations: `addnum`, `freenum` (`mut.h:242-244`) | Integer linked-list management. | `missing` |
| Hash table operations: `addht`, `gethtitem`, `addhtitem`, `sethtitem`, `delhtitem`, `viewht`, `delht` (`mut.h:282-289`) | Mutable C hash table, including C sentinel return values. | `missing` |
| Environment, allocator, file/filter, process, catalog and banner declarations (`mut.h:234-240`, `290-362`) | Includes `mbkenv`, `mbkalloc`, `mbkrealloc`, `mbkfree`, `mbkgetenv`, `mbkfopen`, process wait/ack helpers, catalog lookup and Alliance banner calls. | `missing` |

## `mlo.h` / `mlu.h`

| Upstream declaration family | Source / behavior | Status |
| --- | --- | --- |
| `lofig_list`, `loins_list`, `locon_list`, `losig_list`, `lotrs_list` (`mlo.h:84-160`) | Logical figure, instance, connector, signal, and transistor records; C links these by pointers and stores global name/handle state. | `missing` |
| `addlofig`, `addlomodel`, `addloins`, `addlotrs`, `addlocon`, `addlosig` (`mlo.h:277-283`) | Logical object creation and signal/connector association. | `missing` |
| `dellofig`, `dellosig`, `delloins`, `dellotrs`, `dellocon` (`mlo.h:286-291`) | Logical object deletion and reference cleanup. | `missing` |
| `getlofig`, `getlomodel`, `getloins`, `getlocon`, `getlosig`, `getlotrs` (`mlo.h:292-297`) | Name/index-based lookup. | `missing` |
| Logical user-list operations, signal/connector utilities and `mlu.h` model/figure helpers | C `USER` fields and associated operations are pointer-oriented and need explicit Concord handle semantics. | `missing` |

## Remaining MBK headers

| Header / declaration family | Status |
| --- | --- |
| Physical figure, instance, reference, connector, segment and via model (`mph.h`; implemented in `src/concord/mbk.rs`) | `partial` — core database-scoped CRUD, enum/code mappings and stale/foreign handle validation are present; other `mph.h` declarations remain unported. |
| `rcn.h` RC network and parasitic operations | `missing` |
| `mpu.h` physical utility declarations | `missing` |
| `msl.h` signal/list utility declarations | `missing` |

## Semantic notes and next work

- Name interning is explicitly scoped per Concord `NameTable`; normalized ASCII case behavior preserves Alliance's case-insensitive name equality for ordinary MBK identifiers without introducing global mutable state.
- Concord represents C pointer identity with owned string equality and C null/`-1` lookup outcomes with `Option`.
- The next logical-model increment should establish a database-scoped `lofig`/`losig`/`locon`/`loins` core and handles before adding transistor/user-list and `mlu.h` utilities.
