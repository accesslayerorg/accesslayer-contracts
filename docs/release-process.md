# Contract release process

1. Add release notes under the `Unreleased` section of [`CHANGELOG.md`](../CHANGELOG.md).
2. Confirm `cargo test --workspace`, `cargo fmt --all -- --check`, and the generated references pass.
3. Commit the changelog and create an annotated `vMAJOR.MINOR.PATCH` tag.
4. Push the tag. The release workflow builds every workspace crate that emits a
   `cdylib`, records its SHA-256 checksum, and attaches the WASM files and
   `SHA256SUMS.txt` to the GitHub release.

The workflow refuses to publish when tests fail or when the tag has no changelog
entry. Breaking interface changes must be called out in the release notes.
