---
status: accepted
date: 2026-10-22
decision-makers: [D3strukt0r]
---

# Context left before auto-compact: a constant 33k reserve

## Context and Problem Statement

[0008](0008-usable-context-20k-reserve.md) derived the usable budget from a constant reserve of
about 20k below the window. Claude Code's reserve before auto-compact turned out to be larger: a
20k output reserve plus a 13k auto-compact buffer.

How large should the constant reserve be?

## Decision Drivers

- Match the point where Claude Code actually compacts.
- Keep one formula for every window size.
- Reasons beyond the commit and the code comment: not recorded.

## Considered Options

- A constant reserve of 33k (20k output reserve + 13k auto-compact buffer)
- Keep the 20k reserve

## Decision Outcome

Chosen option: "A constant reserve of 33k", because that is what Claude Code reserves before it
compacts: usable = (size - 33k) / size, about 0.967 at 1M and 0.835 at 200k.

Evidence: 1M sessions peaked at about 967k before compacting, as recorded in the comment in
[`src/context.rs`](../../src/context.rs) on 2026-10-22. The reserve's value lives in that file
(`USABLE_RESERVE_TOKENS`).

### Consequences

- Good, because the `_usable` tokens reach 100% where Claude Code compacts on 1M windows (measured);
  for 200k windows the same reserve is assumed, not measured.
- Good, because the shape of [0008](0008-usable-context-20k-reserve.md) stays; only the constant
  changed.
- Bad, because the reserve is still fitted to observations; Claude Code does not report it.
- Bad, because the formula assumes compaction relative to the full window; when Claude Code began
  compacting 1M models at about 400k, [0010](0010-auto-compact-window-400k.md) placed the same
  reserve inside a smaller window.

### Confirmation

`cpu_uses_835_ratio_at_200k_size` and `cpu_full_1m_compact_window_uses_967_ratio` in
[`tests/render.rs`](../../tests/render.rs).

## Pros and Cons of the Options

### A constant reserve of 33k

- Good, because it matches the observed 1M compaction point.
- Bad, because a change in Claude Code's buffer needs a new measurement and a new release.

### Keep the 20k reserve

- Good, because no change.
- Bad, because the `_usable` tokens stayed below 100% when Claude Code compacted.

## More Information

- Commit `2ebaaa9` ("fix: raise auto-compact reserve to 33k for usable context budget")
- Extended by [0010](0010-auto-compact-window-400k.md), which applies this reserve inside the
  auto-compact window.
