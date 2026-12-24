# Verifying a release

Releases are built and signed by GitHub Actions in this repository. Replace
`v1.0.0-rc.6` and the file name with the release you downloaded.

## Signature and signer identity

Each file has a Sigstore bundle next to it. With
[cosign](https://docs.sigstore.dev/cosign/system_config/installation/):

```sh
cosign verify-blob \
  --bundle afg-v1.0.0-rc.6-x86_64-unknown-linux-gnu.tar.gz.sigstore.json \
  --certificate-identity "https://github.com/dennislee928/AgentForge-Guard/.github/workflows/release.yml@refs/tags/v1.0.0-rc.6" \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  afg-v1.0.0-rc.6-x86_64-unknown-linux-gnu.tar.gz
```

The expected author of a release is that workflow, run for that tag. A
different identity or issuer means the file was not produced by this project.

## Build provenance

```sh
gh attestation verify afg-v1.0.0-rc.6-x86_64-unknown-linux-gnu.tar.gz \
  --repo dennislee928/AgentForge-Guard
```

## Checksums and npm

Verify `SHA256SUMS` as above, then run `sha256sum --check --ignore-missing
SHA256SUMS`. For npm installs, `npm audit signatures` checks registry
signatures and provenance.
