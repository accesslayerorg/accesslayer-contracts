# String limits (#1405)

Length and format limits for user-supplied strings. The values are defined once, in `common/src/limits.rs`. Lengths are in bytes.

| Field | Constant | Limit | Rule | Error |
|---|---|---|---|---|
| Creator handle | `HANDLE_LEN_MIN` / `HANDLE_LEN_MAX` | 3 to 32 | ASCII lowercase letters, digits and `_` only. Blank or whitespace-only is refused. | `DisplayNameEmpty`, `HandleTooShort`, `HandleTooLong`, `InvalidHandleCharacter` |
| Key name | `METADATA_NAME_MAX_LEN` | 0 to 64 (empty refused) | any | `DisplayNameEmpty`, `NameTooLong` |
| Key symbol | `METADATA_SYMBOL_MAX_LEN` | 1 to 12 (empty refused) | ASCII uppercase letters and digits only | `DisplayNameEmpty`, `NameTooLong`, `InvalidSymbolCharacter` |
| Key description | `METADATA_DESCRIPTION_MAX_LEN` | 0 to 256 | any | `BioTooLong` |
| Key image CID | `METADATA_IMAGE_CID_MAX_LEN` | 0 to 256 | any | `BioTooLong` |
| Free-text reason | `REASON_MAX_LEN` | 0 to 256 | any | the entrypoint's own error |

## Create and update paths

Creators are validated on registration and on any update through the same functions (`validate_creator_handle`, `validate_key_metadata`). A path that writes one of these fields must call the same validator.

## Duplicate handles

Handles are lowercase-only, and interior whitespace is refused. So `Alice`, `alice` and `al ice` cannot produce two different registrations for one person. Case and whitespace variants are rejected before the duplicate check.

## Not yet covered

Other entrypoints that accept `String`, `Symbol` or `Bytes` inputs have not all been inventoried against this table. This list covers the creator-keys fields above.
