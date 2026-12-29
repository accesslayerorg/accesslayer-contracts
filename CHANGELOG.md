# Changelog

All notable contract and tooling changes are recorded here. Releases use the
`vMAJOR.MINOR.PATCH` tag format.

## Unreleased
 
- Added static analysis and dependency policy checks to CI: Scout with a reviewed baseline, cargo-deny (`deny.toml`), a weekly cargo-audit tracking issue, SHA-pinned actions, and suppression reason/expiry enforcement.
- Added generated contract error-code references and drift checks.
- Added tagged WASM release automation with checksums.
- Added dividend-contract comparison and release documentation.
