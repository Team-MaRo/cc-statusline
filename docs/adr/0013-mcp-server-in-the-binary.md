---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Context and rate limits for Claude itself: a read-only MCP server in the same binary

## Context and Problem Statement

The statusline shows context usage and rate-limit headroom to the person at the terminal. Claude
itself never sees it, so it cannot plan around a nearly full context or a nearly spent rate limit
mid-conversation (README, "MCP server"). Claude Code only sends its statusline JSON to the
statusline command, not to anything Claude can query.

How can Claude read the same numbers the statusline shows?

## Decision Drivers

- The numbers Claude reads are the ones the statusline computes, not a second implementation.
- Nothing extra to install or keep in step for someone who already uses the statusline.
- Read-only: a tool Claude can call must not change the statusline's state.

## Considered Options

- An `mcp` subcommand of the same binary
- A separate MCP binary or crate
- No MCP server

## Decision Outcome

Chosen option: "an `mcp` subcommand of the same binary", because it reuses the statusline's code
and state file directly. Why a separate binary was not taken beyond that: not recorded.

- `cc-statusline mcp` ([`src/main.rs`](../../src/main.rs) dispatches on the first argument) runs
  a stdio MCP server built on `rmcp` ([`src/mcp.rs`](../../src/mcp.rs)).
- It exposes three tools, all annotated read-only and idempotent: `context_usage`, `rate_limits`
  and `session_summary` (both combined).
- It reads only the persisted state file of [0006](0006-persisted-session-state.md); it never
  reads live statusline input. Each statusline render writes the latest numbers there.
- Percentages reuse the statusline's code: `rate_metrics` from
  [0011](0011-rate-limits-against-expected-curve.md), the usable budget of
  [0009](0009-usable-context-33k-reserve.md) and the compact-window lookup.

### Consequences

- Good, because one install gives both the statusline and the server, registered with
  `claude mcp add cc-statusline -s user cc-statusline mcp`.
- Good, because the server and the statusline compute percentages with the same code; the
  statusline saves the compact window it used with the session, so both use the same budget.
- Bad, because the numbers are only as fresh as the last statusline render; `rate_limits` reports
  the snapshot's age, and its rate limits come from whichever session rendered last.
- Bad, because the server needs a statusline that records state; someone using another renderer
  needs [0014](0014-passthrough-for-other-renderers.md).
- Bad, because the binary carries `rmcp` and `tokio` for every statusline run as well, and
  `rmcp`'s API changes have needed code changes (37342a6 on 2026-07-06, f6fa31e on 2026-09-25).

### Confirmation

Unit tests in [`src/mcp.rs`](../../src/mcp.rs) pin the `context_usage` percentages and the
default session choice (the most recently updated one).

## Pros and Cons of the Options

### A separate MCP binary or crate

- Good, because the statusline binary would not depend on `rmcp` and `tokio`.
- Bad, because two artefacts to build, release and install, sharing state code through a library.

### No MCP server

- Good, because nothing to maintain.
- Bad, because Claude cannot see its own context or rate-limit headroom.

## More Information

- Tool arguments, return fields and a manual smoke test: [README.md](../../README.md#mcp-server).
- Model Context Protocol: https://modelcontextprotocol.io
