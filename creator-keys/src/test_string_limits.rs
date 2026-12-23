//! Length and format tests for user-supplied strings (#1405). Written, not run.

use crate::helpers::assert_symbol_format;
use crate::{
    assert_metadata_field_length, validate_creator_handle, ContractError, HANDLE_LEN_MAX,
    HANDLE_LEN_MIN, METADATA_SYMBOL_MAX_LEN,
};
use soroban_sdk::{Env, String};

fn s(env: &Env, text: &str) -> String {
    String::from_str(env, text)
}

/// A string of `n` lowercase `a`s, built without `format!` (the crate is no_std).
fn repeat_a(env: &Env, n: usize) -> String {
    let buf = [b'a'; 128];
    let text = core::str::from_utf8(&buf[..n]).unwrap_or("");
    s(env, text)
}

#[test]
fn handle_accepts_the_minimum_and_refuses_one_under() {
    let env = Env::default();
    assert_eq!(
        validate_creator_handle(&repeat_a(&env, HANDLE_LEN_MIN as usize)),
        Ok(())
    );
    assert_eq!(
        validate_creator_handle(&repeat_a(&env, HANDLE_LEN_MIN as usize - 1)),
        Err(ContractError::HandleTooShort)
    );
}

#[test]
fn handle_accepts_the_maximum_and_refuses_one_over() {
    let env = Env::default();
    assert_eq!(
        validate_creator_handle(&repeat_a(&env, HANDLE_LEN_MAX as usize)),
        Ok(())
    );
    assert_eq!(
        validate_creator_handle(&repeat_a(&env, HANDLE_LEN_MAX as usize + 1)),
        Err(ContractError::HandleTooLong)
    );
}

#[test]
fn empty_and_blank_handles_are_refused_as_empty() {
    let env = Env::default();
    assert_eq!(
        validate_creator_handle(&s(&env, "")),
        Err(ContractError::DisplayNameEmpty)
    );
    assert_eq!(
        validate_creator_handle(&s(&env, "   ")),
        Err(ContractError::DisplayNameEmpty)
    );
}

#[test]
fn handles_refuse_case_and_whitespace_variants() {
    let env = Env::default();
    // Uppercase is refused, so "Alice" and "alice" cannot both exist.
    assert_eq!(
        validate_creator_handle(&s(&env, "Alice")),
        Err(ContractError::InvalidHandleCharacter)
    );
    // Interior whitespace is refused, so "al ice" cannot stand in for "alice".
    assert_eq!(
        validate_creator_handle(&s(&env, "al ice")),
        Err(ContractError::InvalidHandleCharacter)
    );
}

#[test]
fn symbol_accepts_uppercase_and_digits_and_refuses_anything_else() {
    let env = Env::default();
    assert_eq!(assert_symbol_format(&s(&env, "ABC1")), Ok(()));
    assert_eq!(
        assert_symbol_format(&s(&env, "abc")),
        Err(ContractError::InvalidSymbolCharacter)
    );
    assert_eq!(
        assert_symbol_format(&s(&env, "A-B")),
        Err(ContractError::InvalidSymbolCharacter)
    );
}

#[test]
fn symbol_at_the_length_limit_is_format_checked() {
    let env = Env::default();
    let at_limit = s(&env, "ABCDEFGHIJKL");
    assert_eq!(at_limit.len(), METADATA_SYMBOL_MAX_LEN);
    assert_eq!(assert_symbol_format(&at_limit), Ok(()));
}

#[test]
fn metadata_field_length_accepts_the_limit_and_refuses_one_over() {
    let env = Env::default();
    let limit = 64;
    assert_eq!(
        assert_metadata_field_length(
            &repeat_a(&env, limit as usize),
            limit,
            ContractError::NameTooLong
        ),
        Ok(())
    );
    assert_eq!(
        assert_metadata_field_length(
            &repeat_a(&env, limit as usize + 1),
            limit,
            ContractError::NameTooLong
        ),
        Err(ContractError::NameTooLong)
    );
}

#[test]
fn shared_limits_match_the_creator_keys_names() {
    assert_eq!(crate::REASON_MAX_LEN, common::limits::REASON_MAX_LEN);
    assert_eq!(
        crate::METADATA_NAME_MAX_LEN,
        common::limits::METADATA_NAME_MAX_LEN
    );
    assert_eq!(crate::HANDLE_LEN_MAX, common::limits::HANDLE_LEN_MAX);
}
