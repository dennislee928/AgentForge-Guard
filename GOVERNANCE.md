# Governance

## Members with access to sensitive resources

| Member | Role | Access |
|---|---|---|
| [@dennislee928](https://github.com/dennislee928) | Owner and maintainer | Repository administration, Actions secrets, releases, package publishing, private vulnerability reports |
| [@sadoteddy](https://github.com/sadoteddy) | Backup maintainer | Repository write access: issues, pull requests, version tags |

## Continuity

If the owner is unavailable, the backup maintainer can manage issues, merge
pull requests that pass the required checks, and push a version tag, which runs
the release workflow.

Not yet covered: the backup maintainer cannot change repository settings or
replace Actions secrets, and does not yet have package registry ownership.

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

## Changing access

Access is granted by explicit invitation with the least privilege the role
needs, and removed when the role ends. This file is updated in the same change.
