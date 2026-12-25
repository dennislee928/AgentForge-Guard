# Governance

## Members with access to sensitive resources

| Member | Role | Access |
|---|---|---|
| [@dennislee928](https://github.com/dennislee928) | Owner and maintainer | Repository administration, Actions secrets, releases, package publishing, private vulnerability reports |
| [@sadoteddy](https://github.com/sadoteddy) | Backup maintainer | Repository write access (issues, pull requests, version tags); crates.io owner of all five crates; npm owner of `agentforge-guard-win32-x64` |
| [@killinger-dev](https://github.com/killinger-dev) | Backup maintainer | Repository write access (issues, pull requests, version tags). Added 2026-12-25; the owner confirmed multi-factor authentication that day |

## Continuity

Three people have write access, so if any one of them is unavailable the other
two can still manage issues, approve each other's pull requests, merge them, and
push a version tag, which runs the release workflow. The backup maintainers can
do this without the owner.

Not yet covered:

- Only the owner can change repository settings or replace Actions secrets. If a
  registry token expires while the owner is unavailable, CI cannot publish.
  `@sadoteddy` can still manage the published crates directly.
- npm ownership of five of the six packages is waiting for the invitations to be
  accepted.

## Roles and responsibilities

- **Backup maintainer:** keeps the project running when the owner cannot.
- **Maintainer:** reviews and merges pull requests, cuts releases, handles
  vulnerability reports, manages access and dependencies.
- **Contributor:** anyone who opens an issue or pull request. Contributors
  follow [CONTRIBUTING.md](CONTRIBUTING.md) and have no write access.

## Decisions

The maintainer decides, after discussion in the issue or pull request.
Significant design changes are recorded as an ADR in `docs/adr/`. Authorization
behavior changes need tests that show the old and new decision.

## Reviews

Every pull request into `main` needs the required checks and an approving review
from someone other than its author. This also applies to administrators.

## Changing access

Access is granted by explicit invitation with the least privilege the role
needs, and removed when the role ends. This file is updated in the same change.

Before anyone receives write access or more, the owner reviews who they are,
why they need it, that their GitHub account uses multi-factor authentication,
and the least role that suffices. The decision is recorded in this file.

## Secrets and credentials

- **What exists:** registry publishing tokens (`CARGO_REGISTRY_TOKEN`,
  `NPM_TOKEN`) and GitHub's per-run token. Release signing is keyless.
- **Storage:** GitHub Actions secrets only, never in the repository. Secret
  scanning with push protection is enabled.
- **Access:** only publishing jobs read registry tokens; the owner manages them.
- **Rotation:** at least yearly, when someone with access leaves, and at once on
  suspected exposure, revoking the old value first.
