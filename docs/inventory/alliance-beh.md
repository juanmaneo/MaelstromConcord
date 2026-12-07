# Alliance BEH inventory

Upstream: Alliance v5.1.1 `alliance/src/beh/src/` (`target/alliance-v5.1.1/alliance/src/beh/src`). The installed headers are `beh.h` and `cst.h`, selected by `include_HEADERS` in the package `Makefile.am`. No deprecation markers were found in either header, in the package C sources, or in the package-local documentation; no BEH declaration is reported as deprecated, so every declaration was assessed. The `abt` package builds on this model and is inventoried in `alliance-abt.md`.

Rust modules: `concord::beh` (model: `BehList`, records, `BehFigure`, `BehLibrary`, constants), `concord::beh::attribute` (STABLE/DELAYED rewriting), `concord::beh::vhdl` (VHDL names), `concord::beh::diagnostic` (message texts) and `concord::beh::cst` (CST sorted sets).

Model conventions:

- A C chain of `struct bexxx` records (head pointer plus `NEXT`) is a `BehList<T>`; index 0 is the head. Expressions are `Option<concord::abl::Expression>` (`None` is a `NULL` chain). BDD pointers (`struct node *`) are opaque `bdd::Index` handles and are never dereferenced or freed by BEH.
- Name fields are interned by the record constructors with the same lowercase rule as `namealloc`; name lookups compare the exact string.
- Process-global state is replaced by owned values: `BEH_HEADFIG`, `BEH_TIMEUNIT` and `BEH_TIMESTEP` live in `BehLibrary`; the keyword and translation dictionaries of `beh_vhdlname` live in `VhdlNames`.
- Record destruction is Rust `Drop`; there is no allocator, no `NEXT` pointer and no `USER` back door.

## beh.h constants and globals

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `BEH_GENERIC`, `BEH_STABLE` (`beh.h:43-44`) | Generic ptype code and STABLE description flag. | `implemented` — `GENERIC`, `STABLE`. |
| `BEH_NODE_*` (`beh.h:46-51`) | Figure node-type bits. | `implemented` — `NODE_BDD`, `NODE_GEX`, `NODE_VARLIST`, `NODE_DERIVATE`, `NODE_USER`, `NODE_QUAD`. |
| `BEH_CHK_DRIVERS`, `BEH_CHK_EMPTY` (`beh.h:53-54`) | Check-mode bits. | `implemented` — `CHECK_DRIVERS`, `CHECK_EMPTY`. |
| `BEH_ARC_VHDL`, `BEH_ARC_C`, `BEH_FIG_DEPEND`, `BEH_FIG_ZERODELAY` (`beh.h:56-59`) | Figure flag bits. | `implemented` — `ARCHITECTURE_VHDL`, `ARCHITECTURE_C`, `FIGURE_DEPEND`, `FIGURE_ZERODELAY`. |
| `BEH_CND_*` (`beh.h:61-63`) | Condition-precedence values. | `implemented` — `CONDITION_UNKNOWN`, `CONDITION_PRECEDE`, `CONDITION_NOPRECEDE`. |
| `BEH_ASG_INERTIAL`, `BEH_ASG_TRANSPORT` (`beh.h:65-66`) | Assignment flags; a new driver or signal is inertial. | `implemented` — `ASSIGN_INERTIAL`, `ASSIGN_TRANSPORT`. |
| `BEH_FIG__TIMEUNIT`, `BEH_TU__FS` ... `BEH_TU__MS` (`beh.h:68-73`) | Time-unit mask and values. | `implemented` — `FIGURE_TIMEUNIT_MASK`, `TIME_FS`, `TIME_PS`, `TIME_NS`, `TIME_US`, `TIME_MS`. |
| `BEH_TIMEUNIT`, `BEH_TIMESTEP` (`beh.h:81-82`) | Process-global default time unit and step. | `implemented` — `BehLibrary::time_unit` / `time_step`, copied into figures by `BehLibrary::add_figure`. |
| `BEH_LINNUM` (`beh.h:79`) | Process-global line counter of the parsers. | `skipped` — parser state; file I/O is out of scope. |
| `beh_getvers` (`beh_getvers.c`, not declared in `beh.h`) | Returns the version string `v111`. | `implemented` — `VERSION`. |
| `beh_getgenval` (`beh_getgenva.c`, not declared in `beh.h`) | Reads a generic's value from the figure's `BEGEN` list. | `implemented` — `BehFigure::generic_value`. |

