---
status: superseded by [0009](0009-usable-context-33k-reserve.md)
date: 2026-07-10
decision-makers: [D3strukt0r]
---

# Context left before auto-compact: a constant 20k reserve

## Context and Problem Statement

[0007](0007-usable-context-per-tier-ratio.md) estimated the usable budget as 0.98 of windows of
at least 500k and 0.80 of smaller ones. On a 200k window that reserved 40k, and `%cpu` /
`%ctx_pct_usable` read 100% while Claude Code's own "X% context used" footer showed only 89%.

How should the usable budget be derived so that it matches Claude Code at every window size?

## Decision Drivers

- Match Claude Code's own footer, at both the 200k and the 1M window.
- Keep the 1M value that had already been confirmed.

## Considered Options

- A constant reserve of about 20k, independent of window size
- Keep the per-tier ratio, with a corrected 200k ratio

## Decision Outcome

Chosen option: "A constant reserve of about 20k", because Claude Code reserves a roughly constant
amount off the top regardless of window size: usable = (size - 20k) / size. That gives 0.98 at
1M, unchanged, and 0.90 at 200k.

Evidence recorded on 2026-07-10 (commit `af948bc`): live samples on a 200k window, 160k read 89%
and 174k read 97% in Claude Code's footer, matching the new formula.

### Consequences

- Good, because one formula covers every window size, including sizes not measured.
- Good, because `%cpu` / `%ctx_pct_usable` matched Claude Code's footer at both ends on
  2026-07-10.
- Bad, because the reserve was itself an estimate; it was raised to 33k in
  [0009](0009-usable-context-33k-reserve.md).

### Confirmation

Tests in [`tests/render.rs`](../../tests/render.rs) were re-anchored from the 0.80 to the 0.90
ratio at 200k.

## Pros and Cons of the Options

### A constant reserve of about 20k

- Good, because it explains both measured points with one number.
- Bad, because nothing in the input confirms the reserve; it is fitted to observations.

### Keep the per-tier ratio, with a corrected 200k ratio

- Good, because a smaller change.
- Bad, because every new window size would need its own measured ratio.

## More Information

- Commit `af948bc` ("fix: derive usable context budget from a constant 20k reserve")
- Superseded by [0009](0009-usable-context-33k-reserve.md).
