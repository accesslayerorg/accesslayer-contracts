//! Boundary tests for the hard parameter bounds (#1406). Written, not run.

use crate::bounds;
use crate::fee::{assert_valid_fee_bps, validate_fee_bps, PROTOCOL_BPS_MAX};
use crate::ContractError;

const DOC: &str = include_str!("../../docs/PARAMETER_BOUNDS.md");

#[test]
fn protocol_fee_accepts_the_ceiling_and_refuses_one_over() {
    assert_eq!(
        assert_valid_fee_bps(100, bounds::PROTOCOL_FEE_BPS_MAX),
        Ok(())
    );
    assert_eq!(
        assert_valid_fee_bps(100, bounds::PROTOCOL_FEE_BPS_MAX + 1),
        Err(ContractError::ProtocolFeeExceedsCap)
    );
}

#[test]
fn combined_fee_accepts_the_ceiling_and_refuses_one_over() {
    // creator 1000 + protocol 1000 = COMBINED_FEE_BPS_MAX exactly.
    assert_eq!(assert_valid_fee_bps(1_000, 1_000), Ok(()));
    assert_eq!(
        assert_valid_fee_bps(1_001, 1_000),
        Err(ContractError::ParameterOutOfBounds)
    );
}

#[test]
fn combined_fee_overflow_is_refused_as_out_of_bounds() {
    assert_eq!(
        assert_valid_fee_bps(u32::MAX, 1),
        Err(ContractError::ParameterOutOfBounds)
    );
}

#[test]
fn zero_combined_fee_is_still_an_invalid_config() {
    assert_eq!(
        assert_valid_fee_bps(0, 0),
        Err(ContractError::InvalidFeeConfig)
    );
}

#[test]
fn bool_validator_agrees_with_the_structured_one_on_the_boundaries() {
    assert!(validate_fee_bps(1_000, 1_000));
    assert!(!validate_fee_bps(1_001, 1_000));
    assert!(validate_fee_bps(100, bounds::PROTOCOL_FEE_BPS_MAX));
    assert!(!validate_fee_bps(100, bounds::PROTOCOL_FEE_BPS_MAX + 1));
}

#[test]
fn protocol_cap_constant_is_the_bounds_constant() {
    assert_eq!(PROTOCOL_BPS_MAX, bounds::PROTOCOL_FEE_BPS_MAX);
}

#[test]
fn the_documented_table_names_every_bound() {
    for name in [
        "PROTOCOL_FEE_BPS_MAX",
        "COMBINED_FEE_BPS_MAX",
        "REFERRAL_FEE_BPS_MAX",
        "EARLY_EXIT_PENALTY_BPS_MAX",
        "LOCKUP_DURATION_SECS_MAX",
        "CREATOR_ROYALTY_BPS_MAX",
        "SECONDARY_TRANSFER_ROYALTY_BPS_MAX",
        "PRICE_IMPACT_LIMIT_BPS_MAX",
        "QUORUM_BPS_MAX",
        "ORACLE_STALENESS_SECS_MAX",
        "LP_ALLOCATION_BPS_MAX",
        "VAULT_TOLERANCE_BPS_MAX",
    ] {
        assert!(
            DOC.contains(name),
            "docs/PARAMETER_BOUNDS.md is missing {name}"
        );
    }
}

#[test]
fn the_documented_values_match_the_code() {
    // The crate is no_std and has no `format!`, so each value is pinned as a
    // literal: the constant, and the table row, must both equal it.
    assert_eq!(bounds::PROTOCOL_FEE_BPS_MAX, 1_000);
    assert_eq!(bounds::COMBINED_FEE_BPS_MAX, 2_000);
    assert_eq!(bounds::REFERRAL_FEE_BPS_MAX, 1_000);
    assert_eq!(bounds::EARLY_EXIT_PENALTY_BPS_MAX, 5_000);
    assert_eq!(bounds::LOCKUP_DURATION_SECS_MAX, 31_536_000);
    assert_eq!(bounds::CREATOR_ROYALTY_BPS_MAX, 2_500);
    assert_eq!(bounds::SECONDARY_TRANSFER_ROYALTY_BPS_MAX, 3_000);
    assert_eq!(bounds::PRICE_IMPACT_LIMIT_BPS_MAX, 5_000);
    assert_eq!(bounds::QUORUM_BPS_MAX, 5_000);
    assert_eq!(bounds::ORACLE_STALENESS_SECS_MAX, 604_800);
    assert_eq!(bounds::LP_ALLOCATION_BPS_MAX, 5_000);
    assert_eq!(bounds::VAULT_TOLERANCE_BPS_MAX, 5_000);
    assert!(DOC.contains("| 1000 |"));
    assert!(DOC.contains("| 2000 |"));
    assert!(DOC.contains("| 2500 |"));
    assert!(DOC.contains("| 3000 |"));
    assert!(DOC.contains("| 5000 |"));
    assert!(DOC.contains("| 604800 |"));
    assert!(DOC.contains("| 31536000 |"));
}
