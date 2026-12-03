# AGENTS.md

Guidance for AI agents (Claude Code and others) working in this repository. The overview is
[docs/architecture.md](docs/architecture.md); decisions and their reasons are in
[docs/adr/](docs/adr/README.md). Read both before changing structure.

## What this is

`cc-statusline` is a Rust CLI that Claude Code invokes as its `statusLine.command`. It reads Claude Code's statusline JSON from stdin, interpolates user-supplied format strings (passed as positional args), and prints up to 3 ANSI-styled lines to stdout. Zero args = no output by design.

## Common commands

```sh
cargo test                      # run tests in tests/render.rs
cargo build --release           # build optimized binary (target/release/cc-statusline)
cargo test <name>               # single test by substring match
cargo run --release --example gen_svg   # regenerate docs/output.svg preview

# Manual smoke test (binary reads JSON from stdin):
echo '{}' | ./target/release/cc-statusline '%m %cu'

# Deterministic time for peak/rate tests:
NOW=1776940000 echo '<json>' | cc-statusline '%rl5 %pk'

# Nix (Linux): build the OCI image, load + run it
nix build .#dockerImage && docker load < result
echo '{"model":{"display_name":"Opus"}}' | docker run -i --rm cc-statusline:latest '%m'

# Dev shell with the Rust toolchain:
nix develop
```

Trying a build in Claude Code: [docs/architecture.md, chapter 7](docs/architecture.md#7-deployment-view) (the statusline runs the first `cc-statusline` on `PATH`; on macOS a copied binary must be re-signed). Windows builds: [README.md, "Windows build notes"](README.md#windows-build-notes).

## Conventions

- **Documentation** follows [0001](docs/adr/0001-documentation-arc42-and-madr.md): a decision that meets the test in [docs/adr/README.md](docs/adr/README.md) gets a record; a value lives only in the file that applies it, and prose links that file. A change to the structure updates [docs/architecture.md](docs/architecture.md) in the same change.
- **Tests** drive the built binary ([0005](docs/adr/0005-end-to-end-tests.md)): keep JSON fixtures in `tests/render.rs` when adding tokens. State tests pin `TZ=UTC` and use a temp `XDG_CACHE_HOME`. Test helpers clear `CC_STATUSLINE_COMPACT_WINDOW` and `CLAUDE_CODE_AUTO_COMPACT_WINDOW` and point `CLAUDE_CONFIG_DIR` at an empty directory, so a value set in the shell running `cargo test` or in the developer's Claude Code settings can't change results; a new helper does the same.
- **Token names**: every token gets a short and a long alias; help text and README show both.
- **GitHub Actions**: use `${{ github.token }}`, not `${{ secrets.GITHUB_TOKEN }}`. The cross-repo PAT is the org secret `GH_PAT`; pass it to `gh` as `GH_TOKEN: ${{ secrets.GH_PAT }}` and guard steps that need it with `if: ${{ env.GH_TOKEN != '' }}`. `secrets.GH_TOKEN` does not exist and resolves empty, silently skipping the step.

## When adding a token

Four places must agree, or tests/docs drift:

1. `src/tokens.rs` — add a match arm in `Ctx::resolve` (both short + long alias).
2. `src/main.rs` — add a line under the relevant TOKENS section in `print_help`.
3. `README.md` — add a row to the tokens table.
4. `tests/render.rs` — add a case if it's non-trivial.

## Release

- Versioning and changelog: release-please on `master`, `develop` as the integration branch ([0015](docs/adr/0015-release-please-develop-master.md)).
- Release binaries and the Homebrew tap bump: [`release-artifacts.yml`](.github/workflows/release-artifacts.yml) ([0016](docs/adr/0016-versionless-release-binaries-homebrew-tap.md)); the tap bump needs the `GH_PAT` secret and is skipped without it.
- Nix package and OCI image: [`flake.nix`](flake.nix), no Dockerfile ([0017](docs/adr/0017-nix-flake-only-packaging.md)). [`docker.yml`](.github/workflows/docker.yml) builds and pushes the multi-arch image only when started by hand (its tag trigger is commented out), and does nothing until `vars.IMAGE_NAME`, `vars.DOCKERHUB_USERNAME` and `secrets.DOCKERHUB_TOKEN` are set.
