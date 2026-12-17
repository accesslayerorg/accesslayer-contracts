//! Shared storage-retention policy for contract records.

/// Refresh records before they approach archival.
pub const PERSISTENT_TTL_THRESHOLD: u32 = 100_000;
/// Keep active records available for roughly one year of ledgers.
pub const PERSISTENT_TTL_EXTEND_TO: u32 = 518_400;
/// Refresh instance configuration with the same retention window.
pub const INSTANCE_TTL_THRESHOLD: u32 = 100_000;
/// Target lifetime for instance configuration.
pub const INSTANCE_TTL_EXTEND_TO: u32 = 518_400;
