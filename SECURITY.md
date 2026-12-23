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

Only the latest release and `main` receive security fixes. Older releases
stop receiving them as soon as a newer release is published.
