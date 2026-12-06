# Public code reuse review: schematic editor

## Finding

No code has been confirmed safe to reuse in this project yet.

The public [Coriolis commit `50b9cdf`](https://github.com/lip6/coriolis/commit/50b9cdf2cd7fc584b0574ff2f1b6e055ed406953) contains C++ OpenChams schematic-model and XML parser/writer changes, notably:

- [`vlsisapd/openChams/Schematic.h`](https://github.com/lip6/coriolis/blob/50b9cdf2cd7fc584b0574ff2f1b6e055ed406953/vlsisapd/openChams/Schematic.h) and [`Schematic.cpp`](https://github.com/lip6/coriolis/blob/50b9cdf2cd7fc584b0574ff2f1b6e055ed406953/vlsisapd/openChams/Schematic.cpp): store schematic zoom and instance position/symmetry.
- [`vlsisapd/openChams/Circuit.cpp`](https://github.com/lip6/coriolis/blob/50b9cdf2cd7fc584b0574ff2f1b6e055ed406953/vlsisapd/openChams/Circuit.cpp): parse and write the schematic XML section.

This is a data-model/serialization component, not the Qt schematic GUI. The new source files carry an “All rights reserved” copyright notice, and the commit has no root `LICENSE.rst`. The current Coriolis repository identifies as GPL-2.0, while this project is GPL-3.0; the current repository license alone does not establish the terms for this historical code.

**Reuse status: not cleared.** Do not copy these files into this project unless the license applicable to the commit or explicit reuse permission is confirmed. Until then, there is no verified public code to reuse here.
