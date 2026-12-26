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

## OSPS Baseline v2026.08.28, Level 2

| Control | Requirement | Evidence |
|---|---|---|
| AC-04.01 | CI permissions default to lowest | Workflows declare read-only permissions and raise them per job |
| BR-02.01 | Unique release version | Semantic version tags |
| BR-04.01 | Release change log | [CHANGELOG.md](../CHANGELOG.md), enforced by the release workflow |
| BR-05.01 | Standard dependency tooling | Cargo and pnpm with lockfiles |
| BR-06.01 | Signed releases | Sigstore bundles and a signed `SHA256SUMS`; the n8n release signs its `SHA256SUMS` |
| DO-06.01 | Dependency selection and tracking | [CONTRIBUTING.md](../CONTRIBUTING.md#dependencies) |
| DO-07.01 | Build instructions | [README](../README.md#development) |
| GV-01.01 | Members with access listed | [GOVERNANCE.md](../GOVERNANCE.md) |
| GV-01.02 | Roles documented | [GOVERNANCE.md](../GOVERNANCE.md) |
| GV-03.02 | Contribution requirements | [CONTRIBUTING.md](../CONTRIBUTING.md) |
| LE-01.01 | Contributor authorization per commit | DCO sign-off on every non-merge commit, checked by `.github/workflows/dco.yml`, a required check on `main` |
| QA-03.01 | Status checks before merge | Branch protection on `main` |
| QA-06.01 | Automated tests before acceptance | `.github/workflows/ci.yml` |
| SA-01.01 | Actors and actions | [Threat model](threat-model.md) |
| SA-02.01 | External interfaces | [README](../README.md#command-reference), [policy reference](policy-reference.md) |
| SA-03.01 | Security assessment | [Threat model](threat-model.md) |
| VM-01.01 | Disclosure policy with timeframe | [SECURITY.md](../SECURITY.md#disclosure-and-advisories) |
| VM-03.01 | Private reporting | [SECURITY.md](../SECURITY.md#reporting-a-vulnerability) |
| VM-04.01 | Vulnerability data published | [SECURITY.md](../SECURITY.md#disclosure-and-advisories) |

## OSPS Baseline v2026.08.28, Level 3

| Control | Evidence |
|---|---|
| AC-04.02 | Jobs declare only the permissions they use |
| BR-01.04 | Manual workflow inputs are validated and passed through `env` |
| BR-02.02 | Release asset names carry the version tag |
| BR-07.02 | [Secrets and credentials](../GOVERNANCE.md#secrets-and-credentials) |
| DO-03.01, DO-03.02 | [Verifying a release](../VERIFYING.md) |
| DO-04.01, DO-05.01 | [Supported versions](../SECURITY.md#supported-versions) |
| GV-04.01 | [Changing access](../GOVERNANCE.md#changing-access) |
| QA-02.02 | CycloneDX SBOM in each release |
| QA-04.02 | Not applicable: one repository |
| QA-06.02, QA-06.03 | [CONTRIBUTING.md](../CONTRIBUTING.md) |
| QA-07.01 | Branch protection requires one non-author approval; see [Reviews](../GOVERNANCE.md#reviews) |
| SA-03.02 | [Threat model](threat-model.md) |
| VM-04.02 | [openvex.json](../openvex.json) |
| VM-05.01, VM-05.02, VM-06.01 | [Scanning policy](../SECURITY.md#dependency-and-code-scanning-policy) |
| VM-05.03 | cargo-deny and OSV-Scanner are required checks on `main` |
| VM-06.02 | A ruleset blocks merges on CodeQL errors and high or higher security alerts |

## Best Practices Gold

| Criterion | Evidence |
|---|---|
| code_review_standards | [Code review](../CONTRIBUTING.md#code-review) |
| security_review | [Security review record](security-review.md) |
| build_reproducible | The `reproducible` job in [assurance.yml](../.github/workflows/assurance.yml) |
| test_invocation, test_continuous_integration | `cargo test --workspace`, run by [ci.yml](../.github/workflows/ci.yml) |
| test_statement_coverage90 | The `coverage` job in [assurance.yml](../.github/workflows/assurance.yml) fails below 90% of lines |
| test_branch_coverage80 | The `branch-coverage` job reports it (82.84% on 2026-12-26); no threshold is enforced |
| copyright_per_file, license_per_file | SPDX headers and [REUSE.toml](../REUSE.toml), checked by `reuse lint` in [ci.yml](../.github/workflows/ci.yml) |
| small_tasks | Issues labeled [good first issue](https://github.com/dennislee928/AgentForge-Guard/labels/good%20first%20issue) |
