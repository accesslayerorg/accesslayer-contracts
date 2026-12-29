# Contract Testnet Release Checklist

Use this checklist for any `creator-keys` update targeting Stellar testnet verification.

- Confirm the branch contains only intended contract/docs/test updates.
- Run `cargo fmt --all -- --check`.
- Run `cargo clippy --workspace --all-targets -- -D warnings`.
- Run `cargo test --workspace`.
- Build artifact: `stellar contract build --package creator-keys`.
- Verify artifact exists at `target/wasm32v1-none/release/creator_keys.wasm`.
- Record artifact metadata (at minimum path + SHA256 checksum) in PR notes.
- Deploy to testnet and capture the returned contract ID.
- Run the scripted smoke test against that contract ID:
  `node scripts/testnet-smoke.mjs --artifact <deployment-artifact.json>`.
  See [the smoke test script](../scripts/testnet-smoke.mjs) for options; it
  refuses mainnet, funds temporary accounts through Friendbot, and checks
  register, quote, buy, sell, transfer, pause/unpause, balances, fee recipient,
  and events. Export the admin secret as `SMOKE_ADMIN_SECRET` first.
- Confirm the smoke test exits zero and every step reports `PASS` with a
  transaction hash where applicable; attach the output to the PR.
- Schedule TTL maintenance for quiet creators using
  [`scripts/extend-storage-ttl.mjs`](../scripts/extend-storage-ttl.mjs) and
  [storage-ttl-maintenance.md](./storage-ttl-maintenance.md).
- Add contract ID, artifact metadata, and smoke-test output summary to the PR.
