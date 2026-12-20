# Architecture decision records

One record per decision that matters beyond one function or one file. Each says what was decided,
what else was weighed, and why - so the reason outlives the conversation it came from, and nobody
has to rediscover why the obvious alternative was not taken.

A decision gets a record when it meets at least one of these:

- it changes how other parts of the binary or the repository are built or behave;
- it is costly to reverse (a state file format users already have on disk, a flag users already
  put in `settings.json`, a release asset name scripts already download);
- it sets a principle or convention that other decisions follow.

What is not a record goes next to the code it concerns: a comment beside a non-obvious constant
or workaround, or a working rule in [AGENTS.md](../../AGENTS.md).

## Rules

- **One file per decision**, `NNNN-<slug>.md`, numbered in order. A number is never reused.
- **Status** in the front matter:
  - `proposed` - decided or planned, not built. It becomes `accepted` once built, or is updated
    while still `proposed` if building changes the design.
  - `accepted` - decided and in effect.
  - `rejected`, `deprecated` - kept for the reasoning.
  - `superseded by [NNNN](NNNN-<slug>.md)` - a reversed decision gets a new record; the old one
    stays, with this status, and is not rewritten.
- **`decision-makers`** is always filled with git usernames, also when it is one person:
  `[D3strukt0r]`.
- **Reasons are the decision-makers' own.** Alternatives found later are marked "researched on
  <date>", and a recommendation that was accepted names who made it - a reader must be able to
  tell a reason from hindsight. A field nobody recorded says "not recorded".
- **No value that can change.** A constant, a version, a list of targets lives in the file that
  applies it, and the record links that file. What cannot change may stay: the date of a
  decision, a measurement with its date, a quote.
- **No relative time.** "Today", "now", "currently", "yet", "soon" mean nothing a year later. A
  state is dated ("on 2026-12-02"), a temporary choice names its end condition.
- **Nothing private**: this repository is public. Secrets, tokens, account identifiers and local
  paths stay out of the records.

## Template

[MADR 4](https://adr.github.io/madr/)'s full template without `consulted` and `informed`.
"Confirmation" only where something enforces the decision (a test, a CI step, the compiler).

```markdown
---
status: proposed
date: YYYY-MM-DD
decision-makers: [D3strukt0r]
---

# Short title of the solved problem and the solution

## Context and Problem Statement

## Decision Drivers

## Considered Options

## Decision Outcome

Chosen option: "...", because ...

### Consequences

- Good, because ...
- Bad, because ...

### Confirmation

## Pros and Cons of the Options

### Option

- Good, because ...
- Bad, because ...

## More Information
```

## Index

`proposed` records are marked; every other record is `accepted` unless marked superseded.

**Principles and conventions**

- [0001](0001-documentation-arc42-and-madr.md) Where documentation goes: arc42 overview and MADR records
- [0002](0002-rust-binary.md) A statusline that runs on every refresh: an own Rust binary instead of ccstatusline
- [0003](0003-format-strings-as-arguments.md) Configuring the statusline: format strings as positional arguments
- [0004](0004-tolerant-input.md) Changes in Claude Code's statusline JSON: tolerant input, missing data renders empty
- [0005](0005-end-to-end-tests.md) What the tests pin down: the binary end to end, stdin to stdout

**Data and state**

- [0006](0006-persisted-session-state.md) Totals the input does not carry: a persisted per-session state file
- [0007](0007-usable-context-per-tier-ratio.md) Context left before auto-compact: a per-tier usable ratio (superseded by 0008)
- [0008](0008-usable-context-20k-reserve.md) Context left before auto-compact: a constant 20k reserve (superseded by 0009)
- [0009](0009-usable-context-33k-reserve.md) Context left before auto-compact: a constant 33k reserve
- [0010](0010-auto-compact-window-400k.md) Auto-compact at 400k on 1M models: a 400k default window with an override
- [0011](0011-rate-limits-against-expected-curve.md) Reading rate-limit headroom at a glance: usage against a linear expected curve
- [0012](0012-peak-hours-filtered-tz-database.md) Peak hours across daylight saving: chrono-tz with the timezone database filtered to one zone
- [0013](0013-mcp-server-in-the-binary.md) Context and rate limits for Claude itself: a read-only MCP server in the same binary
- [0014](0014-passthrough-for-other-renderers.md) Using another statusline renderer: --passthrough keeps recording state
- [0020](0020-compact-window-from-claude-code-settings.md) A per-model `/autocompact` window: read it from Claude Code's settings files

**Build and delivery**

- [0015](0015-release-please-develop-master.md) Versioning and releases: release-please on master, develop as the integration branch
- [0016](0016-versionless-release-binaries-homebrew-tap.md) Installing without a Rust toolchain: versionless release binaries and a Homebrew tap
- [0017](0017-nix-flake-only-packaging.md) Packaging and container image: the Nix flake as the only source, no Dockerfile
- [0018](0018-dependabot-grouped-auto-merge.md) Keeping dependencies current: Dependabot grouped by ecosystem, minor and patch auto-merged
- [0019](0019-windows-msvc-only.md) Building on Windows: the MSVC toolchain only
