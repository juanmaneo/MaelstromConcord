# maelstrom-concord

Rust reimplementation of the non-deprecated parts of the Alliance and Coriolis VLSI suites. The
pinned Oracle versions are Alliance v5.1.1 and Coriolis v2.5.4.

## Project tasks

Repository task automation is implemented in Rust and exposed through Cargo's `xtask` alias:

- `cargo xtask oracle` builds the Oracle image, including both pinned suites.
- `cargo xtask upstream` builds the upstream stage containing the source checkouts and installed suites.
- `cargo xtask test` runs every workspace test target.
- `cargo xtask coverage` requires 100% per-file line, total line, region, and function coverage. It verifies each file's exact covered-line count from llvm-cov JSON because cargo-llvm-cov 0.9.1's `--fail-under-file-lines 100` rejects even files at exactly 100%.

The `Dockerfile` starts from `docker.io/nixos/nix:2.36.0` and uses the locked Nixpkgs inputs in
`flake.lock` to build Alliance and Coriolis. Podman/Buildah's normal layer cache reuses the Nix
package environment and upstream source layers; no prebuilt local Oracle image is required. The
Rust `upstream-builder` validates the Alliance installer result, tolerating only the known failure
in deprecated `nero`, then builds Coriolis.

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
