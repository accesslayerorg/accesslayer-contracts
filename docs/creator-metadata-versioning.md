# Creator Metadata Versioning and Storage Evolution

The legacy `CreatorProfile` at `DataKey::Creator(address)` remains unchanged. Optional profile data is stored in the separate `DataKey::CreatorMetadataV1(address)` sidecar using `CreatorMetadataV1`. This design allows old and new records to coexist without rewriting or changing the serialized legacy profile.

## Schema and deterministic reads

V1 contains `display_name`, `bio`, `avatar_url`, `social_links`, and `website_url`. The stable `get_creator_metadata` response is `CreatorMetadataView`:

- `schema_version == 0`: no sidecar exists; all strings are empty and `social_links` is an empty vector.
- `schema_version == 1`: the V1 sidecar exists; values are returned as stored.

The default is the same for an older registered creator with no metadata record and for an unknown creator. The existing `get_creator`, `get_creator_details`, and registration event shapes are unchanged. Metadata reads are migration-free and do not write storage.

## Writes and validation

`set_creator_metadata` requires authorization from the creator address and a registered creator profile. It is rejected while the protocol is paused. Empty fields are valid and clear prior values. Each string length is bounded in UTF-8 bytes (not characters):

| Field | Maximum |
| --- | ---: |
| `display_name` | 80 bytes |
| `bio` | 1,000 bytes |
| `avatar_url`, `website_url`, each social link | 256 bytes |
| Number of `social_links` | 5 |

URL fields are opaque bounded strings; V1 does not impose a URI scheme or reachability check. This avoids claiming that a URL has been verified on-chain. Exceeding any bound returns `InvalidCreatorMetadata` (`37`) without updating the record. Successful writes refresh the sidecar's persistent TTL using `CREATOR_TTL_LEDGERS` and emit the new `metadata` event with `(event_name, creator)` topics and `schema_version` as data. Existing events are not modified.

## Versioning rules

- Do not append optional metadata to `CreatorProfile` or change the `DataKey::Creator` serialization.
- Treat `CreatorMetadataV1` as immutable once deployed. A future incompatible schema gets a new `CreatorMetadataV2` type and `DataKey::CreatorMetadataV2(address)` variant.
- The read method may prefer the highest supported version and must retain the deterministic version-0 fallback when no supported sidecar is present.
- Do not silently rewrite old records during reads. Any migration or data-copy operation must be an explicit, separately versioned feature.
- Append new `ContractError` variants only; existing numeric codes are ABI-stable.

## Invariants and tests

1. A creator's registration status continues to depend only on `DataKey::Creator(address)`.
2. A metadata sidecar never changes handle, supply, holder count, fee recipient, or registration ledger.
3. Missing metadata always resolves to empty values and schema version 0.
4. Only the creator can update its sidecar; repeated writes replace values deterministically, and empty values clear them.
5. Bounds are checked before storage mutation; failed validation preserves the last valid record.

The integration tests in `creator-keys/tests/creator_metadata_v1.rs` cover missing and mixed-version records, repeat/update/clear behavior, authorization through the creator-authenticated entrypoint, maximum values, and rejected oversized values. See [storage-key-invariants.md](./storage-key-invariants.md), [creator-state-storage-ttl.md](./creator-state-storage-ttl.md), and [contract-event-conventions.md](./contract-event-conventions.md) for related guarantees.