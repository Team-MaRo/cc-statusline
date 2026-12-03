---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Building on Windows: the MSVC toolchain only

## Context and Problem Statement

Rust on Windows has two toolchains: MSVC (`x86_64-pc-windows-msvc`, the rustup default), which
needs the Visual Studio Build Tools, and GNU (`x86_64-pc-windows-gnu`), which uses MinGW. Building
cc-statusline from source on Windows has to work for contributors, and the release needs one
Windows binary ([0016](0016-versionless-release-binaries-homebrew-tap.md)).

Which toolchain is supported for Windows builds?

## Decision Drivers

- The build works with what rustup installs plus documented one-time setup.
- The same toolchain for local builds and the release binary.

## Considered Options

- MSVC only
- GNU (`windows-gnu`)

## Decision Outcome

Chosen option: "MSVC only", because the GNU toolchain does not build the project: a transitive
dependency (`chrono` through `windows-link`) makes it run `dlltool`, which needs an assembler
(`as.exe`) that rustup's bundled MinGW does not ship (AGENTS.md on 2026-12-01, README).

- The Build Tools are installed once with `winget`; builds run from a shell where MSVC's `cl` and
  `link` are on `PATH`, for example after sourcing `vcvars64.bat`.
- [`.github/workflows/release-artifacts.yml`](../../.github/workflows/release-artifacts.yml)
  builds the Windows binary for `x86_64-pc-windows-msvc`; the asset name carries `msvc`.

### Consequences

- Good, because MSVC is rustup's default on Windows; no target to add.
- Good, because local builds and the release binary use the same toolchain.
- Bad, because the Visual Studio Build Tools and the Windows SDK are a large one-time install.
- Bad, because a plain PowerShell or cmd prompt lacks `cl` and `link`; the build has to start from
  a developer prompt or after `vcvars64.bat`.
- Bad, because Git Bash's `/usr/bin/link.exe` (coreutils) shadows MSVC's linker, so builds from
  Git Bash fail with `link: extra operand ...`.
- Bad, because on machines with an Application Control policy, build scripts inside the project's
  `target/` may be blocked; `CARGO_TARGET_DIR` under `%LOCALAPPDATA%` works around it.

## Pros and Cons of the Options

### MSVC only

- Good, because it builds the project as it is.
- Bad, because of the setup above.

### GNU (`windows-gnu`)

- Good, because no Visual Studio components.
- Bad, because the build fails at `dlltool` for lack of an assembler that rustup's MinGW does
  not ship. Whether a separate MinGW installation with `as.exe` was tried: not recorded.

## More Information

- Step-by-step setup: [README.md, "Windows build notes"](../../README.md#windows-build-notes).
- AGENTS.md carried a copy of the Windows section from the initial public commit (f31bb95,
  2026-06-21) until 2026-12-02, when it became a link to the README.
