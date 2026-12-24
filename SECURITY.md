# Security Policy

AgentForge Guard sits between AI coding agents and the systems they act on,
so we take bypasses seriously.

## Reporting a vulnerability

**Please do not open a public issue.** Use GitHub's private vulnerability
reporting: [report a vulnerability](https://github.com/dennislee928/AgentForge-Guard/security/advisories/new).
Include:

- the afg version (`afg --version`), the OS and the Docker version;
- the policy, or a minimal policy that reproduces the problem;
- the exact argv and working directory;
- the expected and actual decision or behavior.

We aim to acknowledge reports within 3 business days.

## Disclosure and advisories

We coordinate disclosure with the reporter. We aim to fix critical and high
severity vulnerabilities within 14 days of confirming them, and medium severity
within 60 days. Once a fix is released, we publish a
[GitHub security advisory](https://github.com/dennislee928/AgentForge-Guard/security/advisories)
with the affected and fixed versions, request a CVE where it applies, note it in
[CHANGELOG.md](CHANGELOG.md) and credit the reporter unless they ask us not to.
Please allow up to 90 days before disclosing on your own.

## In scope

- Policy bypasses: a command classified as `allow` (or run locally) when it should be denied, routed or approval-gated.
- Protected-path bypasses: reading credentials through traversal, symlinks or option values.
- Sandbox escapes caused by afg's container configuration, or host data leaking into a snapshot.
- TOCTOU: executing content other than what was decided on.
- Secrets that reach audit logs despite `redactSecrets: true`, for a documented token format.
- Approval spoofing in ways other than the documented PTY limitation.

## Out of scope

- The limitations documented in [docs/security-boundaries.md](docs/security-boundaries.md), such as the PTY approval limitation and test code running with user privileges in T1, unless you show a practical improvement.
- Kernel or container-runtime escapes that afg's configuration does not cause.
- Agents that do not use afg.

## Review status

The threat model has had an **internal** red-team review (T13.2). It found and
fixed hardlink bypasses, unlisted secret stores, policy tampering, and
generated Claude settings that allowed edits to afg's own config. An
**independent external review is still pending**, and v1.0 will not be
declared production-ready without it.

## Supported versions

| Version | Security fixes |
|---|---|
| Latest release, and `main` | Yes |
| Any older release | No |

**Scope and duration:** a release is supported from its publication until the
next release is published. **End of support:** at that moment it stops
receiving security updates, without further notice; upgrade to the latest
release. [CHANGELOG.md](CHANGELOG.md) records upgrade impact.

To check a download, see [VERIFYING.md](VERIFYING.md).

## Dependency and code scanning policy

| Finding | Threshold |
|---|---|
| Known vulnerability in a dependency (SCA) | None unaddressed at merge or release: upgrade, or record why it does not apply |
| Malicious dependency | Never accepted |
| License not allowed by `deny.toml` | Blocks the change |
| Static analysis (SAST), critical or high | Fixed, or dismissed with a written reason, before merge |
| Static analysis, medium | Fixed or dismissed within 60 days |

"Addressed" means upgraded, or listed with a reason in the scanner's ignore
file and, for vulnerabilities, stated in [openvex.json](openvex.json). CI
checks dependencies on every pull request, and the release workflow runs
cargo-deny before building.
