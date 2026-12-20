---
status: accepted
date: 2026-12-02
decision-makers: [D3strukt0r]
---

# Auto-compact at 400k on 1M models: a 400k default window with an override

## Context and Problem Statement

[0009](0009-usable-context-33k-reserve.md) put the usable budget at the window size minus a 33k
reserve, 967k on a 1M window. Claude Code 2.1.334 changed that: its changelog says "Changed
auto-compact's per-model auto setting to near 400K on most current 1M models" (rolled out
gradually). Claude Code's model-config documentation adds: "On auto at 400K, compaction runs at
about 367K tokens", with exceptions - a resumed conversation already past 400K keeps 1M until it
compacts, more than about 180K of system prompt and tools raises the window, and some scheduled
or self-hosted sessions use 1M. The user can also change the window with `/autocompact`.

The statusline input has no field for the effective auto-compact window. How should the
`_usable` tokens find it?

## Decision Drivers

- On a default setup, `%cpu` / `%ctx_pct_usable` should match Claude Code's own warning.
- A user who changed `/autocompact` must be able to tell the statusline.
- A conversation resumed when already past 400k must not read far beyond 100%.
- A conversation that grows past the compact point must keep warning until it compacts.

## Considered Options

- Keep size - 33k
- A 400k default window on 1M models, no override
- An override only (flag or environment variable), default unchanged
- A 400k default with an override, and the full window for a conversation resumed past the
  compact point

## Decision Outcome

Chosen option: "A 400k default with an override, and the full window for a conversation resumed
past the compact point". D3strukt0r chose both a default and an override, then approved the
fallback once a resumed session showed the default alone was wrong for it. A review on
2026-12-02 showed that switching on usage above 400k also turned a conversation that grew past
the compact point green just before it compacted; D3strukt0r chose to judge by the conversation's
history instead.

- Windows of at least 1M default to a 400k compact window; the 33k reserve of
  [0009](0009-usable-context-33k-reserve.md) applies inside it, giving 367k usable.
- The default switches to the full window only when the conversation was never seen at or below
  367k since its last compaction (`segment_low` in [`src/state.rs`](../../src/state.rs)): it was
  resumed past the compact point. A conversation that grows past 367k stays on 367k and reads
  over 100% until it compacts.
- An explicit window comes from `--compact-window`, else `CC_STATUSLINE_COMPACT_WINDOW`, else
  Claude Code's `CLAUDE_CODE_AUTO_COMPACT_WINDOW`
  ([`src/compact_window.rs`](../../src/compact_window.rs)), is ignored below Claude Code's 100k
  minimum, and is clamped to the context size. An explicit window has no fallback. It is saved
  with the session, so the MCP server ([0013](0013-mcp-server-in-the-binary.md)) uses the same
  window.
- The defaults live in [`src/context.rs`](../../src/context.rs).

Evidence, dated 2026-12-02: D3strukt0r's `/config` showed "auto (400k tokens)"; a resumed session
at about 783k on 2.1.334 did not compact (which led to the full-window fallback); a fresh session
showed Claude Code's "5% until auto-compact" at 348k of 367k (95%), confirming the 33k reserve
inside the 400k window.

### Consequences

- Good, because a default 1M session reads the same percentage as Claude Code's warning.
- Good, because a changed `/autocompact` setting can be mirrored, and Claude Code's own variable
  is picked up without extra configuration.
- Bad, because the window is still inferred: the system-prompt and scheduled-session exceptions
  are not detected and need the override.
- Bad, because without a session id there is no history; the first value seen counts as the
  lowest, so a single render past 367k is read as resumed.

### Confirmation

[`tests/render.rs`](../../tests/render.rs): `cpu_defaults_to_400k_compact_window_on_1m_context`,
`ctpu_at_367k_on_default_keeps_400k_window`, `ctpu_session_grown_past_400k_keeps_400k_window`,
`ctpu_session_resumed_past_400k_uses_full_window`,
`ctpu_session_after_compaction_back_on_400k_window`,
`ctpu_past_400k_on_default_falls_back_to_full_window`,
`ctpu_past_400k_with_explicit_window_keeps_it`, `compact_window_flag_lowers_usable_budget`,
`compact_window_env_vars_in_precedence_order`, `compact_window_clamped_to_context_window` and
`compact_window_scales_usable_percent`; parser unit tests in `src/compact_window.rs`; the
`context_usage_payload_*` tests in `src/mcp.rs`.

## Pros and Cons of the Options

### Keep size - 33k

- Good, because no change.
- Bad, because a default 1M session compacts at about 367k while the statusline shows under 40%.

### A 400k default window on 1M models, no override

- Good, because right for the default setup.
- Bad, because wrong after `/autocompact` and for a resumed session past 400k.

### An override only, default unchanged

- Good, because nothing is guessed.
- Bad, because every user on the default setting has to configure it to get a correct reading.

## More Information

- The window `/autocompact` saved in Claude Code's settings files:
  [0020](0020-compact-window-from-claude-code-settings.md)
- Claude Code model configuration: https://code.claude.com/docs/en/model-config
- Commit `c83d286` ("feat: default 1M context to a 400k auto-compact window, add override")
