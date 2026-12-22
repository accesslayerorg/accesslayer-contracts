# creator-keys module map

`creator-keys/src/lib.rs` was split (#1413) into domain modules. The split is
move-only: item names and signatures are unchanged, and lib.rs re-exports
every moved item with `pub use module::*;`, so existing paths keep working.

| Module | Contents |
| --- | --- |
| `protocol_constants` | Protocol constants (`pub const` values) |
| `errors` | `contracterror` enums and error types |
| `storage_keys` | Storage key enums (`*Key`, `*Keys`) |
| `governance` | Proposals, votes, upgrades, pause, roles, timelock, merge and sunset |
| `trading` | Quotes, curves, prices, fees, bonds, swaps, supply, auctions |
| `views` | Read-only `get_*`, `view_*`, `list_*`, `query_*` functions |
| `types` | Remaining structs, enums and type aliases |
| `helpers` | Remaining free functions |
| `lib` | `#[contract]` struct, the single `#[contractimpl]` block, inline test modules, and `use`/`pub use` declarations |

Domain assignment is by item name, so some items may sit in a module that
does not match their purpose. Moving them later is a move-only change.

Regenerate nothing: this is a source layout, not generated output. The
generated contract spec is unchanged because the contract surface stays in lib.rs.
