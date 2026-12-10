# Initial n8n integration development dependency risk acceptance

Accepted: 2026-11-25. Scope: the initial integration publication, now
`n8n-nodes-agentforge-guard@0.1.2`. The planned 0.1.0 publication was stopped by a
workflow working-directory error before npm publication. The 0.1.1 local candidate
was never published remotely. Version 0.1.2 repairs
that invocation with the same integration behavior and accepted development
dependency tree. The failed `n8n-v0.1.0` tag and CI run `45824477593` are retained.

The owner explicitly accepted the known upstream development dependency risk in
this session: “accept but kept roll back option and logs”. This does not waive
the Rust workspace checks, functional tests, n8n lint or published-artifact audit.
It does not establish n8n verification, directory listing or stable Rust readiness.

## Findings and attempted remediation

The official stable development baseline is `@n8n/node-cli@0.58.6` and
`n8n-workflow@2.49.4`. Its dependency tree includes known advisories in glob,
minimatch, qs, stream-json, uuid and zod. The full npm report is committed as
`docs/n8n-development-audit.json`; the release workflow also stores its own report
and exit code as an artifact. npm may aggregate these as additional affected
parent packages. Counts can change as registries update their advisory data.

Zod's reported fix is 4.6.6 or later. Both the stable SDK and the tested newer
official SDK (`@n8n/node-cli@1.4.0`, `n8n-workflow@3.4.0`) require Zod 3 APIs.
Forcing Zod 4 made the real node-loading and lint tests fail at `z.string().ip()`.
The experiment was reverted. Forcing other transitive majors is also not a
supported publication solution: official n8n lint rejects package `overrides`.
No override, advisory suppression, scanner exclusion or weakened test is shipped.

The community node tarball has **no runtime dependencies**. n8n supplies its own
`n8n-workflow` peer. A production-only audit is a separate check and must pass.
This does not certify the n8n host's dependencies; operators must assess their
chosen n8n runtime independently. CI's pinned n8n 2.49.6 is a compatibility test
baseline, not a claim that the host is free of vulnerabilities.

## Release conditions and retained logs

- Rust fmt, clippy with denied warnings, workspace tests and cargo-deny pass.
- Official node build and lint pass; node, HTTP/Rust, exact tarball and real n8n
  runtime tests pass, including non-allow and error behavior.
- Linux Docker isolation checks pass on GitHub's runner.
- Production npm audit passes. The full development report remains visible.
- New advisory identities or increased severities beyond the committed accepted
  baseline stop publication and require further review. Registry errors also stop it.
- The existing Security workflow continues to scan all lockfiles and may remain
  failed for these accepted development advisories; never describe it as green.
- Publish through the independent integration tag with provenance. Retain the
  exact npm tarball, SHA-256 digest, registry metadata and GitHub Actions logs.

The core Rust release remains `1.0.0-rc.6`; no stable security-review exception is
granted. Source and integration publication do not republish that immutable core
version. Build the gateway from the integration tag.

## Rollback

Do not unpublish or delete an immutable release to hide its history. Use the
manual **Rollback n8n Community Node** GitHub workflow to deprecate the affected
version with an explanation. It validates the version and retains the registry
response as a workflow artifact. This workflow is prepared but not executed.

For a future release with a known-good predecessor, move npm's `latest` dist-tag
back to that exact verified version using `npm dist-tag add`, then reinstall
that version in n8n. The first published release has no predecessor: disable affected
workflows and uninstall the community package through n8n's Community Nodes UI.
Restore only after a corrected release has passed the same gates. Retain workflow
exports and audit evidence; removing this node must not enable bypass execution.

Review this acceptance at the next integration release or when n8n ships a
compatible remediation. It is not a permanent approval for future advisories.
