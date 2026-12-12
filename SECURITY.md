# Security Policy

## Supported versions

`kyberlib-c` is an experimental preview, pre-1.0 and not independently
audited. It has no published release yet. Security fixes land on `main`
and in the next `0.0.x` version; older versions are not supported.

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
