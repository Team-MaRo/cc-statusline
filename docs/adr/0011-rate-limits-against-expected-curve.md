---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Reading rate-limit headroom at a glance: usage against a linear expected curve

## Context and Problem Statement

Claude Code's statusline input carries two rate-limit windows, five hours and seven days, each as
a used percentage and a reset timestamp. A used percentage alone does not say whether the pace is
sustainable: 60% used is comfortable an hour before the reset and a problem four hours before it.

How should the statusline show the rate limits so that one glance tells whether the current pace
runs out before the window resets?

## Decision Drivers

- Over or under a sustainable pace readable without arithmetic (README: the bar "shows whether
  you're over or under the expected burn curve").
- Both windows rendered the same way, with only the window length differing.
- Every part also available on its own, so a format string can pick what it needs.
- Missing data (no reset timestamp, no percentage) renders something sensible, not an error.

## Considered Options

- Used percentage against a linear expected curve
- Plain used percentage only

## Decision Outcome

Chosen option: "used percentage against a linear expected curve", because it answers "will this
last until the reset" directly. Why the curve is linear and not weighted (for example by the peak
hours of [0012](0012-peak-hours-filtered-tz-database.md)): not recorded.

[`src/rate.rs`](../../src/rate.rs) computes, for a window length given in minutes (300 and 10080):

- **Expected %**: the share of the window already elapsed, 0 at the window start and 100 at reset.
- **Δ%**: used minus expected, in percentage points; positive means ahead of the curve.
- **Δt**: actual time left until reset minus the time that would be left if usage sat exactly on
  the curve.
- **Reset countdown**: time until the reset timestamp.

[`src/bar.rs`](../../src/bar.rs) draws ten cells with three sub-levels each (`░ ▒ ▓ █`).
Used drives the glyph; cells the expected curve has reached but usage has not are a green ghost; the
part of usage beyond the curve is red. Δ% and Δt are red when over the curve and green when under.

### Consequences

- Good, because red or green on the bar and both deltas tells the pace at a glance.
- Good, because Δt turns the percentage gap into time, the unit a reset is measured in.
- Good, because `%rl5` / `%rate5h` and `%rl7` / `%rate7d` each have parts (`_pct`, `_bar`,
  `_reset`, `_delta`) for layouts that want less.
- Bad, because a linear curve treats every hour of a window alike, nights and weekends included,
  although usage is not spread that way.
- Bad, because without a reset timestamp the expected value is 0, so any usage counts as over.
- Bad, because the bar's over/under colour has to agree with the deltas: the bar compares the raw
  percentages, not the quantized cells, or the two disagree at a rounding boundary (comment in
  `make_bar`).

### Confirmation

Unit tests in [`src/rate.rs`](../../src/rate.rs) pin the metrics over and under the curve and
without a reset; [`tests/render.rs`](../../tests/render.rs) pins the delta signs and the red bar
tip at the rounding boundary (`rate5h_bar_tip_red_when_over_at_rounding_boundary`).

## Pros and Cons of the Options

### Used percentage against a linear expected curve

- Good, because pace, not only level, is visible.
- Bad, because the bar and its colours need explaining (README, "Rate-limit bar semantics").

### Plain used percentage only

- Good, because simple and needs no reset timestamp.
- Bad, because the reader has to relate the percentage to the time left by hand.

## More Information

- Token reference and bar semantics: [README.md](../../README.md#rate-limit-bar-semantics).
- The MCP server ([0013](0013-mcp-server-in-the-binary.md)) reuses `rate_metrics` for its
  `rate_limits` tool.
