# Architecture

The entry point to cc-statusline's architecture, in the twelve chapters of
[arc42](https://arc42.org/overview). A chapter whose content already lives elsewhere is a link to
that place ([0001](adr/0001-documentation-arc42-and-madr.md)); only what spans the repository and
has no other home is written here.

## 1. Introduction and goals

cc-statusline is the command Claude Code runs as its `statusLine.command`. It reads Claude Code's
statusline JSON from stdin, fills in the format strings given as arguments, and prints up to three
ANSI-styled lines. The same binary also serves the persisted numbers to Claude itself as an MCP
server (`cc-statusline mcp`). Installing and daily use: [README.md](../README.md). The quality
goals are in chapter 10.

## 2. Constraints

- Claude Code starts the command anew on every statusline refresh and passes one JSON document on
  stdin; nothing survives between runs except what the binary writes to disk
  ([0002](adr/0002-rust-binary.md), [0006](adr/0006-persisted-session-state.md)).
- The JSON's shape is Claude Code's and changes between its releases
  ([0004](adr/0004-tolerant-input.md)).
- The input does not carry everything shown: no cumulative token count, no auto-compact window
  ([0006](adr/0006-persisted-session-state.md), [0010](adr/0010-auto-compact-window-400k.md)).
  The window `/autocompact` saved is read from Claude Code's settings files instead
  ([0020](adr/0020-compact-window-from-claude-code-settings.md)).
- One binary for macOS, Linux and Windows, without a runtime
  ([0002](adr/0002-rust-binary.md), [0019](adr/0019-windows-msvc-only.md)).
- A public repository: no secrets, no private details.

## 3. Context and scope

| External system | What for | Record |
|---|---|---|
| Claude Code | Runs the statusline command with JSON on stdin; runs `cc-statusline mcp` as an MCP server | [0004](adr/0004-tolerant-input.md), [0013](adr/0013-mcp-server-in-the-binary.md) |
| git | Branch and diff counts for `%branch` / `%diff`, read by running `git` in the input's `cwd` | [`src/git.rs`](../src/git.rs) |
| Claude Code's settings files | The auto-compact window `/autocompact` saved, read from the project's `.claude/` and the user's config directory | [0020](adr/0020-compact-window-from-claude-code-settings.md) |
| The user's cache directory | `$XDG_CACHE_HOME/cc-statusline/sessions.json`, the persisted state | [0006](adr/0006-persisted-session-state.md) |
| GitHub Releases | Prebuilt binaries per platform | [0016](adr/0016-versionless-release-binaries-homebrew-tap.md) |
| Homebrew tap | Formula installing the prebuilt binary, bumped on each release | [0016](adr/0016-versionless-release-binaries-homebrew-tap.md) |
| Nix, Docker Hub | Flake package and OCI image | [0017](adr/0017-nix-flake-only-packaging.md) |
| Dependabot | Dependency updates, auto-merged within limits | [0018](adr/0018-dependabot-grouped-auto-merge.md) |

Inside the boundary: rendering, the state file and the MCP server. Outside: Claude Code's own
statusline settings, which the user writes in `settings.json`
([README](../README.md#wire-into-claude-code)).

## 4. Solution strategy

[0002](adr/0002-rust-binary.md) a native binary that starts fast on every refresh,
[0003](adr/0003-format-strings-as-arguments.md) the layout as format strings in the command line,
[0004](adr/0004-tolerant-input.md) missing or changed input renders empty instead of failing,
[0006](adr/0006-persisted-session-state.md) a small state file for what the input lacks,
[0013](adr/0013-mcp-server-in-the-binary.md) the same state served to Claude over MCP.

## 5. Building block view

Binary entry: [`src/main.rs`](../src/main.rs).

- [`format.rs`](../src/format.rs) - format parser and renderer. Grammar: `%name`,
  `%name:style[:style…]`, `%[style content]` span, `%%` literal, `\n` line split. Unknown tokens
  render `%name` verbatim with a stderr warning; missing data collapses one surrounding space so
  separators don't double up.
- [`tokens.rs`](../src/tokens.rs) - `Context::resolve(name, styles)`, the single dispatch from
  token names (short and long alias, e.g. `%m` / `%model`) to rendered strings. Works out the
  effective auto-compact window once per run.
- [`color.rs`](../src/color.rs) - ANSI codes and the global disable switch; honours `NO_COLOR`.
- [`bar.rs`](../src/bar.rs) - bar glyphs: 10 cells × 3 sub-levels (`░` → `▒` → `▓` → `█`); the
  used share drives the glyph, the expected share shows as a green ghost, over-curve is red.
- [`rate.rs`](../src/rate.rs) - rate-limit maths: used %, bar, Δ% against the linear expected
  curve, Δt against the expected remaining time, reset countdown
  ([0011](adr/0011-rate-limits-against-expected-curve.md)).
- [`peak.rs`](../src/peak.rs) - peak hours in US/Pacific, daylight-saving aware
  ([0012](adr/0012-peak-hours-filtered-tz-database.md)).
- [`context.rs`](../src/context.rs) - context-window bar and percentages, including the `_usable`
  variants against the budget before auto-compact
  ([0009](adr/0009-usable-context-33k-reserve.md), [0010](adr/0010-auto-compact-window-400k.md)).
- [`compact_window.rs`](../src/compact_window.rs) - parses `400k` / `1M` and resolves the
  configured auto-compact window: `--compact-window`, else `CC_STATUSLINE_COMPACT_WINDOW`, else
  `CLAUDE_CODE_AUTO_COMPACT_WINDOW`.
- [`claude_settings.rs`](../src/claude_settings.rs) - the auto-compact window `/autocompact`
  saved in Claude Code's settings files, for the input's model; used when `compact_window.rs`
  finds none ([0020](adr/0020-compact-window-from-claude-code-settings.md)).
- [`state.rs`](../src/state.rs) - the state file: per-session token and cost segments, the lowest
  usage since the last compaction, the configured compact window, the per-day cost ledger, opt-in
  pruning ([0006](adr/0006-persisted-session-state.md)).
- [`git.rs`](../src/git.rs) - `git rev-parse --abbrev-ref HEAD` and `git diff --numstat HEAD` in
  the input's `cwd`.
- [`input.rs`](../src/input.rs) - serde structs mirroring Claude Code's statusline JSON; every
  field optional ([0004](adr/0004-tolerant-input.md)).
- [`mcp.rs`](../src/mcp.rs) - the `cc-statusline mcp` stdio server with the read-only tools
  `context_usage`, `rate_limits` and `session_summary`
  ([0013](adr/0013-mcp-server-in-the-binary.md)).
- [`duration.rs`](../src/duration.rs) - milliseconds to `14m12s`.
- [`tests/render.rs`](../tests/render.rs) - end-to-end tests of the built binary
  ([0005](adr/0005-end-to-end-tests.md)); unit tests sit beside the code they test.
- [`docs/gen_svg.rs`](gen_svg.rs) - renders the README's preview, [`output.svg`](output.svg).

Working rules for changing any of it: [AGENTS.md](../AGENTS.md).

## 6. Runtime view

**A statusline refresh**

1. `parse_args`: each positional argument is one format line (at most three, `MAX_LINES`); flags
   `--no-color`, `--now`, `--prune`, `--compact-window`, `--passthrough`, `--debug`. `NOW` and
   `NO_COLOR` mirror their flags.
2. stdin is read into `input::Input`; missing or invalid JSON gives empty input, and tokens render
   empty.
3. The configured compact window is resolved: flag and environment variables
   (`compact_window::resolve`), else Claude Code's settings files
   (`claude_settings::auto_compact_window`). `state::record` folds the run into the state file:
   token and cost segments, the lowest usage of the current segment, the configured compact
   window, the day's cost.
4. With `--passthrough`, stdin is written back unchanged and the run ends
   ([0014](adr/0014-passthrough-for-other-renderers.md)).
5. `tokens::Context` pre-computes the rate-limit parts for the 5-hour and 7-day windows, git branch
   and diff, and the effective compact window.
6. Each format line is parsed into segments and rendered, resolving tokens through
   `Context::resolve`.
7. The lines are printed, with a trailing newline only when there is output.

**Claude asking for its own numbers**

Claude Code starts `cc-statusline mcp` once per session. Each tool call reads the state file and
answers from the session asked for, or the most recently updated one; it never sees live stdin.

## 7. Deployment view

Install channels and their commands: [README.md, "Install"](../README.md#install). Release
binaries, the Homebrew tap, the flake and the image are built by the workflows in
[`.github/workflows/`](../.github/workflows) ([0015](adr/0015-release-please-develop-master.md),
[0016](adr/0016-versionless-release-binaries-homebrew-tap.md),
[0017](adr/0017-nix-flake-only-packaging.md)).

**Trying a local build in Claude Code**

The statusline runs whichever `cc-statusline` comes first on `PATH`, not `target/release/`.

1. `cargo install --path . --force`, or copy `target/release/cc-statusline` over the installed
   binary.
2. On macOS, a binary copied over an existing one must be signed again
   (`codesign --force --sign - <path>`); otherwise the kernel kills it on start and the
   statusline goes blank. `cargo install` doesn't need this.
3. `which -a cc-statusline` shows which copy runs. A Homebrew copy usually comes first;
   `brew unlink cc-statusline` takes it off `PATH` until `brew link cc-statusline`.
4. `cc-statusline -V` and a piped sample (chapter 8) confirm the new build.

Windows builds: [README.md, "Windows build notes"](../README.md#windows-build-notes)
([0019](adr/0019-windows-msvc-only.md)).

## 8. Cross-cutting concepts

- **Token names**: every token has a short and a long alias; docs and help show both.
- **Tolerant input**: an absent value renders nothing and the space around it collapses
  ([0004](adr/0004-tolerant-input.md)).
- **Colour**: smart default styles per token, overridden by an explicit `:style`; `--no-color` or
  `NO_COLOR` turns all styling off.
- **Time**: `--now` / `NOW` fixes the clock for peak-hour and rate-limit maths, which tests rely on.
- **State**: one JSON file for all sessions, written only when something changed
  ([0006](adr/0006-persisted-session-state.md)).
- **Settings come from the input**: values such as the effort level are read from Claude Code's
  JSON, not from Claude Code's settings files. The one exception is the auto-compact window, which
  the input does not carry ([0020](adr/0020-compact-window-from-claude-code-settings.md)).

## 9. Architecture decisions

[`docs/adr/`](adr/README.md).

## 10. Quality requirements

1. **Fast on every refresh.** A native binary with no runtime start-up
   ([0002](adr/0002-rust-binary.md)).
2. **Never breaks the statusline.** Unknown or missing input renders empty, never an error
   ([0004](adr/0004-tolerant-input.md)).
3. **Numbers match Claude Code's.** The usable budget reaches 100% where Claude Code compacts
   ([0009](adr/0009-usable-context-33k-reserve.md), [0010](adr/0010-auto-compact-window-400k.md)).
4. **No runtime dependencies.** One file per platform
   ([0016](adr/0016-versionless-release-binaries-homebrew-tap.md)).
5. **Tested as it runs.** Behaviour is pinned through the built binary
   ([0005](adr/0005-end-to-end-tests.md)).

## 11. Risks and technical debt

| Risk | Record |
|---|---|
| Claude Code changes its statusline JSON; a renamed field renders empty until the structs follow | [0004](adr/0004-tolerant-input.md) |
| Without a saved `/autocompact` window, the auto-compact window is inferred; a system prompt over ~180k or a scheduled session needs `--compact-window` | [0010](adr/0010-auto-compact-window-400k.md) |
| Claude Code renames or moves `autoCompactWindow` in its settings; the window falls back to the default without a warning | [0020](adr/0020-compact-window-from-claude-code-settings.md) |
| Managed settings, `--settings` and Claude Code's `--autocompact` flag are not read, nor model aliases or provider IDs as settings keys; those setups need `--compact-window` | [0020](adr/0020-compact-window-from-claude-code-settings.md) |
| The 33k reserve is fitted to observations on 1M windows; 200k is assumed | [0009](adr/0009-usable-context-33k-reserve.md) |
| The MCP server's numbers are as old as the last statusline render | [0013](adr/0013-mcp-server-in-the-binary.md) |
| On macOS, a binary copied over another without re-signing is killed on start | chapter 7 |
| A Homebrew copy earlier on `PATH` hides a local build | chapter 7 |
| Image builds run only when started by hand; the tag trigger in `docker.yml` is commented out | [0017](adr/0017-nix-flake-only-packaging.md) |

## 12. Glossary

| Term | Meaning |
|---|---|
| Segment | The stretch of a conversation between two compactions (or cost resets); totals add the peaks of all segments |
| Usable budget | Tokens before Claude Code auto-compacts: the compact window minus a 33k reserve |
| Compact window | The context size Claude Code compacts against: the full window, or a lower one set by `/autocompact` or its 1M default |
| Expected curve | The linear share of a rate-limit window that would be used if usage were even over the window |
| Peak hours | The weekday window `%peak` marks, 5-11 AM US/Pacific |
| Passthrough | Running with `--passthrough` to record state while another tool renders the statusline |
