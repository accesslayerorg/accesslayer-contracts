//! Length and format limits for user-supplied strings (#1405).
//!
//! Every contract in the workspace takes its limits from here, so a limit is
//! defined once. `docs/STRING_LIMITS.md` lists them for client developers.
//! Lengths are byte lengths of the Soroban `String` or `Symbol` value.

/// Minimum length of a creator handle, in bytes.
pub const HANDLE_LEN_MIN: u32 = 3;
/// Maximum length of a creator handle, in bytes.
pub const HANDLE_LEN_MAX: u32 = 32;
/// Maximum length of a key's `name`, in bytes.
pub const METADATA_NAME_MAX_LEN: u32 = 64;
/// Maximum length of a key's `symbol`, in bytes.
pub const METADATA_SYMBOL_MAX_LEN: u32 = 12;
/// Maximum length of a key's `description`, in bytes.
pub const METADATA_DESCRIPTION_MAX_LEN: u32 = 256;
/// Maximum length of a key's `image_cid`, in bytes.
pub const METADATA_IMAGE_CID_MAX_LEN: u32 = 256;
/// Maximum length of a free-text reason (for example a dispute or moderation reason), in bytes.
pub const REASON_MAX_LEN: u32 = 256;

/// True for the characters a key symbol may use: ASCII uppercase letters and digits (#1405).
pub fn is_valid_symbol_byte(byte: u8) -> bool {
    byte.is_ascii_uppercase() || byte.is_ascii_digit()
}