## beh.h records

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `struct befig` (`beh.h:109`) | Behavioral figure with lists of registers, messages, inputs, outputs, buses, auxiliaries, delayed signals, BUX, ports and generics, plus flags and time data. | `implemented` — `BehFigure` (`registers`, `messages`, `inputs`, `outputs`, `buses`, `auxiliaries`, `delayed`, `bux`, `ports`, `generics`, `error_flag`, `description_type`, `flags`, `time_unit`, `time_step`). `NEXT` is the position in `BehLibrary::figures`; `CIRCUI` (BDD circuit pointer) and `USER` (ptype list) are `skipped`. |
| `struct bereg`, `struct bebus`, `struct bebux` (`beh.h:133,164,185`) | Registers and buses with an ABL driver list and a BDD driver list. | `implemented` — `BehRegister`, `BehBus` and the alias `BehBux`, with `drivers` and `node_drivers`. |
| `struct bemsg` (`beh.h:142`) | Assertion with label, text, level, ABL and BDD condition. | `implemented` — `BehMessage`. |
| `struct beout`, `struct beaux` (`beh.h:153,174`) | Simple output and internal signal with ABL and BDD equation. | `implemented` — `BehSignal`, aliases `BehOutput` and `BehAux` (also used for `BEDLY`). |
| `struct bepor` (`beh.h:195`) | Port with name, direction and type. | `implemented` — `BehPort`. |
| `struct biabl`, `struct binode` (`beh.h:204,216`) | Driver pairs: condition and value as ABL, or as BDD. | `implemented` — `BehDriver` (`USER` field `skipped`) and `BehNodeDriver`. |
| `struct berin` (`beh.h:226`) | Input with `OUT_REF`, `BUS_REF`, `AUX_REF`, `REG_REF`, `BUX_REF`, `MSG_REF`, `DLY_REF` dependency lists. | `implemented` — `BehInput`, whose `*_refs` are lists of record names instead of pointers. |
| `struct begen` (`beh.h:240`) | Generic with name, type and value. | `implemented` — `BehGeneric` (value is an optional byte vector). |
| `struct bequad`, `struct beder`, `struct begex` (`beh.h:249,259,267`) | Quad expression holder, derivative list and general-expression tree. | `implemented` — `BehQuad`, `BehDerivative`, `BehGex`; `USER` of the quad is an optional byte vector. |
| `struct beden`, `struct bedrd` (`beh.h:88,95`) | Pointer-keyed dictionary entry and record. | `implemented` elsewhere — see `beh_initab` below. |

## beh.h functions

