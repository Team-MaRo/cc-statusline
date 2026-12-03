---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Peak hours across daylight saving: chrono-tz with the timezone database filtered to one zone

## Context and Problem Statement

The `%pk` / `%peak` token shows whether the current time falls into the peak window, 5 to 11 AM
US/Pacific Monday to Friday (source named in [`src/peak.rs`](../../src/peak.rs)), and how long
until it ends or starts. US/Pacific switches between UTC-8 and UTC-7 twice a year, so the window
moves by an hour in UTC terms.

How should the binary resolve Pacific time correctly all year without growing much?

## Decision Drivers

- Correct across daylight saving changes (the window is "DST-aware" in README and AGENTS.md on
  2026-12-01).
- Binary size: chrono-tz bundles the IANA database, and the full database costs about 1.1 MB
  (comment in [`.cargo/config.toml`](../../.cargo/config.toml)).
- Every build path produces the same binary: `cargo build`, `cargo install`, CI, the release
  cross-builds and Nix.

## Considered Options

- chrono-tz with the bundled database filtered to `America/Los_Angeles`
- chrono-tz with the full database
- A fixed UTC offset

## Decision Outcome

Chosen option: "chrono-tz with the bundled database filtered to `America/Los_Angeles`", because
it keeps the DST rules from the IANA database while dropping the zones the binary never resolves.

- [`Cargo.toml`](../../Cargo.toml) enables chrono-tz's `filter-by-regex` feature.
- [`.cargo/config.toml`](../../.cargo/config.toml) sets `CHRONO_TZ_TIMEZONE_FILTER` with
  `force = true`, so it applies to every cargo run from the repository and no build path has to
  set it by hand. The release workflow's cross-rs containers read the same file.
- [`flake.nix`](../../flake.nix) sets the filter again in the derivation, "so the build is correct
  regardless of cargo config merging" (comment there).

### Consequences

- Good, because the peak label flips at the right UTC hour in summer and winter.
- Good, because the binary is about 1.1 MB smaller than with the full database.
- Bad, because the filter lives in two places (`.cargo/config.toml` and `flake.nix`) that must
  name the same zone.
- Bad, because a token needing another zone has to widen the filter first; zones outside it are
  not compiled in.
- Bad, because the peak window itself is fixed in code; a change to it needs a release.

### Confirmation

Unit tests in [`src/peak.rs`](../../src/peak.rs) pin the window in PDT (`pdt_offset_in_summer`)
and PST (`pst_offset_after_dst_ends`), and [`tests/render.rs`](../../tests/render.rs) pins peak
and off-peak through the binary.

## Pros and Cons of the Options

### chrono-tz with the full database

- Good, because no build configuration is needed.
- Bad, because about 1.1 MB of zones the binary never uses.

### A fixed UTC offset

- Good, because no dependency and no database.
- Bad, because the window is an hour off for half of the year.

## More Information

- chrono-tz: https://github.com/chronotope/chrono-tz
- Cargo `[env]` with `force`: https://doc.rust-lang.org/cargo/reference/config.html#env
