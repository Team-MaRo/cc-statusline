---
status: superseded by [0008](0008-usable-context-20k-reserve.md)
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Context left before auto-compact: a per-tier usable ratio

## Context and Problem Statement

Claude Code compacts a conversation automatically before the context window is full. A bar
against the full window (`%cu` / `%ctx`) therefore never reaches 100% in practice; what the user
wants to see is how much is left before auto-compact. The statusline input gives the window size
and the tokens in use, but not the point at which auto-compact triggers.

How should the binary estimate the usable budget for the `_usable` tokens (`%cuu` /
`%ctx_usable`, `%cpu` / `%ctx_pct_usable`, ...)?

## Decision Drivers

- Match the point where Claude Code actually compacts.
- Reasons for the chosen shape beyond the code comment below: not recorded.

## Considered Options

- A fixed usable ratio per window tier
- Other options: not recorded

## Decision Outcome

Chosen option: "A fixed usable ratio per window tier": 0.98 of the window for windows of at least
500k tokens, 0.80 otherwise, in `usable_ratio` in `src/context.rs`.

The code comment of the first version recorded the evidence: 0.98 was confirmed empirically for a
1M Opus session (compaction at about 980k), 0.80 for 200k models was a legacy assumption that
still needed confirmation, and a constant reserve of about 20k was named as the alternative to
switch to if confirmed.

### Consequences

- Good, because the 1M case matched what had been observed.
- Bad, because the 200k case was unconfirmed; it reserved 40k and made `%cpu` read 100% while
  Claude Code's own footer showed 89% (found later, see
  [0008](0008-usable-context-20k-reserve.md)).

## Pros and Cons of the Options

### A fixed usable ratio per window tier

- Good, because simple, and right for the one window size that had been measured.
- Bad, because every new window size needs its own guessed ratio.

## More Information

- Original implementation: `git show f31bb95:src/context.rs`
- Superseded by [0008](0008-usable-context-20k-reserve.md), a constant reserve.
