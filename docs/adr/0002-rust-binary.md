---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# A statusline that runs on every refresh: an own Rust binary instead of ccstatusline

## Context and Problem Statement

Claude Code shows a statusline by running the command in `statusLine.command` and printing its
stdout. It runs that command on every statusline update, passing a JSON document on stdin. Before
June 2026 D3strukt0r ran [ccstatusline](https://github.com/sirmalloc/ccstatusline), a TypeScript
tool on Bun or Node, configured through its own TUI that writes a JSON settings file.

Should D3strukt0r keep that tool, or write an own statusline command?

## Decision Drivers

- Speed: the command starts on every refresh, so its start-up time is paid over and over.
- No runtime dependencies: one binary, no Node or Bun to install next to it.
- Configuration in `settings.json` as format strings, not in a TUI and a separate JSON file.

## Considered Options

- Keep using ccstatusline
- Write an own binary in Rust

## Decision Outcome

Chosen option: "Write an own binary in Rust", because a native binary starts fast on every
refresh, ships as one file without a runtime, and lets the whole statusline be written as format
strings in `settings.json` (see [0003](0003-format-strings-as-arguments.md)). Why Rust rather
than another compiled language: not recorded.

### Consequences

- Good, because the statusline is one self-contained executable per platform.
- Good, because every token and behaviour is under the maintainer's control.
- Bad, because every feature ccstatusline already had has to be written and maintained here.
- Bad, because the binary has to be built and released for each platform (see
  [0016](0016-versionless-release-binaries-homebrew-tap.md) and
  [0017](0017-nix-flake-only-packaging.md)).

## Pros and Cons of the Options

### Keep using ccstatusline

- Good, because it already worked, with a set of widgets and a TUI to arrange them.
- Bad, because it needs Bun or Node at every refresh.
- Bad, because its layout lives in a TUI and its own JSON settings, not in `settings.json`.

### Write an own binary in Rust

- Good, because fast start-up and no runtime dependency.
- Good, because the configuration is the command line itself.
- Bad, because everything has to be built from scratch.

## More Information

- Claude Code statusline: https://code.claude.com/docs/en/statusline
- Entry point: [`src/main.rs`](../../src/main.rs)
