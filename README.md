# maelstrom-concord

Rust reimplementation of the non-deprecated public APIs of the Alliance and Coriolis VLSI suites.
The pinned Oracle versions are Alliance v5.1.1 and Coriolis v2.5.4. In this port, Alliance is named
Concord and the complete Coriolis suite is named Maelstrom. Hurricane is Coriolis's C++ database
component; its `Box` binding is exposed as `maelstrom::HardwareBox` to avoid colliding with Rust's
standard `Box` type.

## Project tasks

Repository task automation is implemented in Rust and exposed through Cargo's `xtask` alias:

- `cargo xtask oracle` builds the Oracle image, including both pinned suites.
- `cargo xtask upstream` builds the upstream stage containing the source checkouts and installed suites.
- `cargo xtask test` runs every workspace test target.
- `cargo xtask coverage` and `cargo xtask gate` enforce 100% per-file line, total line, region, and function coverage. The gate verifies each file's exact covered-line count from llvm-cov JSON because cargo-llvm-cov 0.9.1's `--fail-under-file-lines 100` rejects even files at exactly 100%.

The `Dockerfile` starts from `docker.io/nixos/nix:2.36.0` and uses the locked Nixpkgs inputs in
`flake.lock` to build Alliance and Coriolis. Podman/Buildah's normal layer cache reuses the Nix
package environment and upstream source layers; no prebuilt local Oracle image is required. The
Rust `upstream-builder` validates the Alliance installer result, tolerating only the known failure
in deprecated `nero`, then builds Coriolis.

## Port coverage

The Rust APIs are being ported incrementally; package namespaces do not imply full upstream parity.
The pinned declaration inventory and current status are tracked in
[`docs/upstream-api-inventory.md`](docs/upstream-api-inventory.md), with per-slice notes under
[`docs/inventory/`](docs/inventory/). ABL expression views are available as owned strings through
`Expression::to_view` and `Expression::to_view_line` (`viewablexprstrln`, which appends a newline).
ELP technology-file selection is available through `concord::elp::ElpEnvironment`; it returns
an owned environment snapshot rather than updating Alliance globals. Hurricane's
`maelstrom::database::DataBaseContext` similarly owns a database scope rather than installing
a process-global singleton. See the inventories for these intentional parity limits.

## License

This repository's code is licensed under the GNU Lesser General Public License, version 3.0 or later
(LGPL-3.0-or-later); see [`LICENSE`](LICENSE). LGPL-3.0 incorporates the terms of GPL-3.0, available
in [`COPYING`](COPYING). The Alliance v5.1.1 and Coriolis v2.5.4 upstream projects remain subject to
their own copyright and license notices. In particular, Alliance includes LGPL-licensed base libraries.

## Acknowledgments

I gratefully acknowledge LIP6 and the teachers who taught me while I was a student at Université
Pierre et Marie Curie (UPMC). Their teaching inspired this project, which I offer as a tribute to
them and to LIP6's contributions to open-source electronic design automation.

A fun personal footnote: I am still credited upstream in Coriolis's
[`hurricane/src/analog/TransistorPair.cpp`](https://github.com/lip6/coriolis/blob/v2.5.4/hurricane/src/analog/TransistorPair.cpp)
author header—a fitting reminder of my connection to LIP6.

Build the complete Oracle image with Podman:

```text
cargo xtask oracle
```

To build and tag the upstream build stage separately:

```text
cargo xtask upstream
```

Both commands use Podman's layer cache and the same pinned Nix-based build. The final Oracle image
starts a Nix development shell with the suite libraries and tools available. No repository shell
scripts are used; build validation and orchestration live in Rust, while the upstream projects'
own build entrypoints are invoked as tools.
