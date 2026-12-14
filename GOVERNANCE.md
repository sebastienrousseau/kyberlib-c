<!-- SPDX-FileCopyrightText: 2026 Sebastien Rousseau -->
<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# Governance

Sebastien Rousseau maintains `kyberlib-c` and decides what ships. Anyone
may propose a change by opening an issue or a pull request. Decisions are
made in pull requests.

## Roles and responsibilities

| Role | Held by | Responsible for |
| :--- | :--- | :--- |
| Project lead | Sebastien Rousseau ([@sebastienrousseau](https://github.com/sebastienrousseau)) | Reviewing and merging pull requests, cutting and signing releases, responding to vulnerability reports under [`SECURITY.md`](SECURITY.md), keeping Dependabot alerts at zero, and deciding scope |
| Contributor | Anyone opening an issue or a pull request | The change they propose, the tests that go with it, and a `Signed-off-by:` line on every commit ([`CONTRIBUTING.md`](CONTRIBUTING.md)) |
| Agent | AI assistants working for the project lead | Preparing branches, commits and pull requests under [`AGENTS.md`](AGENTS.md), attributed with an `Assisted-by:` trailer; they never merge, tag or publish |

There is no separate reviewer, release-manager or security-officer role,
because there is one maintainer. Where a document in this repository
names a responsibility, the project lead holds it.

## Decision making

Changes arrive as pull requests. The project lead merges one once the
required CI checks pass and it meets the review standards in
[`CONTRIBUTING.md`](CONTRIBUTING.md#code-review-standards).
Disagreements are settled in the pull request or in the issue that
prompted it. There is no voting procedure, because there is no second
voter: see [Bus factor](#bus-factor).

`main` is protected: every change lands through a pull request, the rule
applies to administrators too, commits must be signed, the required
checks must pass on an up-to-date branch, review conversations must be
resolved, and force pushes and deletion are blocked. The protection
requires zero approving reviews, because one maintainer cannot give an
independent one.

## Bus factor

**The bus factor of this project is one.** One person has commit access,
merges changes and signs releases. That is a fact, not a goal.

The mitigations are the ones open to a single-maintainer project:

- Everything needed to build and test is in the repository. `make build`,
  `make test`, `make lint`, `make coverage` and `make miri` run what CI
  runs, on any machine with a Rust toolchain.
- The licence is Apache-2.0 OR MIT, so a fork needs no permission.
- Commits on `main` must be signed, and release tags are signed
  annotated tags (`v<VERSION>`), so a successor can establish what
  shipped and who signed it. The signing keys are published in
  [`KEYS.asc`](KEYS.asc).
- The ML-KEM implementation lives in
  [`kyberlib`](https://github.com/sebastienrousseau/kyberlib); this
  repository is a thin C ABI over it, small enough to read in one sitting.

## Access continuity

| Asset | Who holds it | If they are unavailable |
| :--- | :--- | :--- |
| GitHub repository | Project lead | The repository is public; anyone may fork it and continue under the licence |
| Commit and tag signing keys | Project lead | A successor signs with their own key and publishes it; past commits and tags stay verifiable against [`KEYS.asc`](KEYS.asc) |
| Package registries | Nobody | `kyberlib-c` is not published to any registry, so there is no registry account to hand over |
| Private vulnerability reports | Project lead, via GitHub Security Advisories | Reports about the ML-KEM implementation go to [kyberlib](https://github.com/sebastienrousseau/kyberlib/security/advisories/new), as [`SECURITY.md`](SECURITY.md) says |

If the project lead becomes unavailable for an extended period, the
honest expectation is that this repository stops receiving updates. The
public history, the signed commits and tags, and the documentation are
enough for someone else to take it up, and the licence permits it.

When a second maintainer joins, they will be added to `KEYS.asc`, to the
repository's collaborators and to [`SECURITY.md`](SECURITY.md) in one
recorded change, and branch protection will then require one approving
review.

## Becoming a maintainer

The project would benefit from a second maintainer. A contributor who
lands several substantive changes and wants commit access should open an
issue asking for it.

## Conduct

Participation is governed by [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
