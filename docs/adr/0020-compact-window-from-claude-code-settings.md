---
status: accepted
date: 2026-12-03
decision-makers: [D3strukt0r]
---

# A per-model `/autocompact` window: read it from Claude Code's settings files

## Context and Problem Statement

[0010](0010-auto-compact-window-400k.md) defaults 1M windows to a 400k compact window and takes an
explicit window from `--compact-window`, `CC_STATUSLINE_COMPACT_WINDOW` or
`CLAUDE_CODE_AUTO_COMPACT_WINDOW`. All three apply to every model. Claude Code's `/autocompact`
saves its choice per model, and the statusline input has no field for it.

Evidence, dated 2026-12-03: with `/autocompact` set to 1m on one model, Claude Code wrote
`modelSettings.<model id>.autoCompactWindow: 1000000` to the user settings file, while the
statusline showed `577k/367k (157%)` for that session. Another model stayed on auto, so a single
`--compact-window 1M` would have been wrong for it.

How should the statusline learn a window that `/autocompact` set for one model?

## Decision Drivers

- After `/autocompact`, `%cpu` / `%ctpu` should match Claude Code without further configuration.
- A window set for one model must not apply to another.
- An explicit flag or environment variable keeps the last word, as in
  [0010](0010-auto-compact-window-400k.md).
- A missing, unreadable or changed settings file must not break the statusline
  ([0004](0004-tolerant-input.md)).
- Tests must not depend on the developer's own Claude Code settings
  ([0005](0005-end-to-end-tests.md)).

## Considered Options

- Flag and environment variables only
- A per-model flag
- Read Claude Code's settings files

## Decision Outcome

Chosen option: "Read Claude Code's settings files", because it is the only option that follows
`/autocompact` per model without the user restating it. Further reasons: not recorded.

The lookup is in [`src/claude_settings.rs`](../../src/claude_settings.rs), wired in
[`src/main.rs`](../../src/main.rs) after `compact_window::resolve`:

- Order, first hit wins: `--compact-window`, `CC_STATUSLINE_COMPACT_WINDOW`,
  `CLAUDE_CODE_AUTO_COMPACT_WINDOW`, the settings files, the default of
  [0010](0010-auto-compact-window-400k.md).
- Files, highest first: `<project>/.claude/settings.local.json`, `<project>/.claude/settings.json`,
  then `settings.json` in the user's config directory (`CLAUDE_CONFIG_DIR`, else `~/.claude`).
  The project is the input's `workspace.project_dir`, else its `cwd`, and only an absolute path;
  the process's own working directory is never used.
- In one file, the `modelSettings` entry for the input's `model.id` beats the top-level
  `autoCompactWindow`. The first file that sets either decides, and the search stops there.
- A key matches the model when it equals `model.id` without a trailing `[…]` (such as `[1m]`),
  or when `model.id` is the key plus an 8-digit date suffix.
- A number of at least Claude Code's 100k minimum is the window (clamped to the context size like
  any explicit window); `"auto"` decides for the default; any other value counts as unset. A
  missing or unparsable file is skipped.
- The window found is saved with the session like the flag's, so the MCP server
  ([0013](0013-mcp-server-in-the-binary.md)) uses it without knowing the model.

Precedence as Claude Code's documentation states it, read on 2026-12-03
([model configuration](https://code.claude.com/docs/en/model-config),
[settings](https://code.claude.com/docs/en/settings)):

- The per-model value beats the top-level key in the same file.
- Scopes, highest first: managed, command line, project local, shared project, user.
- `CLAUDE_CODE_AUTO_COMPACT_WINDOW` beats the `--autocompact` launch flag, which beats settings.
- "Claude Code writes each entry under the model's canonical name, such as `claude-opus-5-5`, and
  matches that model's alias, date-suffixed, `[1m]`, and recognized provider-specific IDs to the
  same entry."

The documentation states no rule for this key across files. The `/autocompact` text says a
higher scope that "sets its own window for that model or for every model" keeps its window; the
lookup follows that, so a higher file's top-level key beats a lower file's per-model entry.

Not read, on purpose: managed settings and `--settings`. Remote-managed and MDM policies cannot be
read from disk, so managed support would stay partial, and the system path cannot be isolated in
tests. `--compact-window` covers those setups, as it covers Claude Code's `--autocompact` flag.

### Consequences

- Good, because `/autocompact` on one model shows up in the statusline for that model only, with
  no change to the statusline command.
- Good, because the flag and both environment variables keep their meaning and precedence.
- Bad, because the statusline depends on a settings key it does not own: a renamed or moved
  `autoCompactWindow` falls back to the default without a warning.
- Bad, because model aliases and provider-specific IDs as `modelSettings` keys are not matched,
  and managed settings, `--settings` and `--autocompact` are not seen; those need
  `--compact-window`.
- Bad, because every render reads up to three small files.

### Confirmation

[`tests/render.rs`](../../tests/render.rs): `settings_per_model_window_applies_to_that_model_only`,
`settings_top_level_window_applies_to_any_model`,
`settings_per_model_beats_top_level_in_same_file`, `settings_files_in_scope_order`,
`settings_higher_file_top_level_beats_lower_file_per_model`,
`settings_auto_in_higher_file_stops_the_search`, `settings_lose_to_env_vars_and_flag`,
`settings_match_variant_and_dated_model_ids`, `settings_ignore_small_values_and_broken_files` and
`settings_without_project_dir_read_user_file_only`; every helper there points `CLAUDE_CONFIG_DIR`
at an empty directory. Unit tests in `src/claude_settings.rs`:
`model_matches_canonical_variant_and_dated_ids`, `model_does_not_match_other_versions_or_aliases`,
`window_values`, `per_model_beats_top_level_in_one_file` and
`invalid_per_model_value_falls_back_to_top_level`.

## Pros and Cons of the Options

### Flag and environment variables only

- Good, because nothing outside the input and the command line is read.
- Bad, because one value applies to every model, so a per-model `/autocompact` choice is either
  missed or wrongly applied to the other models.
- Bad, because every `/autocompact` change has to be repeated in the statusline command.

### A per-model flag

- Good, because nothing outside the input and the command line is read.
- Good, because it can tell models apart.
- Bad, because the user still restates each `/autocompact` change, once per model.

### Read Claude Code's settings files

- Good, because it follows `/autocompact` and the `/config` row without configuration.
- Bad, because it reads files whose format Claude Code may change, and covers only the scopes on
  disk.

## More Information

- Claude Code model configuration: https://code.claude.com/docs/en/model-config
- Claude Code settings: https://code.claude.com/docs/en/settings