The linked-list helpers of the C API collapse onto `BehList<T>`: `BehList::add` is the head insertion of every `beh_add*`, `append` is every `beh_apd*`, `delete(index)` is every `beh_del*`, `remove_by_name` is every `beh_rmv*` and `clear` is every `beh_fre*`. The `beh_add*` functions that also build a record are the record `new` constructors; there is no figure-level `add_*` helper, callers do `figure.outputs.add(BehSignal::new(...))`.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `beh_addbefig` (`beh_addbefig.c`) | Pushes a new figure at the head of `BEH_HEADFIG`. | `implemented` — `BehLibrary::add_figure`, which also applies the library time unit and step. Constructing a standalone figure is `BehFigure::new`. |
| `beh_addbereg`, `beh_addbebus`, `beh_addbebux`, `beh_addbemsg`, `beh_addbeout`, `beh_addbeaux`, `beh_addbepor`, `beh_addbiabl`, `beh_addbinode`, `beh_addberin`, `beh_addbegen`, `beh_addbequad`, `beh_addbeder` (`beh.h:279-296`) | Allocate a record and push it at the head of a list, returning the new head. | `implemented` — `BehRegister::new`, `BehBus::new`, `BehMessage::new`, `BehSignal::new`, `BehPort::new`, `BehDriver::new`, `BehInput::new`, `BehGeneric::new`, `BehQuad::new` plus `BehList::add`. `BehNodeDriver::new`, `BehDerivative::new`, `BehGex::new` and `BehQuad::new` are constructors of structs with public fields. |
| `beh_apdbeaux`, `beh_apdberin` (`beh.h:293-294`) | Append the second list to the end of the first (result: second ++ first). | `implemented` — `BehList::append`. |
| `beh_delbefig`, `beh_delbereg`, `beh_delbebus`, `beh_delbebux`, `beh_delbemsg`, `beh_delbeout`, `beh_delbeaux`, `beh_delbepor`, `beh_delbiabl`, `beh_delbinode`, `beh_delberin`, `beh_delbegen`, `beh_delbeder` (`beh.h:297-309`) | Unlink the head record of a list and free it; a null list prints a warning in mode `'N'`. | `implemented` — `BehList::delete(index)` returns the record or `None`. The mode `'N'` warning print is `skipped`. `beh_delbefig` also frees the figure's children and USER generics; in Rust the figure's `Drop` does that. |
| `beh_delbequad` (`beh.h:310`) | Frees a quad and its parts. | `implemented` — dropping a `BehQuad`. |
| `beh_frebefig`, `beh_frebereg`, `beh_frebebus`, `beh_frebebux`, `beh_frebemsg`, `beh_frebeout`, `beh_frebeaux`, `beh_frebepor`, `beh_frebiabl`, `beh_frebinode`, `beh_freberin`, `beh_frebegen`, `beh_frebeder` (`beh.h:312-324`) | Free a whole record chain. | `implemented` — `BehList::clear` or dropping the list; `skipped` as separate functions (ownership frees children, the USER ptype generic walk of `beh_frebefig` has no counterpart). |
| `beh_rmvbefig`, `beh_rmvbereg`, `beh_rmvbebus`, `beh_rmvbebux`, `beh_rmvbemsg`, `beh_rmvbeout`, `beh_rmvbeaux`, `beh_rmvbepor`, `beh_rmvberin`, `beh_rmvbegen` (`beh.h:326-336`) | Unlink and free the first record with a given (interned) name. | `implemented` — `BehList::remove_by_name`, with exact string equality instead of pointer equality; returns the removed record (or `None`), the list is unchanged otherwise. |
| `beh_rmvbeder` (`beh.h:336`) | Unlink the derivative with a given index. | `implemented` — `BehList<BehDerivative>::remove_index`. The upstream search starts at a stack-allocated sentinel `headder` with `INDEX=0`, so removing index 0 matches the sentinel and `mbkfree`s a stack object (undefined behavior); this is not reproduced. |
| `beh_expstable`, `beh_expdelayed` (`beh.h:338-339`) | Build `NOT (x XOR x'delayed)` and `NOT (x XOR x'stable)`. | `implemented` — `attribute::stable_expression`, `attribute::delayed_expression`. |
| `beh_rplstable`, `beh_rpldelayed` (`beh.h:341-342`) | Rewrite every STABLE / DELAYED operation of an expression in place. | `implemented` — `attribute::replace_stable`, `attribute::replace_delayed` returning a new `Expression`; a STABLE operation without an atom first operand is `AttributeError::InvalidStableOperand` (upstream reads garbage). |
| `beh_initab`, `beh_addtab`, `beh_chktab`, `beh_fretab` (`beh.h:344-347`) | Pointer-keyed three-level dictionary. | `implemented` elsewhere — `concord::abe::BehaviorDictionary` (`new`, `add`, `check`, `clear`). |
| `beh_error` (`beh.h:349`) | Prints `BEH : Error <code>: ...` on `stderr` and returns 1. | `partial` — `diagnostic::error_message` builds the line; printing and the return value are left to the caller. |
| `beh_message` (`beh.h:350`) | Prints a progress line on `stdout`. | `partial` — `diagnostic::progress_message` builds the line. |
| `beh_toolbug` (`beh.h:351`) | Prints an internal-error line and exits the process. | `partial` — `diagnostic::toolbug_message` builds the line; the exit is left to the caller. |
| `beh_vhdlname` (`beh.h:353`) | Renames a signal that is a VHDL keyword, using process-global tables. | `implemented` — `VhdlNames::vhdl_name`; the tables are owned by the `VhdlNames` value. |
| `beh_vhvector` (`beh.h:354`) | Rewrites a vector element name for VHDL output. | `implemented` — `VhdlNames::vector_name`; an empty name is `VhdlNameError::EmptyName`. |
| `beh_makbdd`, `beh_makgex` (`abt.h`, `abt` package; also touch `befig`) | Build the BDD / GEX forms of a figure. | `missing` — see `alliance-abt.md`. |

