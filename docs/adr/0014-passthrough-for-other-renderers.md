---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Using another statusline renderer: --passthrough keeps recording state

## Context and Problem Statement

The MCP server of [0013](0013-mcp-server-in-the-binary.md) reads only the state file that
cc-statusline writes on each render ([0006](0006-persisted-session-state.md)). Claude Code runs
exactly one `statusLine.command`. Someone who prefers another statusline tool would get no state
file, and with it no data for the MCP server.

How can someone render the statusline with another tool and still use the MCP server?

## Decision Drivers

- The MCP server works whichever tool draws the statusline (README, "Using a different
  statusline renderer").
- The other tool receives exactly the input it would get from Claude Code.
- No second state writer: the same code records state in both modes.

## Considered Options

- A `--passthrough` flag that records state and forwards stdin unchanged
- No chaining: users pick one renderer

## Decision Outcome

Chosen option: "a `--passthrough` flag", because it lets cc-statusline sit in front of another
renderer in a pipe:

```sh
cc-statusline --passthrough | other-statusline-tool
```

In [`src/main.rs`](../../src/main.rs) the flag takes the normal path up to recording state, then
writes the raw stdin bytes to stdout and returns before any rendering. Format arguments are
ignored in this mode.

The flag was part of the initial public commit (f31bb95, 2026-06-21); the reasoning beyond the
README section is not recorded.

### Consequences

- Good, because the MCP server gets fresh data with any renderer.
- Good, because state recording is the same code as in a normal render; there is nothing to keep
  in step.
- Good, because the downstream tool sees byte-identical input, not a re-serialised copy.
- Bad, because every statusline refresh starts two processes instead of one.

### Confirmation

[`tests/render.rs`](../../tests/render.rs) pins both behaviours:
`passthrough_returns_stdin_verbatim` and `passthrough_ignores_format_args`.

## Pros and Cons of the Options

### A `--passthrough` flag

- Good, because one flag, no new subcommand or file format.
- Bad, because a mode in which positional arguments silently do nothing.

### No chaining

- Good, because nothing to build.
- Bad, because the MCP server is only available to people who also use cc-statusline's
  rendering.

## More Information

- Example configuration: [README.md](../../README.md#using-a-different-statusline-renderer).
