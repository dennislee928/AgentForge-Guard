# OpenSSF evidence

Evidence behind the answers for [project 18517](https://www.bestpractices.dev/en/projects/18517).
A control without evidence stays Unmet.

## OSPS Baseline v2026.08.28, Level 1

| Control | Requirement | Evidence |
|---|---|---|
| AC-01.01 | MFA for sensitive access | The owner confirmed on 2026-12-23 that MFA is enabled |
| AC-02.01 | Least privilege for new collaborators | GitHub requires an explicit invitation; a personal repository grants no access by default |
| AC-03.01 | No direct commits to the primary branch | `main` requires a pull request, administrators included |
| AC-03.02 | Primary branch protected from deletion | `main` blocks deletion and force pushes |
| BR-01.01 | CI metadata is sanitized | `crates/afg-cli/tests/workflow_security.rs` |
| BR-01.03 | Untrusted code gets no CI credentials | No `pull_request_target` or `workflow_run` triggers; publishing secrets are used only on tags and manual runs |
| BR-03.01 | Official URIs use encrypted channels | Repository, registries and release links are HTTPS |
| BR-03.02 | Distribution is authenticated | HTTPS, Sigstore bundles and build attestations on releases; npm provenance |
| BR-07.01 | No unencrypted secrets in version control | GitHub secret scanning and push protection are enabled |
| DO-01.01 | User guide | [README](../README.md) |
| DO-02.01 | Defect reporting guide | [Bug report form](../.github/ISSUE_TEMPLATE/bug_report.yml) |
| GV-02.01 | Public discussion | GitHub issues and pull requests |
| GV-03.01 | Contribution process | [CONTRIBUTING.md](../CONTRIBUTING.md) |
| LE-02.01 | Source license is OSI approved | MIT OR Apache-2.0 |
| LE-02.02 | Released assets license is OSI approved | MIT OR Apache-2.0; npm packages MIT |
| LE-03.01 | License file in the repository | [LICENSE](../LICENSE), [LICENSE-MIT](../LICENSE-MIT), [LICENSE-APACHE](../LICENSE-APACHE) |
| LE-03.02 | License ships with releases | Release archives include both license files; npm packages include `LICENSE` |
| QA-01.01 | Public repository at a static URL | <https://github.com/dennislee928/AgentForge-Guard> |
| QA-01.02 | Public change history | Git history |
| QA-02.01 | Direct dependencies listed | `Cargo.toml`, `package.json` |
| QA-04.01 | Other codebases documented | Not applicable: one repository |
| QA-05.01 | No generated executables in version control | No binary files are tracked |
| QA-05.02 | No unreviewable binaries in version control | No binary files are tracked |
| VM-02.01 | Security contacts | [SECURITY.md](../SECURITY.md) |
