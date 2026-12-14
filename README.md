# lock-demo-vault

The code run by the 200-contract demo fleet of [Provenance Lock](https://hk-stellar-hacks-full-orb.fly.dev).

Each tag `v*` is built by [release.yml](.github/workflows/release.yml), attested by GitHub Actions (Sigstore, public Rekor log) and published as `vault.wasm`. The fleet on Stellar testnet can only switch to a wasm whose attestation names this repository, a `refs/tags/v` ref and this workflow, and only to a newer version.

Built by Touko Ursin with AI agents (Claude). MIT licence.
