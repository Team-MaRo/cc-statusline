---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Configuring the statusline: format strings as positional arguments

## Context and Problem Statement

The statusline shows a user-chosen mix of model, context, rate limits, git, cost and timing, on
up to three lines, with colours. Claude Code only stores one command string in
`statusLine.command`. Where should the layout be described, and in what form?

## Decision Drivers

- The layout lives in `settings.json` as format strings, not in a TUI or a separate JSON config
  (the reason recorded in [0002](0002-rust-binary.md)).
- Other drivers: not recorded.

## Considered Options

- Format strings as positional arguments
- A config file read by the binary
- A TUI that writes a config file

## Decision Outcome

Chosen option: "Format strings as positional arguments", because it keeps the whole layout in the
command line in `settings.json`.

- Each positional argument is one output line, at most three (`MAX_LINES` in
  [`src/main.rs`](../../src/main.rs)); a literal `\n` inside an argument also splits.
- The grammar, parsed in [`src/format.rs`](../../src/format.rs): `%name`,
  `%name:style[:style…]`, `%[style content]` for a styled span, `%%` for a literal `%`.
- Every token has a short and a long alias (`%m` / `%model`), resolved in
  [`src/tokens.rs`](../../src/tokens.rs).
- Zero arguments print nothing: the user picks every token, there is no default layout.

### Consequences

- Good, because one file (`settings.json`) holds the complete statusline, and copying the command
  copies the layout.
- Good, because short aliases keep long layouts readable on one line; long aliases explain
  themselves.
- Bad, because shell quoting applies: on Windows, `cmd` does not treat `'` as a delimiter, so the
  arguments need escaped double quotes (described in [`README.md`](../../README.md)).
- Bad, because adding a token touches four places (tokens, help, README, tests), listed in
  [`AGENTS.md`](../../AGENTS.md).

### Confirmation

`multi_arg_lines`, `max_3_lines`, `multiline_backslash_n`, `literal_percent_escape`,
`group_span_renders_literal_and_nested_token` and `zero_args_no_output` in
[`tests/render.rs`](../../tests/render.rs).

## Pros and Cons of the Options

### A config file read by the binary

- Good, because no shell quoting, and room for comments.
- Bad, because the layout lives outside `settings.json`, in a second file to keep in sync.

### A TUI that writes a config file

- Good, because the layout can be arranged without learning a syntax.
- Bad, because a TUI plus its config file is what D3strukt0r moved away from in
  [0002](0002-rust-binary.md).

## More Information

- Token reference: [`README.md`](../../README.md#tokens)
