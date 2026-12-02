---
status: accepted
date: 2026-06-21
decision-makers: [D3strukt0r]
---

# Versioning and releases: release-please on master, develop as the integration branch

## Context and Problem Statement

cc-statusline is installed as a binary (release assets, Homebrew, Nix, cargo), so users need
numbered releases with a changelog. Writing version bumps, tags and changelog entries by hand is
easy to forget and to get inconsistent.

How are versions chosen, the changelog written and releases published?

## Decision Drivers

- Version and changelog derived from the commit history, not written by hand (README: Conventional
  Commits "for automated releases and changelog generation").
- A release is a deliberate step, separate from merging day-to-day work.
- A published release triggers the downstream builds (binaries, Homebrew tap).

## Considered Options

- release-please on `master`, with `develop` as the integration branch
- Manual versioning and tagging

## Decision Outcome

Chosen option: "release-please on `master`, with `develop` as the integration branch". Why
release-please over other release tools, and why two branches: not recorded.

- Work, including Dependabot updates ([0018](0018-dependabot-grouped-auto-merge.md)), lands on
  `develop`. A pull request from `develop` into `master` starts a release.
- [`.github/workflows/release.yml`](../../.github/workflows/release.yml) runs release-please on
  every push to `master`. It opens or updates a release pull request that bumps the version in
  `Cargo.toml` and the manifest and adds a [`CHANGELOG.md`](../../CHANGELOG.md) section; merging
  it tags and publishes the release.
- [`.github/release-please-config.json`](../../.github/release-please-config.json) holds the
  release type, tag format (no `v` prefix) and the changelog sections per commit type;
  [`.github/release-please-manifest.json`](../../.github/release-please-manifest.json) holds the
  last released version.
- release-please runs with the `GH_PAT` secret, because the built-in token "cannot trigger other
  workflows" (comment in `release.yml`), and the release has to trigger
  [0016](0016-versionless-release-binaries-homebrew-tap.md)'s artefact build.
- A second job amends the release commit to `github-actions[bot]`, because the action commits as
  the owner of the PAT and has no input to change the author (comment in `release.yml`).

### Consequences

- Good, because versions follow Conventional Commits: `feat` bumps minor, `fix` bumps patch.
- Good, because the changelog is generated and grouped by type; `chore` and `test` are hidden.
- Good, because merging to `develop` never releases; a release waits until someone opens the
  `develop` to `master` pull request.
- Bad, because a commit message that does not follow Conventional Commits is left out of the
  changelog and the version bump; nothing in CI checks the format.
- Bad, because a release needs two merges (`develop` into `master`, then the release pull
  request), and `master` collects merge commits that `develop` does not have.
- Bad, because the release workflow depends on a personal access token.

## Pros and Cons of the Options

### Manual versioning and tagging

- Good, because no tooling and no token.
- Bad, because version bump, changelog and tag are separate manual steps that drift.

## More Information

- The first release, 0.1.0 on 2026-06-21, was forced with a `Release-As: 0.1.0` footer in the
  initial commit.
- The `CHANGELOG.md` header following Keep a Changelog was added in 01901f4 (2026-06-21).
- release-please: https://github.com/googleapis/release-please
- Conventional Commits: https://www.conventionalcommits.org/
