# Roadmap: 2027

What the project intends to do and not do through December 2027. It states
direction, not dated promises. Task-level history is in [docs/plan.md](docs/plan.md).

## Intends to do

- Obtain an independent external security review and address its findings.
- Release 1.0 after that review; not before.
- Fix policy bypasses and sandbox escapes ahead of features (see [SECURITY.md](SECURITY.md)).
- Keep the Claude Code and Codex adapters working with current agent releases.
- Share maintenance with a second maintainer (see [GOVERNANCE.md](GOVERNANCE.md)).
- Reach the OpenSSF Best Practices Silver badge and raise the Scorecard score.

## Does not intend to do

- Treat argv matching or prompt instructions as security boundaries.
- Add authorization logic outside `afg-core` (ADR 0002).
- Ship an MCP server (ADR 0005).
- Ship a native helper or Mojo plugin without the evidence ADR 0007 asks for.
- Mount the Docker socket or `$HOME` into a sandbox, or run through an implicit shell.
