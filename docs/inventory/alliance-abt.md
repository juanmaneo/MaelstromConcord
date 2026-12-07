# Alliance ABT inventory

Upstream: Alliance v5.1.1 `alliance/src/abt/src/`. The installed header is `abt.h`, selected by `include_HEADERS` in the package `Makefile.am`. No deprecation markers were found in the installed header, package C sources, or package-local documentation; deprecation status is therefore unconfirmed. No ABT-specific manual or package-local documentation file was found.

| Upstream declaration | Source / behavior | Status |
| --- | --- | --- |
| `beh_debug` (`abt.h:53`) | Declared in the installed header, but no implementation is present in the ABT package sources. | `missing` — no source-derived behavior is available to port. |
| `beh_makbdd` (`abt.h:54`, `bhl_makbdd.c:408`) | Removes auxiliary inputs or reports a simplification error, builds a BDD circuit, and populates behavior-figure BDD nodes. | `missing` — depends on mutable BEFIG/ABL ownership and the Concord BDD circuit API. |
| `beh_makgex` (`abt.h:55`, `bhl_makgex.c:602`) | Builds graph-expression/BDD nodes for signals in a behavior figure. | `missing` — depends on mutable BEFIG/ABL structures and BDD state. |
| `beh_freabl` (`abt.h:56`, `bhl_freabl.c:51`) | Frees ABL expressions attached to multiple behavior-figure record lists and clears their pointers. | `missing` — operates over BEFIG-owned expression lists; ordinary Rust ownership should replace this explicit C cleanup rather than expose a parallel freeing API. |
| `beh_depend` (`abt.h:57`, `bhl_depend.c:160`) | Builds signal dependencies by traversing a behavior figure's ABL expressions and input list. | `missing` — requires BEFIG records and the C hash-table/global representation. |
| `beh_delauxabl` (`abt.h:58`, `bhl_delaux.c:255`) | Rewrites auxiliary references throughout a behavior figure's expressions and updates its input list. | `missing` — requires mutable BEFIG/ABL ownership and BHL's internal hash tables. |

No installed ABT declaration is a self-contained value type or stateless helper. This assessment is source-derived; no ABT API has been ported or tested in this slice.
