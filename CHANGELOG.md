# AgentForge Guard changelog

These notes cover the initial source snapshot and the 1.0.0 release candidates. Dates are in UTC. The release candidates are intended for evaluation. See the [security policy](SECURITY.md) for review status and reporting instructions.

## [v1.0.0-rc.8](https://github.com/dennislee928/AgentForge-Guard/releases/tag/v1.0.0-rc.8) · 2027-01-02

The Cloudflare endpoint check now examines the whole host. Before, an address such as `http://127.0.0.1:80@remote.example/` passed as loopback, so a trusted policy containing it would have sent commands and workspace snapshots to a remote host without encryption. An `https://` address with an invalid port was also accepted, and requests then went to port 443; one with an empty host was accepted too, although it names no server. The backend client also no longer follows redirects.

**Upgrade impact.** A Cloudflare endpoint that contains credentials, has an empty host or an invalid port, or answers with a redirect is refused. Configure the final `https://` address instead.

`afg gateway --listen` now refuses addresses other than loopback, because the gateway serves plain HTTP.

**Upgrade impact.** A setup where a proxy or container connects to the gateway over a network interface stops working. Run the TLS proxy on the same host as the gateway or in the same network namespace. See [the n8n API notes](docs/n8n-api.md).

Source files now carry SPDX license and copyright headers, checked in CI. The development tools of the n8n package no longer have known vulnerabilities; the published packages never contained them.

## [v1.0.0-rc.7](https://github.com/dennislee928/AgentForge-Guard/releases/tag/v1.0.0-rc.7) · 2026-12-24

`afg gateway` serves an authenticated HTTP API that only evaluates commands, for workflow integrations such as the n8n community node. It listens on loopback by default and needs the hash of the policy the operator reviewed.

The composite GitHub Action now passes its inputs to the shell through environment variables, so an input can no longer be run as script text. Actions, release tools and the Cloudflare adapter base image are pinned. Releases add the build provenance bundle as an `.intoto.jsonl` asset and run the dependency policy check before building.

This release also adds documentation on release verification, security support, governance and the assurance case, and an OpenVEX file for advisories in development dependencies.

**Upgrade impact.** A shell command string that only changes directory, such as `cd web`, is now judged like the same command given as arguments. The default policy denies it, where earlier candidates allowed it.

## [v1.0.0-rc.6](https://github.com/dennislee928/AgentForge-Guard/releases/tag/v1.0.0-rc.6) · 2026-11-22

The npm launcher now checks the installed executable against its platform package manifest before starting. It verifies the package identity, version, target, path and SHA-256 digest. All six npm packages include runnable self-tests.

**Upgrade impact.** Missing metadata, an altered executable or a symlink in place of the binary can now prevent startup. If that happens, reinstall the matching package version and verify its provenance. The bundled digest detects damage but cannot establish origin if the verifier and manifest have also been replaced.

## [v1.0.0-rc.5](https://github.com/dennislee928/AgentForge-Guard/releases/tag/v1.0.0-rc.5) · 2026-11-22

Platform packages now include only the intended executable under `bin/`. Packaging tests unpack all six npm tarballs, check their contents and version pins, and run the launcher with the host package. The documentation includes instructions for verifying signed archives and comparing the binary in an npm tarball with the signed release binary.

**Upgrade impact.** npm users who inspect or redistribute platform packages should refresh their cached tarballs and use the verification instructions for the exact release tag.

## [v1.0.0-rc.4](https://github.com/dennislee928/AgentForge-Guard/releases/tag/v1.0.0-rc.4) · 2026-11-22

The `agentforge-guard` npm package and its platform packages now use the MIT license. Each platform package provides a JavaScript entry point that returns the path to its executable. The source code and Rust crates retain the choice of MIT or Apache-2.0.

**Upgrade impact.** Consumers that record npm licensing should update their inventory. Integrations can use the exported path instead of relying on the internal directory layout.

## [v1.0.0-rc.3](https://github.com/dennislee928/AgentForge-Guard/releases/tag/v1.0.0-rc.3) · 2026-11-22

The Cloudflare adapter now returns a generic error to the client when a sandbox request fails and logs details on the server. Release builds use link-time optimization and strip symbols to reduce binary size. The npm publishing workflow also updates the default distribution tag while the project is in prerelease.

**Upgrade impact.** Cloudflare operators should use server logs to diagnose failures. Pin an explicit version in automation if you need reproducible installs. See [PR #17](https://github.com/dennislee928/AgentForge-Guard/pull/17) for the error-handling and test-fixture changes.

## [v1.0.0-rc.2](https://github.com/dennislee928/AgentForge-Guard/releases/tag/v1.0.0-rc.2) · 2026-11-21

The npm distribution adds package documentation and metadata for supply-chain tooling. CI fixes address the Zig toolchain on macOS and the handling of Go test fixtures during dependency scans.

**Upgrade impact.** This release primarily helps npm users and maintainers who inspect package metadata or reproduce CI checks. The package documentation is the main user-facing change.

## [v1.0.0-rc.1](https://github.com/dennislee928/AgentForge-Guard/releases/tag/v1.0.0-rc.1) · 2026-11-21

This release candidate introduces the npm distribution and shell installer, prepares the Rust crates for publishing, and provides downloadable platform builds. It also fixes the Apple Silicon build and updates release automation.

**Upgrade impact.** Users of the initial source snapshot can install a packaged build. Use the full release tag when selecting an archive, especially if you previously identified the snapshot by the version in its Cargo manifest.

## [0.0.1](https://github.com/dennislee928/AgentForge-Guard/releases/tag/0.0.1) · 2026-11-21

The initial source snapshot introduces `afg`, a command-line tool that applies a policy to commands proposed by AI coding agents. The policy can allow local execution, isolate work in Docker, require human approval or deny a command. Decisions are recorded in a redacted audit log.

**Installation note.** The GitHub tag is `0.0.1`, while the [workspace manifest](https://github.com/dennislee928/AgentForge-Guard/blob/0.0.1/Cargo.toml) identifies the code as `1.0.0-rc.1`. Use the Git tag to reproduce this snapshot. No prebuilt binaries are attached to this release.
