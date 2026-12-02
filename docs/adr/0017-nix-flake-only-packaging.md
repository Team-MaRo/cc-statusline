---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Packaging and container image: the Nix flake as the only source, no Dockerfile

## Context and Problem Statement

Besides the release binaries ([0016](0016-versionless-release-binaries-homebrew-tap.md)),
cc-statusline is offered as a Nix package and as an OCI image, and contributors need a development
environment with the Rust toolchain. Before the public history, a compose setup provided that
environment (AGENTS.md on 2026-12-01: `nix develop` "replaces the old compose `dev` service").

Where are the package, the container image and the development shell defined?

## Decision Drivers

- One definition for the package, the image and the dev shell (AGENTS.md on 2026-12-01: "the
  flake is the single source of truth").
- The image built with the same build settings as the package, including the timezone filter of
  [0012](0012-peak-hours-filtered-tz-database.md).
- Reproducible images: identical sources give an identical image config (comment in
  [`flake.nix`](../../flake.nix)).

Further reasons for dropping the compose setup and the Dockerfile: not recorded.

## Considered Options

- The Nix flake for package, image and dev shell, no Dockerfile
- A Dockerfile and a compose setup (the previous development environment)

## Decision Outcome

Chosen option: "the Nix flake for package, image and dev shell, no Dockerfile".

[`flake.nix`](../../flake.nix) defines:

- the package, built with `rustPlatform.buildRustPackage`, with `CHRONO_TZ_TIMEZONE_FILTER` set in
  the derivation and `git` on the wrapped binary's `PATH` (the binary shells out to it);
- `packages.dockerImage` on Linux only, from `pkgs.dockerTools.streamLayeredImage` piped through
  `fixOciImageHistory` from [Team-MaRo/nix-utils](https://github.com/Team-MaRo/nix-utils): a
  non-root user, the binary as entrypoint, the creation date taken from the flake's last commit;
- the dev shell for `nix develop`, and an overlay for other flakes.

[`.github/workflows/docker.yml`](../../.github/workflows/docker.yml) builds the image per
architecture with `nix build .#dockerImage` (amd64 and arm64 by default, riscv64 opt-in because it
runs under QEMU for hours), then pushes a multi-arch manifest to Docker Hub, signs it with cosign
and attaches an SBOM and provenance. The publishing steps are skipped until `vars.IMAGE_NAME`,
`vars.DOCKERHUB_USERNAME` and `secrets.DOCKERHUB_TOKEN` are set.

### Consequences

- Good, because the image cannot drift from the package; both come from one derivation.
- Good, because the image holds the binary's closure and little else (`/usr/bin/env`, passwd
  and group files), runs as a non-root user and is reproducible.
- Good, because `nix run github:Team-MaRo/cc-statusline` and `nix profile install` work directly.
- Bad, because building the image needs Nix on Linux; there is no `docker build` path.
- Bad, because the timezone filter is set both in the flake and in `.cargo/config.toml`.

### Confirmation

The `nix` job in [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) runs
`nix flake check` and smoke-tests `nix run . -- --version` on every push and pull request.

## Pros and Cons of the Options

### A Dockerfile and a compose setup

- Good, because familiar to most contributors and buildable without Nix.
- Bad, because a second build definition next to cargo and Nix, which has to repeat the build
  settings.

## More Information

- On 2026-12-02 the `push` trigger in `docker.yml` (on `develop` and `*.*.*` tags) is commented
  out, as it was in the initial commit; images are built only by manual dispatch. AGENTS.md
  described a tag trigger until it was corrected on 2026-12-02.
- A dev container ([`.devcontainer/devcontainer.json`](../../.devcontainer/devcontainer.json),
  based on a Rust image) exists alongside the Nix dev shell.
