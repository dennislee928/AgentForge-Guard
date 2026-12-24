# Assurance case

Claim: **in managed mode (`afg run`), a command runs only as the policy
decides.** The claim does not extend to integration mode, or to agents that do
not use afg; see [security boundaries](docs/security-boundaries.md).

## Threats and trust boundaries

The attacker is the agent, or code it generated or fetched, possibly steered by
prompt injection. Assets, trust tiers and bypass classes are in the
[threat model](docs/threat-model.md).

| Boundary | Untrusted side | What crosses it, and the control |
|---|---|---|
| Agent to afg | argv and command strings | Normalized and judged by `afg-core`; unclassifiable input is never allowed |
| Repository to policy | `agentforge.yaml` | Schema validation; the trusted policy hash is pinned outside the workspace |
| afg to host | Spawned programs | Resolved executable, no implicit shell, allowlisted environment, hashes re-checked |
| afg to container | Untrusted code | No network, read-only root, dropped capabilities, filtered workspace copy |
| afg to remote backend | Network | HTTPS except loopback, signed requests |
| Output to audit log | Secrets in arguments | Redaction; output stored only as length and hash |

## Secure design principles

- **Fail-safe defaults:** unknown commands are denied ([ADR 0003](docs/adr/0003-fail-closed-normalization.md)).
- **Economy of mechanism:** one policy engine decides ([ADR 0002](docs/adr/0002-single-policy-engine.md)).
- **Complete mediation:** in managed mode every run is evaluated and audited.
- **Least privilege:** cleared environment and a restricted container ([ADR 0004](docs/adr/0004-docker-cli-no-socket.md)).
- **Separation of privilege:** approval comes from a terminal or a separate, bound, expiring token.
- **Open design:** the source, policies and threat model are public.

## Common implementation weaknesses

| Weakness | Countermeasure and evidence |
|---|---|
| Command injection | Structured argv only; adversarial tests and property tests |
| Path traversal and links | Canonicalization and protected-path checks, including hardlinks |
| Time of check to time of use | Hashes verified again before execution |
| Memory safety | Rust with `unsafe_code` forbidden |
| Malformed input | Schema validation, weekly fuzzing and property tests |
| Vulnerable dependencies | Lockfiles, Dependabot, cargo-deny, cargo-audit, OSV-Scanner |
| Source defects | clippy with warnings as errors, CodeQL |

## What this does not establish

No independent security review has taken place. The known limitations in
[security boundaries](docs/security-boundaries.md), including terminal approval
spoofing and local commands running with the user's privileges, stand.
