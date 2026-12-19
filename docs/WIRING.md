# Cross-contract wiring checks (#1407)

Contracts store the addresses of the tokens, treasuries, oracles and sibling contracts they call. `creator-keys/wiring.manifest.json` lists the read-only getters for those addresses and the environment variable holding the address each deployment should have.

## Getters

Each stored external address has a read-only getter: `get_protocol_admin`, `get_protocol_fee_recipient`, `get_treasury_address`, `get_governance_address`, `get_oracle_address`, `get_fee_router`, `get_lp_contract_address`, `get_xlm_token_address`.

## Events

Every change to these addresses emits an `addr_chg` event, with the name of the address as the second topic and the new address as data. Governance and protocol fee recipient changes emit their own events.

## Admin authorisation

Every setter requires the admin. `set_treasury_address` used to accept any caller who authorised itself. It now enforces the admin check.

## Running the check

Run it before and after an upgrade:

```powershell
$env:EXPECTED_TREASURY = "<treasury address>"
$env:EXPECTED_PROTOCOL_ADMIN = "<admin address>"
# ...set the other EXPECTED_* variables from the manifest
node scripts/verify-wiring.mjs --contract-id <CONTRACT_ID> --network testnet
```

The script exits 1 and prints contract, key, expected and actual for each mismatch. It also fails when a required address is unset. Set the expected values in the environment, not in the repository.

## Limits

The manifest covers `creator-keys` only. The other contracts in the workspace are not yet listed. The script has not been run against a live deployment.
