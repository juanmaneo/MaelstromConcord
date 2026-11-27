# Alliance and Coriolis build environment. Nixpkgs is pinned by flake.lock; Podman and
# Buildah reuse these layers without relying on a separately prebuilt host image.
ARG ALLIANCE_VERSION=v5.1.1
ARG CORIOLIS_VERSION=v2.5.4

FROM docker.io/nixos/nix:2.36.0 AS nix-environment
ENV NIX_CONFIG="experimental-features = nix-command flakes"
WORKDIR /work

COPY flake.nix flake.lock /etc/maelstrom-concord/
RUN nix develop /etc/maelstrom-concord --command true

FROM nix-environment AS upstream-source
ARG ALLIANCE_VERSION
ARG CORIOLIS_VERSION
RUN nix develop /etc/maelstrom-concord --command git clone \
      --depth 1 --branch "${CORIOLIS_VERSION}" --recurse-submodules --shallow-submodules \
      https://github.com/lip6/coriolis.git /opt/coriolis-2.x/src/coriolis \
 && nix develop /etc/maelstrom-concord --command git clone \
      --depth 1 --branch "${ALLIANCE_VERSION}" \
      https://github.com/lip6/alliance.git /opt/coriolis-2.x/src/alliance

FROM upstream-source AS eda-build
COPY Cargo.toml Cargo.lock /work/
COPY src /work/src
COPY xtask /work/xtask
RUN nix develop /etc/maelstrom-concord --command cargo build --release \
      --manifest-path /work/Cargo.toml --package xtask --bin upstream-builder
RUN nix develop /etc/maelstrom-concord --command \
      /work/target/release/upstream-builder --root /opt/coriolis-2.x

FROM eda-build AS oracle
ENV ALLIANCE_TOP=/opt/coriolis-2.x/Linux.x86_64/Release.Shared/install
ENV CORIOLIS_TOP=/opt/coriolis-2.x/Linux.x86_64/Release.Shared/install
WORKDIR /work
CMD ["nix", "develop", "/etc/maelstrom-concord", "--command", "bash"]
