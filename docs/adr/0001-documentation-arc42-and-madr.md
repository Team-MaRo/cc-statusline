---
status: proposed
date: 2026-12-02
decision-makers: [D3strukt0r]
---

# Where documentation goes: arc42 overview and MADR records

## Context and Problem Statement

Until December 2026 this repository documented itself in two files: `README.md` for installing,
wiring into Claude Code and the token reference, and `AGENTS.md` for commands, the module map and
the architecture. Reasons lived in commit bodies and code comments, if anywhere - why the usable
context budget had changed three times, for example, was only in `git log`.

How should the documentation be arranged so that the same kind of content is in the same place,
reasons survive, and a fact is written once?

## Decision Drivers

- Agents read the documentation before every change; a fixed outline tells them where to look.
- A known, documented template over one of our own.
- A value written twice drifts; it should have one home and be linked from everywhere else.

## Considered Options

- arc42 overview plus MADR records
- `README.md` and `AGENTS.md` as on 2026-12-01, with the architecture inside `AGENTS.md`
- Free-form files under `docs/` as needed

## Decision Outcome

Chosen option: "arc42 overview plus MADR records", D3strukt0r's requirement on 2026-12-02,
because arc42's chapters give every kind of content a place and MADR keeps each decision with its
alternatives.

- [`docs/architecture.md`](../architecture.md) is the overview in arc42's twelve chapters. A
  chapter whose content lives elsewhere is a link.
- Decisions are records in this directory, following the rules and template in
  [README.md](README.md).
- A value (a constant, a default, a target list) lives only in the file that applies it; prose
  links that file.
- [`README.md`](../../README.md) is for installing and use, [`AGENTS.md`](../../AGENTS.md) for
  working rules.

### Consequences

- Good, because the reason behind a behaviour is written down with what it was weighed against.
- Good, because a value changes in one file only.
- Bad, because a document read on its own says less: details are a link away.

## Pros and Cons of the Options

### `README.md` and `AGENTS.md` as on 2026-12-01

- Good, because two files, nothing new to learn.
- Bad, because `AGENTS.md` mixes working rules with architecture, and decisions have no place for
  their alternatives.

### Free-form files under `docs/`

- Good, because nothing to learn.
- Bad, because every file has its own order.

## More Information

- arc42: https://arc42.org/overview
- MADR: https://adr.github.io/madr/