## cst.h

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `CST_SUCCEED`, `CST_FAILED`, `CST_WARNING`, `CST_ERROR`, `CST_BUG`, `CST_EXIT` (`cst.h:19-24`) | Function-status bits. | `implemented` — `cst::SUCCEED`, `FAILED`, `WARNING`, `ERROR`, `BUG`, `EXIT`. |
| `CST_MSG__BUG`, `CST_MSG__ERR`, `CST_MSG__WARN`, `CST_MSG__MESG` (`cst.h:26-29`) | Message-level bits. | `implemented` — `cst::MESSAGE_BUG`, `MESSAGE_ERROR`, `MESSAGE_WARNING`, `MESSAGE_PLAIN`. |
| `CST_STATUS`, `CST_MSGLVL`, `CST_ERRCOD`, `CST_ERRCNT`, `CST_MAXERR` (`cst.h:35-41`) | Process-global status, message level and error counters. | `skipped` — process-global state; callers keep their own counters. |
| `cst_error` (`cst.h:58`) | Prints a message according to the globals above. | `skipped` — depends on the skipped globals and prints. |
| `CST_ELEMENT_COMPARE` (`cst.h:51`) | Compares elements by unsigned subtraction cast to `int`, which overflows for far-apart values. | `implemented` — replaced by `Ord`; the overflow quirk is not reproduced. |
| `cst_AddSetElement`, `cst_RemSetElement` (`cst.h:60-61`) | Insert into / remove from a sorted, duplicate-free chain. | `implemented` — `SortedSet::add` (idempotent) and `SortedSet::remove` (`SetError::ElementNotFound`, `SetError::EmptySet`). |
| `cst_IsInSetElement` (`cst.h:63`) | Membership test; an empty set is an error. | `implemented` — `SortedSet::contains`. |
| `cst_SetCompare` (`cst.h:64`) | Set equality. | `implemented` — `PartialEq` on `SortedSet`. |
| `cst_DisjunctiveSet` (`cst.h:65`) | Tests that two sets share no element. | `implemented` — `SortedSet::is_disjoint`. |
| `cst_CreateUnionSet`, `cst_CreateIntersectionSet`, `cst_CreateComplementSet` (`cst.h:67-69`) | Build the union, intersection and the two differences of two sets. | `implemented` — `SortedSet::union`, `intersection`, `complement` (returns `Complement { remainder, excess }`). |
| `cst_GetFirstElement`, `cst_GetNextElement`, `cst_GetLastElement`, `cst_GetPreviousElement` (`cst.h:71-74`) | Walk a set from either end. | `implemented` — `SortedSet::first`, `next`, `last`, `previous`. |

Every ported behavior is source-derived and covered by integration tests (`tests/concord_beh_*.rs`); it is not Oracle-tested against a built Alliance.
