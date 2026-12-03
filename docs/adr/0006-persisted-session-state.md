---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Totals the input does not carry: a persisted per-session state file

## Context and Problem Statement

Each run of the binary sees one snapshot of Claude Code's JSON and exits. That snapshot has the
context in use and the chat's cost so far, but no cumulative token count across compactions, no
cost per day or month, and nothing about other chats. Claude Code can also reset a value mid-chat
(context after a compaction, `total_cost_usd` dropping to near zero), so even the per-chat number
is not monotonic.

D3strukt0r confirmed that cumulative session tokens are the display wanted for `%tt` /
`%tokens_total`, and the statusline shows cost per chat, day, month and all time. Where should
those numbers come from?

## Decision Drivers

- Show cumulative tokens per session, which the input has no counter for.
- Show cost per day, month and all time across every chat.
- A chat's total must not go backwards when Claude Code resets a value mid-chat.
- Other drivers: not recorded.

## Considered Options

- A persisted state file, updated on every run
- Only what the input carries

## Decision Outcome

Chosen option: "A persisted state file", because the wanted totals cannot be derived from a
single snapshot.

- [`src/state.rs`](../../src/state.rs) keeps, per session, token `segments` and
  `cost_segments`: a value that drops below half of the last peak starts a new segment, and the
  total is the sum of the segment peaks.
- Each session has a `daily_cost` ledger keyed `YYYY-MM-DD` in local time. `%cd` / `%cost_day`,
  `%cm` / `%cost_month` and `%ca` / `%cost_all` aggregate every session's ledger when read; no
  global sum is stored.
- The file is `$XDG_CACHE_HOME/cc-statusline/sessions.json` (`~/.cache` without the variable).
- Pruning is opt-in through `--prune <dur>` or `CC_STATUSLINE_STATE_TTL_SECONDS`; without it,
  sessions are kept forever.

### Consequences

- Good, because `%tt` / `%tokens_total` and `%c` / `%cost` survive compaction and mid-chat resets.
- Good, because day and month totals cover all chats, not only the one rendering.
- Good, because the same file feeds the MCP server ([0013](0013-mcp-server-in-the-binary.md)).
- Bad, because every run reads, and on change writes, a file that grows with every session.
- Bad, because pruning a session drops its cost from the day, month and all-time totals.
- Bad, because the half-of-peak rule is a heuristic: a real drop smaller than that is not seen as
  a reset.

### Confirmation

Unit tests in [`src/state.rs`](../../src/state.rs) (`apply_cost_accumulates_across_in_chat_reset`,
`apply_cost_buckets_by_day`, `prune_never_removes_current_session`, schema round-trip and
backward-compatibility tests) and `tokens_total_accumulates_across_compaction`,
`cost_persists_across_in_chat_reset`, `cost_day_month_all_derive_from_ledger` and
`prune_off_by_default_on_but_with_flag` in [`tests/render.rs`](../../tests/render.rs).

## Pros and Cons of the Options

### Only what the input carries

- Good, because stateless: no file, no growth, no pruning question.
- Bad, because no cumulative tokens, no day or month totals, and a chat's cost restarts at zero
  whenever Claude Code resets it.

## More Information

- Token semantics and environment variables: [`README.md`](../../README.md#tokens)
