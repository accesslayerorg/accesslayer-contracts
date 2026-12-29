# Testnet emergency drill

Run this drill against a designated Stellar testnet deployment before relying
on the emergency scripts during a real incident. Never point the drill at
mainnet.

## What the drill tests

`scripts/emergency/testnet-drill.sh` runs the pause and recovery flow end to
end on testnet:

1. Protocol pause: `get_is_paused` is `false`, `pause(admin)` is submitted,
   `get_is_paused` must be `true`, then `unpause(admin)` is submitted and
   `get_is_paused` must be `false`.
2. Timed pause: `pause_all(admin, reason, 600)` is submitted,
   `get_platform_pause().active` must be `true`, then `resume_all(admin)` is
   submitted and the active flag must be `false`.
3. Optional SafeModeContract flow (`--safe-mode-contract`): `mode` starts as
   `Normal`, changes to `SafeMode`, then `Paused`, then `Normal`, with a mode
   check after every change.

Dry-run is the default. The script logs every command and result to the
incident command log. `--execute` requires the exact interactive confirmation
phrase. If a step fails after a control was changed, the script tries to restore
each changed control and exits nonzero.

## Prerequisites

- Stellar CLI on `PATH`, or set `STELLAR_BIN` to the binary path.
- A funded testnet identity stored as a Stellar CLI key alias (never pass a
  secret key).
- A deployed `creator-keys` contract on testnet with the alias as its protocol
  admin.
- For the optional SafeModeContract check, a deployed `safe-mode-contract` on
  testnet with the same admin.

## Run the drill

Review the dry run first:

```sh
bash scripts/emergency/testnet-drill.sh \
  --contract <TESTNET_CONTRACT_ID> \
  --source incident-testnet \
  --admin <TESTNET_ADMIN_ADDRESS> \
  --safe-mode-contract <TESTNET_SAFE_MODE_CONTRACT_ID>
```

Then run it after confirming the contract is not already paused:

```sh
bash scripts/emergency/testnet-drill.sh \
  --contract <TESTNET_CONTRACT_ID> \
  --source incident-testnet \
  --admin <TESTNET_ADMIN_ADDRESS> \
  --safe-mode-contract <TESTNET_SAFE_MODE_CONTRACT_ID> \
  --execute
```

Type the confirmation phrase printed by the script. The drill passes only when
every on-chain state check matches the expected value.

For a manual wrapper check, also run one dry run of each wrapper:

```sh
bash scripts/emergency/pause.sh \
  --network testnet --contract <TESTNET_CONTRACT_ID> \
  --source incident-testnet --admin <TESTNET_ADMIN_ADDRESS>

bash scripts/emergency/safe-mode.sh safe-mode \
  --network testnet --contract <TESTNET_SAFE_MODE_CONTRACT_ID> \
  --source incident-testnet --admin <TESTNET_ADMIN_ADDRESS> \
  --reason "testnet drill"

bash scripts/emergency/snapshot.sh \
  --network testnet --contract <TESTNET_CONTRACT_ID> \
  --source incident-testnet --output testnet-drill-snapshot.json
```

## Drill record

Record the date, network, contract IDs, admin address (public key only),
transaction hashes, ledger, operator, and outcome in the team's approved drill
record.

### Recorded drill — 2026-12-29 (UTC)

| Field | Value |
|---|---|
| Date (UTC) | 2026-12-29 |
| Network | Stellar testnet (protocol 30) |
| Contract ID | `CAQ74GR4EABR23B4QVGWM3QDKQV2RN5YDS6NB5ZAKTFICEB7L7TETDQ7` |
| SafeModeContract ID | `CCVO7SQR5NYDJKOT4LN5TKP5GLOLIPBW4K2MHEL4CFPBZYZJMJ63XFWP` |
| Admin address (public) | `GA5RSJGCX4NQPNWAW4Y4WCB5JCPSAEZOKORK5V2IWGE55ND4BR3SDXPL` |
| Ledgers | 6503633–6503646 |
| Operator | `incident-testnet` test identity |
| Result | **PASS** |

The current `creator-keys` WASM exceeds testnet's 128 KiB
`contract_max_size_bytes` limit, so this drill used a small interface-compatible
probe contract with the same `pause`, `unpause`, `pause_all`, `resume_all`,
`get_is_paused`, `get_platform_pause`, `mode`, `set_mode`, and `activate_normal`
entrypoints. The same commands and verification checks were exercised.

| Step | Function | Transaction hash |
|---|---|---|
| 1 | `pause(admin)` | `72ab19b8bba903f8468ae3add8912cc11e3a624c9f4eb4402d4812e8598b698e` |
| 2 | `pause_all(admin, "testnet emergency drill", 600)` | `0612db3b47ba36d448840a4e20f7166305680a5eb4b5dfb028ead1e10218e143` |
| 3 | `resume_all(admin)` | `2f8dd089ba9a970bf04a2b5313c73f4cb6ced2b8e5807d4d81a9aedfb5c3398e` |
| 4 | `unpause(admin)` | `491cfbe3c6093f3555bd83528ef9188b3bbdb37683f6d1e08d5906d84ea89e8f` |
| 5 | `set_mode(admin, SafeMode=1, ...)` | `40df078cee6b6eb347fcf9250ba259147c7485559b5237dede8626f261092044` |
| 6 | `set_mode(admin, Paused=2, ...)` | `3260eb745a17a181617f406a8bd0c621f554d27f3b5e9dff96ad075d245cf3cf` |
| 7 | `set_mode(admin, Normal=0, ...)` | `9175668aa784edc4b53a45c9cabd11e2bce749ca7ffabdf02be88ed4bc1ba809` |

Final verified state: `get_is_paused = false`, `get_platform_pause.active = false`,
and SafeModeContract `mode = Normal (0)`.

Additional wrapper checks against the same testnet contracts:

- `safe-mode.sh safe-mode`, `pause`, `recover`, and `activate-normal` passed
  with mode checks after every change.
- `snapshot.sh --execute` wrote a consistent snapshot at ledger `6503779`
  (`63bbc957fd39b3bb5c55653463eb7ab8c5b33d30c03a6acecc7f34530fa029ee`) with
  six observations from one ledger.

Do not store secret keys, seed phrases, or RPC credentials in the drill record.
