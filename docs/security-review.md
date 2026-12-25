# Security review record

## Internal red-team review (T13.2)

- **When:** before `v1.0.0-rc.1`, November 2026.
- **Who:** the maintainer's side, using an AI coding agent. It was **not**
  independent of the authors.
- **Considered:** the security requirements and boundaries in the
  [threat model](threat-model.md) and [security boundaries](security-boundaries.md).
- **Findings, all fixed with regression tests:**
  - hardlinks could bypass protected paths;
  - some secret stores were not listed as protected;
  - the policy file could be tampered with (now caught by trust pinning);
  - generated Claude settings allowed edits to afg's own configuration.

## Still open

An **independent external review** has not happened. It remains a release blocker
for `v1.0.0`; see [SECURITY.md](../SECURITY.md#review-status).
