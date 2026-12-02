---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# What the tests pin down: the binary end to end, stdin to stdout

## Context and Problem Statement

The binary's interface is narrow: JSON on stdin, format strings as arguments, a few flags and
environment variables, lines on stdout. Behind it sit a parser, a token resolver, bar and rate
math, and a state file. Which level should the tests target so that a refactor inside does not
break them, but a change users would see does?

## Decision Drivers

- The output for a given input and arguments is the contract ("that's the contract",
  [`AGENTS.md`](../../AGENTS.md)).
- Time and persistence must be deterministic in tests.
- Other drivers: not recorded.

## Considered Options

- End-to-end tests against the built binary, unit tests only for state
- Unit tests per module

## Decision Outcome

Chosen option: "End-to-end tests against the built binary, unit tests only for state", because
what users depend on is the rendered output, not the internal functions.

- [`tests/render.rs`](../../tests/render.rs) spawns the built binary, pipes a JSON fixture to
  stdin with the format arguments, and asserts stdout. Time is fixed through `NOW`, colours are
  off through `NO_COLOR` unless a test checks them, and tests that touch state use a temporary
  `XDG_CACHE_HOME`.
- [`src/state.rs`](../../src/state.rs) has unit tests for persistence (segments, the cost
  ledger, pruning, schema compatibility), with `TZ=UTC` pinned so day keys are deterministic.
- A new token gets a JSON fixture in `tests/render.rs` when it is non-trivial.

### Consequences

- Good, because internals can be rearranged freely as long as the output stays the same.
- Good, because the tests document the format syntax by example.
- Bad, because each case spawns a process, slower than calling a function.
- Bad, because a failing case names the output, not the module that produced it.

### Confirmation

The `Test` step in [`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) runs
`cargo test` on every push to `master` and `develop` and on every pull request.

## Pros and Cons of the Options

### End-to-end tests against the built binary

- Good, because they test exactly what Claude Code runs.
- Bad, because process start-up per case.

### Unit tests per module

- Good, because fast, and a failure points at one function.
- Bad, because they pin internal signatures, so a refactor rewrites tests that guarded no visible
  behaviour.

## More Information

- Common commands, including running a single test: [`AGENTS.md`](../../AGENTS.md)
