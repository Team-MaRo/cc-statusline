---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Installing without a Rust toolchain: versionless release binaries and a Homebrew tap

## Context and Problem Statement

`cargo install` and the Nix flake ([0017](0017-nix-flake-only-packaging.md)) both compile from
source, which needs a Rust toolchain or Nix on the machine. Claude Code users on macOS, Linux and
Windows should be able to install the statusline without either.

What does a release publish, and how does a user get it?

## Decision Drivers

- A download link that always points at the newest build (README, "Download a prebuilt binary").
- Linux binaries that run on any distribution, including musl-based ones.
- Integrity checkable without extra files per asset.
- A package-manager install on macOS without Gatekeeper friction (README).
- The release of [0015](0015-release-please-develop-master.md) needs no manual follow-up.

## Considered Options

- Raw binaries with versionless names, plus a Homebrew tap with a prebuilt-binary formula
- Versioned archives with `.sha256` checksum files (named 2026-12-02 for this record)
- Source installs only: cargo and Nix (named 2026-12-02 for this record)

## Decision Outcome

Chosen option: "raw binaries with versionless names, plus a Homebrew tap".

[`.github/workflows/release-artifacts.yml`](../../.github/workflows/release-artifacts.yml) runs on
every published release and builds one binary per target in its matrix (on 2026-12-02: Linux gnu
and musl for amd64 and arm64 through cross-rs, macOS amd64 and arm64, Windows amd64 MSVC per
[0019](0019-windows-msvc-only.md)). Each is uploaded unpacked as
`cc-statusline-<os>-<arch>[-libc][.exe]`:

- **No version in the name**, so `releases/latest/download/<asset>` always resolves to the newest
  build.
- **No `.sha256` sidecars**, because GitHub shows each asset's sha256 digest on the release page
  and through the API (comment in the workflow, AGENTS.md on 2026-12-01).
- **macOS binaries ad-hoc signed** after the rename, because Apple Silicon only executes signed
  binaries; they are not notarized (comment in the workflow).

A last job dispatches a `cc-statusline-release` event to the tap repository
[Team-MaRo/homebrew-tap](https://github.com/Team-MaRo/homebrew-tap), whose own workflow updates the
package there. It authenticates with the `GH_PAT` secret and is skipped when the secret is not set.

The package was a formula until 2026-12-15 and is a cask since. Homebrew treats a formula without a
bottle as a source build and asks for a C compiler, so the install failed on Linux systems without
one, such as SteamOS ([homebrew-tap#7](https://github.com/Team-MaRo/homebrew-tap/issues/7)).

### Consequences

- Good, because install is one `curl` or `brew install Team-MaRo/tap/cc-statusline`.
- Good, because the musl builds are static and run on any distribution (README).
- Good, because Homebrew installs avoid the quarantine prompt a browser download gets. Homebrew
  quarantines casks, so the cask removes the flag itself.
- Bad, because a link to `latest` cannot pin a version; pinning needs the tag in the URL.
- Bad, because verifying a download means looking up the digest on GitHub, not next to the file.
- Bad, because browser-downloaded macOS binaries are quarantined and need `xattr -d` once.
- Bad, because the cask and its bump workflow live in another repository, reached through a
  personal access token.

## Pros and Cons of the Options

### Versioned archives with `.sha256` files (named 2026-12-02 for this record)

- Good, because the common layout, and checksums sit next to each file.
- Bad, because no stable `latest` link per asset, and an extract step.

### Source installs only (named 2026-12-02 for this record)

- Good, because no release build matrix to maintain.
- Bad, because every user needs a Rust toolchain or Nix.

## More Information

- Asset table and verification commands: [README.md](../../README.md#download-a-prebuilt-binary).
- Linux targets are built in cross-rs containers, which read `.cargo/config.toml`, so the timezone
  filter of [0012](0012-peak-hours-filtered-tz-database.md) applies (comment in the workflow).
