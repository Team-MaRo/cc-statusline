---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Changes in Claude Code's statusline JSON: tolerant input, missing data renders empty

## Context and Problem Statement

The binary's input is a JSON document that Claude Code writes and changes on its own schedule:
fields appear in newer versions (rate limits, effort, context-window details), some are only sent
in some sessions, and a manual run may pipe in nothing at all. A statusline that fails prints
nothing, or an error, in the place the user looks at all the time.

How should the binary react to input it does not expect?

## Decision Drivers

- Tolerate shape changes in the input (stated in [`AGENTS.md`](../../AGENTS.md)).
- Missing or invalid JSON is non-fatal (stated in [`AGENTS.md`](../../AGENTS.md)).
- Reasons beyond these two: not recorded.

## Considered Options

- Tolerant input: every field optional, failures degrade to empty output per token
- Strict input: a schema mismatch or a parse error is an error

## Decision Outcome

Chosen option: "Tolerant input", because the binary must keep rendering whatever part of the
statusline it still has data for.

- Every field in [`src/input.rs`](../../src/input.rs) is an `Option`.
- Invalid or missing JSON is parsed with `unwrap_or_default` in
  [`src/main.rs`](../../src/main.rs) into an empty `Input`; tokens then render empty.
- An unknown token renders verbatim (`%name`) with a warning on stderr, so a typo is visible
  without breaking the line.
- A token whose data is missing collapses one surrounding space, so separators do not double up
  ([`src/format.rs`](../../src/format.rs)).

### Consequences

- Good, because a new or removed field in Claude Code does not blank the statusline.
- Good, because the rest of a line still renders when one token has no data.
- Bad, because a renamed field fails silently: its token just renders empty.
- Bad, because invalid JSON is indistinguishable from an empty session in the output;
  `--debug` dumps the input to stderr to tell them apart.

### Confirmation

[`tests/render.rs`](../../tests/render.rs): `unknown_token_verbatim`,
`empty_token_collapses_space`, `empty_token_between_space_separators_collapses_once` and
`rate5h_missing_renders_empty_bar`; most cases feed `{}` as input.

## Pros and Cons of the Options

### Tolerant input

- Good, because the statusline degrades token by token instead of as a whole.
- Bad, because schema drift has to be noticed by looking at the output.

### Strict input

- Good, because a schema change is reported at once.
- Bad, because the report lands in the statusline, replacing everything the user wanted to see.

## More Information

- Claude Code statusline input: https://code.claude.com/docs/en/statusline
