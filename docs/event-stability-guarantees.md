# Event Stability Guarantees

This document clarifies which aspects of emitted events are considered stable across contract upgrades and what changes are considered breaking for event consumers (indexers, monitoring tools, etc.).

## Stable Guarantees

The following aspects of events are guaranteed to remain stable across contract upgrades:

### Topic Identifiers

- **Topic 0 (Event Name)**: The `Symbol` identifier for an event type (e.g., `buy`, `register`) is stable. Once an event name is introduced, its identifier will not change.
- **Topic Index Meaning**: The semantic meaning of a topic at a given index is stable. For example, if Topic 1 is the `creator` address for the `buy` event, it will always be the `creator` address at that index.
- **Topic Order**: The order of topics is stable. New topics may only be appended at the end; existing topics will not be reordered.

### Data Field Order

- **Field Order**: The order of fields in event data payloads (both structs and tuples) is stable. Once a field is introduced at a position, it will remain at that position.
- **Appends Only**: New fields may only be added to the end of a struct or tuple. Existing fields will not be removed or reordered.
- **Field Types**: The type of a field at a given position is stable. A field that is `Address` at position N will always be `Address` at position N.

## Breaking Changes

The following changes to events are considered breaking for event consumers:

### Topic Changes

- **Renaming Events**: Changing the `Symbol` identifier for an event (e.g., renaming `buy` to `purchase`) is breaking.
- **Reordering Topics**: Changing the order of topics (e.g., moving `buyer` from Topic 2 to Topic 1) is breaking.
- **Removing Topics**: Removing a topic from an event is breaking.
- **Changing Topic Types**: Changing the type of a topic at a given index (e.g., changing Topic 1 from `Address` to `u32`) is breaking.

### Data Payload Changes

- **Reordering Fields**: Changing the order of fields in event data is breaking.
- **Removing Fields**: Removing a field from event data is breaking.
- **Changing Field Types**: Changing the type of a field at a given position is breaking.
- **Changing Data Structure**: Converting a struct payload to a tuple (or vice versa) for an existing event is breaking.

## Non-Breaking Changes

The following changes to events are considered non-breaking for event consumers:

### Topic Changes

- **Appending Topics**: Adding a new topic at the end of the topic list is non-breaking. Consumers that only read existing topics will continue to work.

### Data Payload Changes

- **Appending Fields**: Adding a new field at the end of a struct or tuple is non-breaking. Consumers that only read existing fields will continue to work.
- **Adding Optional Fields**: Adding optional fields (e.g., `Option<T>`) at the end of a struct is non-breaking.

## Guidance for Event Consumers

### Robust Parsing

Event consumers should implement robust parsing strategies:

1. **Field Access by Position**: Access fields by their index/position rather than by name when parsing tuples.
2. **Graceful Degradation**: When new fields are appended, consumers should ignore unknown fields rather than failing.
3. **Version Awareness**: Consumers should track the protocol state version via `get_protocol_state_version` to detect when event schema changes may have occurred.

### Monitoring for Changes

Indexers and monitoring tools should:

1. **Log Unknown Fields**: When encountering unknown fields in event data, log a warning but continue processing.
2. **Track Protocol Version**: Use `get_protocol_state_version` to detect when contract upgrades may have introduced event changes.
3. **Validate Topic Structure**: Verify that topics match expected types and positions before processing.

## Versioning Strategy

In `creator-keys`, `get_protocol_state_version` is a signal to recheck the
schema, not an event schema ID. For example, [`update_config`](../creator-keys/src/lib.rs)
increments it when configuration changes. An indexer replaying old ledgers
cannot select a decoder from the current value alone.

Keep the existing event name for compatible additions. For a breaking change,
introduce a distinct versioned event name (for example, `buy_v2` rather than
reinterpreting `buy`) and document the cutover ledger for each deployment.
Keep the old decoder for historical events. If both versions are emitted during
a transition, specify which one the indexer should count so a single trade is
not recorded twice.

### Payload compatibility checklist

- [ ] Compare the old and new topic positions, field types, units and meanings.
      Check every publish site, including [catalog entries with the same name](event-catalog.md#topic-collisions).
- [ ] Replay an old event through the new decoder. For an append-only change,
      also try the new event with the old decoder: a strict tuple-length check
      can reject an extra field even when all existing positions are unchanged.
- [ ] If the old decoder cannot read the new payload, coordinate the versioned
      rollout with indexer owners before deployment. Record the contract ID,
      first ledger, filter changes and any backfill or deduplication needed.
- [ ] Update the [event conventions](contract-event-conventions.md) and run
      `python3 tools/events/generate_event_catalog.py --check` from the repo root.
      Regenerate the catalog without `--check` if publish sites changed.
