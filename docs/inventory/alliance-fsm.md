# Alliance FSM inventory

Upstream: Alliance v5.1.1 `alliance/src/fsm/src/`. The installed header is `fsm.h`, selected by `include_HEADERS` in the package `Makefile.am`. No deprecation markers were found in the installed header, package C sources, or package-local manual pages; no FSM deprecation status is reported upstream.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `FSM_DIR_*`, `FSM_TYPE_*`, `FSM_CTRL_*`, `FSM_MAX_TYPE`, `FSM_MAX_CTRL` (`fsm.h:58-94`) | Character direction codes, port type and stack-control values, and table sizes. | `partial` — exported with their header values. |
| `FSM_CTRL_NAME`, `FSM_TYPE_NAME` (`fsm.h:377-378`, `fsmalloc.c:73-84`) | Fixed labels indexed by stack-control and port-type codes. | `partial` — exported as static Rust string slices in the same order, including `NONE` at type index zero. |
| `FSM_STAR_MASK`, `FSM_FIRST_MASK`, figure masks and `Is/Set/ClearFsm*` macros (`fsm.h:102-170`) | Bit operations on state, transition, stack, and figure `FLAGS` fields. | `partial` — represented by `FsmFlags`, preserving unrelated bits and documenting record-specific use. |
| FSM record types (`fsm.h:183-368`) | Linked graph records with raw pointers, linked-list ownership, ABL/BDD nodes, hash tables, and figure state. | `missing` — no safe standalone record representation exists in this slice. |
| `allocfsm*`, `freefsm*`, `addfsm*`, `delfsm*`, `searchfsm*` (`fsm.h:391-458`) | Allocate, free, mutate, and search process-managed linked FSM records. | `missing` — ownership and graph relationship semantics require a broader safe graph model. |
| `simpfsmablexpr`, `makefsmbdd*`, `convertfsmbddnodeabl` (`fsm.h:466-477`) | Transform expressions and convert FSMs with ABL/BDD subsystem state. | `missing` — depend on unported ABL/BDD structures and mutable graph state. |
| `viewfsm*` (`fsm.h:485-492`) | Print records to process output. | `missing` — process-output behavior is outside this data-only slice. |

This slice is source-derived and covered by integration tests; it has not been Oracle-tested.
