# Security Policy

## Supported versions

`kyberlib-c` is an experimental preview, pre-1.0 and not independently
audited. It is not published to any package registry; each release is
a GitHub release with a source archive, checked as
[`docs/VERIFYING.md`](docs/VERIFYING.md) describes. Security fixes land
on `main` and in the next `0.0.x` version; older versions are not
supported.

| Version | Supported |
| :--- | :---: |
| `0.0.25` | Yes |
| `< 0.0.25` | No |

`kyberlib-c` 0.0.25 depends on `kyberlib` 0.0.25.

## Reporting a vulnerability

Do not open public issues for security bugs. Report a vulnerability
privately via
[GitHub Security Advisories](https://github.com/sebastienrousseau/kyberlib-c/security/advisories/new)
(the Security tab, then *Report a vulnerability*), with a description, the
affected version or commit, a reproducer, and the impact you assessed.

A vulnerability in the ML-KEM implementation itself belongs to `kyberlib`:
report it through
[kyberlib's advisories](https://github.com/sebastienrousseau/kyberlib/security/advisories/new).

## Response and disclosure

- Acknowledgement within 48 hours.
- Triage and severity within 7 days.
- Fix target within 30 days for critical issues.

Reports follow the coordinated disclosure process in
[kyberlib's security policy](https://github.com/sebastienrousseau/kyberlib/blob/main/SECURITY.md):
the fix ships first, then the advisory is published, with credit to the
reporter if they agree.

## Credit for reporters

Reporters are credited by the name or handle they choose, in the
published GitHub Security Advisory (as a credited finder) and in the
`CHANGELOG.md` entry of the release that carries the fix. A reporter who
prefers to stay anonymous is not named. Credit is offered whether or not
the report leads to a CVE.
