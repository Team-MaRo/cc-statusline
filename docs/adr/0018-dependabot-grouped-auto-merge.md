---
status: accepted
date: 2026-06-22
decision-makers: [D3strukt0r]
---

# Keeping dependencies current: Dependabot grouped by ecosystem, minor and patch auto-merged

## Context and Problem Statement

The project depends on crates, GitHub Actions and dev container features, each of which updates
on its own schedule. Reviewing and merging one pull request per update by hand is a weekly chore
for a small project, and skipping it lets the dependencies age.

How are dependency updates proposed and merged?

## Decision Drivers

- Updates arrive on a fixed schedule and land on `develop`, the integration branch of
  [0015](0015-release-please-develop-master.md).
- Few pull requests per week.
- Updates that should not break anything merge without a person, once CI passes.
- Branch protection with code-owner review stays in force for those merges.

## Considered Options

- Dependabot, grouped per ecosystem, minor and patch updates auto-merged
- Dependabot with one pull request per dependency, merged by hand

## Decision Outcome

Chosen option: "Dependabot, grouped per ecosystem, minor and patch updates auto-merged". Grouping
was added in a83dd71 ("fix(ci): group dependabot updates by ecosystem", 2026-06-22); why minor and
patch are the auto-merge boundary: not recorded.

- [`.github/dependabot.yml`](../../.github/dependabot.yml) checks `github-actions`,
  `devcontainers` and `cargo` weekly, targets `develop`, and groups each ecosystem into one pull
  request. The cargo group takes only minor and patch updates, so a major crate update comes as
  its own pull request.
- [`.github/workflows/dependabot-automerge.yml`](../../.github/workflows/dependabot-automerge.yml)
  acts only on Dependabot's pull requests whose update type is semver minor or patch. It approves
  with the `GH_PAT` secret and enables auto-merge with the workflow's own token.
- The approval comes from a bot user in the `@Team-MaRo/CI` team, which
  [`.github/CODEOWNERS`](../../.github/CODEOWNERS) lists as a co-owner of the files Dependabot
  changes, "so the bot's auto-approval satisfies the code-owner requirement" (comment there).

### Consequences

- Good, because one pull request per ecosystem per week instead of one per dependency.
- Good, because minor and patch updates merge once CI is green, with branch protection intact.
- Good, because major updates wait for a person.
- Bad, because a grouped pull request with one failing update blocks the others in the group.
- Bad, because the approval needs a personal access token of a bot user.
- Bad, because GitHub's "Automatically delete head branches" left a merged Dependabot branch
  behind in 3 of 30 merged pull requests (observed 2026-12-02), apparently when several merged
  within minutes. They were deleted by hand; a scheduled cleanup was declined by D3strukt0r on
  2026-12-02.

### Confirmation

[`.github/workflows/dependabot-validate.yml`](../../.github/workflows/dependabot-validate.yml)
validates `dependabot.yml` on every change to it and comments the result on the pull request.

## Pros and Cons of the Options

### One pull request per dependency, merged by hand

- Good, because every update is looked at, and a failing one blocks nothing else.
- Bad, because several pull requests a week to review and merge.

## More Information

- Dependabot groups: https://docs.github.com/en/code-security/dependabot/dependabot-version-updates/configuration-options-for-the-dependabot.yml-file#groups
- `dependabot/fetch-metadata` provides the update type the workflow checks:
  https://github.com/dependabot/fetch-metadata
