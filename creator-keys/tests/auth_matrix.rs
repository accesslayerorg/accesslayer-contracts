//! Table-driven authorization matrix tests for `CreatorKeysContract` (issue #1306).
//!
//! Every public entrypoint on `CreatorKeysContract` must appear in either
//! [`AUTH_MATRIX`] (state-changing entrypoints with their expected caller role)
//! or [`READ_ONLY_ENTRYPOINTS`] (pure views). Both `creator-keys/build.rs` and
//! [`matrix_covers_every_public_entrypoint_without_gaps_or_duplicates`] fail if
//! any new `pub fn` is added to `#[contractimpl] impl CreatorKeysContract`
//! without a corresponding matrix entry.
//!
//! For each protected entrypoint exercised below, the harness verifies:
//! 1. Calling with no auth (`env.set_auths(&[])`) reverts.
//! 2. Calling with a wrong signer (`MockAuth` for an unrelated address) reverts.
//! 3. Calling with the wrong role address (even with that address's own valid
//!    auth) reverts for role-gated entrypoints.
//! 4. Calling with the expected signer succeeds and `env.auths()` matches the
//!    expected `(address, contract, fn_name, args)` invocation exactly.
//!
//! Intentionally permissionless entrypoints are listed with `Role::Anyone(reason)`
//! and verified to succeed with `env.set_auths(&[])` and empty `env.auths()`.

mod contract_test_env;

use contract_test_env::{register_test_creator, set_pricing_and_fees};
use creator_keys::{
    acl_roles, bundle::BundleItem, co_creators::CoCreatorRole, content_gating, dynamic_fees,
    price_alerts, protocol_governance::ProtocolParameter, supply_milestones, CreatorKeysContract,
    CreatorKeysContractClient, CreatorMetadataV1, EventParams, RegisterCreatorParams,
    SwapDirection,
};
use soroban_sdk::{
    testutils::{
        Address as _, AuthorizedFunction, AuthorizedInvocation, Ledger, MockAuth, MockAuthInvoke,
    },
    Address, BytesN, Env, IntoVal, String, Symbol, Val, Vec,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Role {
    Admin,
    Creator,
    Holder,
    Governor,
    Anyone(&'static str),
}

struct MatrixEntry {
    name: &'static str,
    role: Role,
}

const AUTH_MATRIX: &[MatrixEntry] = &[
    MatrixEntry { name: "accept_transfer", role: Role::Creator },
    MatrixEntry { name: "accrue_lp_trading_fee", role: Role::Anyone("Permissionless LP fee accounting trigger used by internal/external fee routing and LP tests.") },
    MatrixEntry { name: "accumulate_fees", role: Role::Admin },
    MatrixEntry { name: "add_approved_caller", role: Role::Admin },
    MatrixEntry { name: "add_co_creator", role: Role::Creator },
    MatrixEntry { name: "add_launch_window_whitelist", role: Role::Creator },
    MatrixEntry { name: "add_liquidity", role: Role::Holder },
    MatrixEntry { name: "add_liquidity_for", role: Role::Holder },
    MatrixEntry { name: "add_payment_asset", role: Role::Admin },
    MatrixEntry { name: "add_to_whitelist", role: Role::Creator },
    MatrixEntry { name: "airdrop_keys", role: Role::Creator },
    MatrixEntry { name: "allowlist_token", role: Role::Admin },
    MatrixEntry { name: "apply_governance_violation", role: Role::Admin },
    MatrixEntry { name: "apply_trade_volume", role: Role::Anyone("Permissionless rolling-volume accounting hook used by fee-tier evaluation and trade accounting.") },
    MatrixEntry { name: "approve", role: Role::Holder },
    MatrixEntry { name: "approve_co_creator_action", role: Role::Governor },
    MatrixEntry { name: "approve_governance_action_v2", role: Role::Governor },
    MatrixEntry { name: "approve_pause", role: Role::Creator },
    MatrixEntry { name: "approve_upgrade", role: Role::Governor },
    MatrixEntry { name: "archive_creator", role: Role::Creator },
    MatrixEntry { name: "atomic_swap", role: Role::Holder },
    MatrixEntry { name: "batch_buy", role: Role::Holder },
    MatrixEntry { name: "batch_buy_v2", role: Role::Holder },
    MatrixEntry { name: "batch_claim_dividend", role: Role::Holder },
    MatrixEntry { name: "batch_sell", role: Role::Holder },
    MatrixEntry { name: "batch_sell_v2", role: Role::Holder },
    MatrixEntry { name: "batch_trade", role: Role::Holder },
    MatrixEntry { name: "batch_transfer_keys", role: Role::Holder },
    MatrixEntry { name: "begin_restore", role: Role::Creator },
    MatrixEntry { name: "blacklist_wallet", role: Role::Admin },
    MatrixEntry { name: "bump_holder_registry_ttl", role: Role::Anyone("Permissionless TTL extension for holder registry entries; caller pays gas to prevent state archival.") },
    MatrixEntry { name: "bundle_buy", role: Role::Holder },
    MatrixEntry { name: "burn", role: Role::Creator },
    MatrixEntry { name: "buy", role: Role::Holder },
    MatrixEntry { name: "buy_key", role: Role::Holder },
    MatrixEntry { name: "buy_key_with_ref_and_slip", role: Role::Holder },
    MatrixEntry { name: "buy_key_with_referrer", role: Role::Holder },
    MatrixEntry { name: "buy_key_with_slippage", role: Role::Holder },
    MatrixEntry { name: "buy_keys", role: Role::Holder },
    MatrixEntry { name: "buy_keys_with_ref_and_slip", role: Role::Holder },
    MatrixEntry { name: "buy_keys_with_referrer", role: Role::Holder },
    MatrixEntry { name: "buy_keys_with_slippage", role: Role::Holder },
    MatrixEntry { name: "buy_with", role: Role::Holder },
    MatrixEntry { name: "buy_with_slippage", role: Role::Holder },
    MatrixEntry { name: "buyback", role: Role::Creator },
    MatrixEntry { name: "cancel_action", role: Role::Admin },
    MatrixEntry { name: "cancel_alert", role: Role::Holder },
    MatrixEntry { name: "cancel_auction", role: Role::Creator },
    MatrixEntry { name: "cancel_config_change", role: Role::Admin },
    MatrixEntry { name: "cancel_curve_update", role: Role::Creator },
    MatrixEntry { name: "cancel_governance_action_v2", role: Role::Governor },
    MatrixEntry { name: "cancel_policy_update_v2", role: Role::Admin },
    MatrixEntry { name: "cancel_rescue", role: Role::Admin },
    MatrixEntry { name: "cancel_transfer", role: Role::Creator },
    MatrixEntry { name: "cast_delegated_vote", role: Role::Admin },
    MatrixEntry { name: "cast_poll_vote", role: Role::Holder },
    MatrixEntry { name: "cast_proposal_vote", role: Role::Governor },
    MatrixEntry { name: "cast_vote", role: Role::Holder },
    MatrixEntry { name: "cast_vote_with_snapshot", role: Role::Holder },
    MatrixEntry { name: "check_and_apply_milestone", role: Role::Anyone("Permissionless post-swap milestone evaluation; only lowers fees when supply reaches a configured tier.") },
    MatrixEntry { name: "claim_cycle", role: Role::Holder },
    MatrixEntry { name: "claim_dividend", role: Role::Holder },
    MatrixEntry { name: "claim_dividend_claimable", role: Role::Holder },
    MatrixEntry { name: "claim_locked_allocation", role: Role::Creator },
    MatrixEntry { name: "claim_lp_rewards", role: Role::Holder },
    MatrixEntry { name: "claim_referral_rewards", role: Role::Holder },
    MatrixEntry { name: "claim_revenue_share", role: Role::Admin },
    MatrixEntry { name: "claim_royalties", role: Role::Creator },
    MatrixEntry { name: "claim_royalties_as_co_creator", role: Role::Creator },
    MatrixEntry { name: "claim_scheduled_vesting", role: Role::Creator },
    MatrixEntry { name: "claim_secondary_proceeds", role: Role::Holder },
    MatrixEntry { name: "claim_stake_reward", role: Role::Holder },
    MatrixEntry { name: "claim_unpaid", role: Role::Holder },
    MatrixEntry { name: "claim_vault_rewards", role: Role::Holder },
    MatrixEntry { name: "claim_vested", role: Role::Holder },
    MatrixEntry { name: "claim_vested_cliff", role: Role::Creator },
    MatrixEntry { name: "close_event", role: Role::Creator },
    MatrixEntry { name: "close_poll", role: Role::Anyone("Permissionless poll finalization once quorum or deadline conditions are met.") },
    MatrixEntry { name: "close_proposal", role: Role::Anyone("Permissionless alias for close_poll once quorum or deadline conditions are met.") },
    MatrixEntry { name: "close_snapshot_poll", role: Role::Anyone("Permissionless finalization once poll expiry timestamp has elapsed.") },
    MatrixEntry { name: "compact", role: Role::Admin },
    MatrixEntry { name: "compact_supply", role: Role::Admin },
    MatrixEntry { name: "complete_restore", role: Role::Creator },
    MatrixEntry { name: "configure_auction", role: Role::Creator },
    MatrixEntry { name: "configure_graduated_curve", role: Role::Creator },
    MatrixEntry { name: "configure_protocol_governance", role: Role::Admin },
    MatrixEntry { name: "create_community_poll", role: Role::Creator },
    MatrixEntry { name: "create_event", role: Role::Creator },
    MatrixEntry { name: "create_lockup", role: Role::Holder },
    MatrixEntry { name: "create_poll", role: Role::Admin },
    MatrixEntry { name: "create_proposal", role: Role::Governor },
    MatrixEntry { name: "create_revocable_vested_airdrop", role: Role::Creator },
    MatrixEntry { name: "create_snapshot_poll", role: Role::Creator },
    MatrixEntry { name: "create_tier", role: Role::Creator },
    MatrixEntry { name: "create_vested_airdrop", role: Role::Creator },
    MatrixEntry { name: "create_vesting", role: Role::Creator },
    MatrixEntry { name: "create_vesting_cliff", role: Role::Creator },
    MatrixEntry { name: "declare_dividend", role: Role::Creator },
    MatrixEntry { name: "delegate", role: Role::Admin },
    MatrixEntry { name: "delegate_votes", role: Role::Holder },
    MatrixEntry { name: "deposit_performance_bond", role: Role::Creator },
    MatrixEntry { name: "deprecate", role: Role::Creator },
    MatrixEntry { name: "deprecate_key", role: Role::Creator },
    MatrixEntry { name: "disable_whitelist", role: Role::Creator },
    MatrixEntry { name: "distribute_cycle", role: Role::Admin },
    MatrixEntry { name: "distribute_dividend", role: Role::Creator },
    MatrixEntry { name: "distribute_dividend_claimable", role: Role::Creator },
    MatrixEntry { name: "distribute_protocol_revenue", role: Role::Admin },
    MatrixEntry { name: "distribute_revenue", role: Role::Creator },
    MatrixEntry { name: "distribute_vault_rewards", role: Role::Creator },
    MatrixEntry { name: "early_unstake", role: Role::Holder },
    MatrixEntry { name: "early_unstake_position", role: Role::Holder },
    MatrixEntry { name: "emergency_unlock", role: Role::Admin },
    MatrixEntry { name: "enable_whitelist", role: Role::Creator },
    MatrixEntry { name: "escape_redeem", role: Role::Holder },
    MatrixEntry { name: "evaluate_poll_escalation", role: Role::Anyone("Permissionless quorum-escalation check within the configured evaluation window.") },
    MatrixEntry { name: "execute_action", role: Role::Admin },
    MatrixEntry { name: "execute_config_change", role: Role::Admin },
    MatrixEntry { name: "execute_curve_update", role: Role::Anyone("Permissionless execution of a timelocked curve parameter update once eta has passed.") },
    MatrixEntry { name: "execute_deprecation", role: Role::Admin },
    MatrixEntry { name: "execute_governance_action_v2", role: Role::Governor },
    MatrixEntry { name: "execute_merge", role: Role::Anyone("Permissionless execution of an approved key merge proposal after its timelock elapses.") },
    MatrixEntry { name: "execute_policy_update_v2", role: Role::Admin },
    MatrixEntry { name: "execute_proposal", role: Role::Anyone("Permissionless execution of a passed protocol governance proposal after its timelock elapses.") },
    MatrixEntry { name: "execute_retirement", role: Role::Admin },
    MatrixEntry { name: "execute_split", role: Role::Anyone("Permissionless execution of an approved key split proposal after its timelock elapses.") },
    MatrixEntry { name: "execute_transfer", role: Role::Anyone("Permissionless execution of an accepted key ownership transfer after its timelock elapses.") },
    MatrixEntry { name: "exit_deprecating", role: Role::Holder },
    MatrixEntry { name: "expire_governance_action_v2", role: Role::Anyone("Permissionless state transition marking a governance v2 action expired once past its deadline.") },
    MatrixEntry { name: "finalize_deprecation", role: Role::Anyone("Permissionless deprecation finalization once the deprecation window has expired.") },
    MatrixEntry { name: "finalize_merge", role: Role::Anyone("Permissionless merge finalization once the merge timelock/window has elapsed.") },
    MatrixEntry { name: "finalize_migration_deprecation", role: Role::Anyone("Permissionless finalization once the deprecation window has expired.") },
    MatrixEntry { name: "forward_buy", role: Role::Holder },
    MatrixEntry { name: "freeze", role: Role::Admin },
    MatrixEntry { name: "freeze_key", role: Role::Admin },
    MatrixEntry { name: "freeze_position", role: Role::Holder },
    MatrixEntry { name: "fund_escape_reserve", role: Role::Admin },
    MatrixEntry { name: "fund_retirement_buyback", role: Role::Admin },
    MatrixEntry { name: "global_pause", role: Role::Admin },
    MatrixEntry { name: "global_resume", role: Role::Admin },
    MatrixEntry { name: "grant_role", role: Role::Creator },
    MatrixEntry { name: "initialise_key", role: Role::Creator },
    MatrixEntry { name: "initialize", role: Role::Admin },
    MatrixEntry { name: "manage_transfer_allowlist", role: Role::Creator },
    MatrixEntry { name: "mark_policy_denied_v2", role: Role::Anyone("Permissionless state transition marking a governance v2 action denied when disallowed by active policy.") },
    MatrixEntry { name: "merge", role: Role::Admin },
    MatrixEntry { name: "migrate", role: Role::Admin },
    MatrixEntry { name: "migrate_curve", role: Role::Admin },
    MatrixEntry { name: "migrate_holder_registry", role: Role::Admin },
    MatrixEntry { name: "multi_buy", role: Role::Holder },
    MatrixEntry { name: "pause", role: Role::Admin },
    MatrixEntry { name: "pause_all", role: Role::Admin },
    MatrixEntry { name: "pause_platform", role: Role::Governor },
    MatrixEntry { name: "pause_with_expiry", role: Role::Creator },
    MatrixEntry { name: "post_announcement", role: Role::Creator },
    MatrixEntry { name: "post_announcement_as_co_creator", role: Role::Creator },
    MatrixEntry { name: "propose_action", role: Role::Admin },
    MatrixEntry { name: "propose_config_change", role: Role::Admin },
    MatrixEntry { name: "propose_curve_update", role: Role::Creator },
    MatrixEntry { name: "propose_deprecation", role: Role::Admin },
    MatrixEntry { name: "propose_governance_action_v2", role: Role::Governor },
    MatrixEntry { name: "propose_merge", role: Role::Admin },
    MatrixEntry { name: "propose_pause", role: Role::Creator },
    MatrixEntry { name: "propose_policy_update_v2", role: Role::Admin },
    MatrixEntry { name: "propose_retirement", role: Role::Admin },
    MatrixEntry { name: "propose_split", role: Role::Creator },
    MatrixEntry { name: "propose_transfer", role: Role::Creator },
    MatrixEntry { name: "queue_platform_resume", role: Role::Governor },
    MatrixEntry { name: "queue_rescue", role: Role::Admin },
    MatrixEntry { name: "rate_key", role: Role::Creator },
    MatrixEntry { name: "redeem", role: Role::Holder },
    MatrixEntry { name: "redeem_event", role: Role::Holder },
    MatrixEntry { name: "redeem_payment_asset", role: Role::Admin },
    MatrixEntry { name: "refresh_ttl", role: Role::Admin },
    MatrixEntry { name: "register_alert", role: Role::Holder },
    MatrixEntry { name: "register_creator", role: Role::Creator },
    MatrixEntry { name: "register_key", role: Role::Admin },
    MatrixEntry { name: "register_referral", role: Role::Holder },
    MatrixEntry { name: "reinvest_dividend", role: Role::Creator },
    MatrixEntry { name: "release", role: Role::Holder },
    MatrixEntry { name: "remove_allowlisted_token", role: Role::Admin },
    MatrixEntry { name: "remove_approved_caller", role: Role::Admin },
    MatrixEntry { name: "remove_co_creator", role: Role::Creator },
    MatrixEntry { name: "remove_co_creator_role", role: Role::Creator },
    MatrixEntry { name: "remove_from_blacklist", role: Role::Admin },
    MatrixEntry { name: "remove_from_whitelist", role: Role::Holder },
    MatrixEntry { name: "remove_launch_window_whitelist", role: Role::Creator },
    MatrixEntry { name: "remove_liquidity", role: Role::Holder },
    MatrixEntry { name: "remove_payment_asset", role: Role::Admin },
    MatrixEntry { name: "rescue", role: Role::Admin },
    MatrixEntry { name: "resume_all", role: Role::Admin },
    MatrixEntry { name: "resume_platform", role: Role::Governor },
    MatrixEntry { name: "revoke_delegate", role: Role::Admin },
    MatrixEntry { name: "revoke_delegation", role: Role::Holder },
    MatrixEntry { name: "revoke_role", role: Role::Creator },
    MatrixEntry { name: "revoke_unvested", role: Role::Creator },
    MatrixEntry { name: "rotate_attester", role: Role::Admin },
    MatrixEntry { name: "secondary_market_buy", role: Role::Holder },
    MatrixEntry { name: "self_freeze", role: Role::Holder },
    MatrixEntry { name: "self_unfreeze", role: Role::Holder },
    MatrixEntry { name: "sell", role: Role::Holder },
    MatrixEntry { name: "sell_key", role: Role::Holder },
    MatrixEntry { name: "sell_key_with_slippage", role: Role::Holder },
    MatrixEntry { name: "sell_with", role: Role::Holder },
    MatrixEntry { name: "sell_with_slippage", role: Role::Holder },
    MatrixEntry { name: "send_tip", role: Role::Holder },
    MatrixEntry { name: "set_attester", role: Role::Admin },
    MatrixEntry { name: "set_buy_cooldown", role: Role::Creator },
    MatrixEntry { name: "set_buyback_pool_address", role: Role::Admin },
    MatrixEntry { name: "set_circuit_breaker", role: Role::Admin },
    MatrixEntry { name: "set_circuit_breaker_threshold", role: Role::Admin },
    MatrixEntry { name: "set_co_creator", role: Role::Creator },
    MatrixEntry { name: "set_co_creator_threshold", role: Role::Creator },
    MatrixEntry { name: "set_cooldown", role: Role::Creator },
    MatrixEntry { name: "set_creator_metadata", role: Role::Creator },
    MatrixEntry { name: "set_curve_slope", role: Role::Admin },
    MatrixEntry { name: "set_curve_slope_milestones", role: Role::Admin },
    MatrixEntry { name: "set_discount_tiers", role: Role::Admin },
    MatrixEntry { name: "set_distribution_cycle_length", role: Role::Admin },
    MatrixEntry { name: "set_early_access_mode", role: Role::Creator },
    MatrixEntry { name: "set_early_exit_penalty", role: Role::Creator },
    MatrixEntry { name: "set_escalation_config", role: Role::Admin },
    MatrixEntry { name: "set_fee_config", role: Role::Admin },
    MatrixEntry { name: "set_fee_router", role: Role::Admin },
    MatrixEntry { name: "set_fee_split", role: Role::Admin },
    MatrixEntry { name: "set_fee_tiers", role: Role::Admin },
    MatrixEntry { name: "set_feed_price", role: Role::Admin },
    MatrixEntry { name: "set_flash_loan_guard_ledgers", role: Role::Admin },
    MatrixEntry { name: "set_gate", role: Role::Creator },
    MatrixEntry { name: "set_global_deadline", role: Role::Admin },
    MatrixEntry { name: "set_global_pause_admins", role: Role::Admin },
    MatrixEntry { name: "set_governance_address", role: Role::Admin },
    MatrixEntry { name: "set_governance_multisig", role: Role::Admin },
    MatrixEntry { name: "set_graduated_curve", role: Role::Creator },
    MatrixEntry { name: "set_holder_cap", role: Role::Creator },
    MatrixEntry { name: "set_holding_cap", role: Role::Creator },
    MatrixEntry { name: "set_holding_cap_bound", role: Role::Admin },
    MatrixEntry { name: "set_key_pause_override", role: Role::Governor },
    MatrixEntry { name: "set_key_price", role: Role::Admin },
    MatrixEntry { name: "set_launch_penalty", role: Role::Creator },
    MatrixEntry { name: "set_launch_window", role: Role::Creator },
    MatrixEntry { name: "set_launch_window_bypass_enabled", role: Role::Creator },
    MatrixEntry { name: "set_leaderboard_config", role: Role::Admin },
    MatrixEntry { name: "set_lockup_duration", role: Role::Admin },
    MatrixEntry { name: "set_lp_allocation_bps", role: Role::Admin },
    MatrixEntry { name: "set_lp_contract_address", role: Role::Admin },
    MatrixEntry { name: "set_max_buy_quantity", role: Role::Creator },
    MatrixEntry { name: "set_milestones", role: Role::Admin },
    MatrixEntry { name: "set_min_hold_for_access", role: Role::Admin },
    MatrixEntry { name: "set_min_performance_bond", role: Role::Admin },
    MatrixEntry { name: "set_multisig_admins", role: Role::Governor },
    MatrixEntry { name: "set_oracle_address", role: Role::Admin },
    MatrixEntry { name: "set_oracle_price", role: Role::Admin },
    MatrixEntry { name: "set_oracle_set", role: Role::Admin },
    MatrixEntry { name: "set_oracle_staleness_threshold", role: Role::Admin },
    MatrixEntry { name: "set_payment_asset_rate", role: Role::Admin },
    MatrixEntry { name: "set_payment_asset_staleness", role: Role::Admin },
    MatrixEntry { name: "set_price_ceiling", role: Role::Creator },
    MatrixEntry { name: "set_price_floor", role: Role::Admin },
    MatrixEntry { name: "set_price_retention", role: Role::Admin },
    MatrixEntry { name: "set_protocol_admin", role: Role::Admin },
    MatrixEntry { name: "set_protocol_fee", role: Role::Admin },
    MatrixEntry { name: "set_protocol_fee_recipient", role: Role::Admin },
    MatrixEntry { name: "set_quorum_bps", role: Role::Governor },
    MatrixEntry { name: "set_referral_fee_bps", role: Role::Admin },
    MatrixEntry { name: "set_rescue_threshold", role: Role::Admin },
    MatrixEntry { name: "set_retention_policy", role: Role::Admin },
    MatrixEntry { name: "set_reward_rate", role: Role::Creator },
    MatrixEntry { name: "set_royalty", role: Role::Creator },
    MatrixEntry { name: "set_royalty_by_role", role: Role::Creator },
    MatrixEntry { name: "set_royalty_rate", role: Role::Creator },
    MatrixEntry { name: "set_sell_tax_bps", role: Role::Creator },
    MatrixEntry { name: "set_snapshot_retention", role: Role::Admin },
    MatrixEntry { name: "set_spread_bps", role: Role::Admin },
    MatrixEntry { name: "set_staking_multiplier_tiers", role: Role::Admin },
    MatrixEntry { name: "set_supply_cap", role: Role::Creator },
    MatrixEntry { name: "set_supply_milestones", role: Role::Admin },
    MatrixEntry { name: "set_timelock_delay", role: Role::Admin },
    MatrixEntry { name: "set_trade_limit", role: Role::Admin },
    MatrixEntry { name: "set_transfer_restrictions", role: Role::Creator },
    MatrixEntry { name: "set_treasury_address", role: Role::Admin },
    MatrixEntry { name: "set_trusted_forwarder", role: Role::Admin },
    MatrixEntry { name: "set_twap_buffer_size", role: Role::Admin },
    MatrixEntry { name: "set_volume_brackets", role: Role::Admin },
    MatrixEntry { name: "set_whitelist", role: Role::Creator },
    MatrixEntry { name: "set_xlm_token_address", role: Role::Admin },
    MatrixEntry { name: "stake_extend", role: Role::Holder },
    MatrixEntry { name: "stake_keys", role: Role::Holder },
    MatrixEntry { name: "stake_keys_locked", role: Role::Holder },
    MatrixEntry { name: "submit_rating", role: Role::Holder },
    MatrixEntry { name: "subscribe", role: Role::Holder },
    MatrixEntry { name: "subscribe_access", role: Role::Holder },
    MatrixEntry { name: "swap", role: Role::Holder },
    MatrixEntry { name: "take_leaderboard_snapshot", role: Role::Admin },
    MatrixEntry { name: "take_snapshot", role: Role::Admin },
    MatrixEntry { name: "take_snapshot_governance", role: Role::Governor },
    MatrixEntry { name: "topup_reward_pool", role: Role::Holder },
    MatrixEntry { name: "transfer_and_call", role: Role::Holder },
    MatrixEntry { name: "transfer_from", role: Role::Holder },
    MatrixEntry { name: "transfer_keys", role: Role::Holder },
    MatrixEntry { name: "unfreeze", role: Role::Admin },
    MatrixEntry { name: "unfreeze_key", role: Role::Admin },
    MatrixEntry { name: "unfreeze_position", role: Role::Holder },
    MatrixEntry { name: "unpause", role: Role::Admin },
    MatrixEntry { name: "unstake_keys", role: Role::Holder },
    MatrixEntry { name: "update_config", role: Role::Admin },
    MatrixEntry { name: "update_creator_fee_recipient", role: Role::Creator },
    MatrixEntry { name: "update_holder_cap", role: Role::Creator },
    MatrixEntry { name: "update_metadata", role: Role::Creator },
    MatrixEntry { name: "update_protocol_fee_recipient", role: Role::Admin },
    MatrixEntry { name: "update_whitelist", role: Role::Holder },
    MatrixEntry { name: "upgrade", role: Role::Admin },
    MatrixEntry { name: "vault_deposit", role: Role::Holder },
    MatrixEntry { name: "vault_withdraw", role: Role::Holder },
    MatrixEntry { name: "vote", role: Role::Holder },
    MatrixEntry { name: "vote_merge", role: Role::Holder },
    MatrixEntry { name: "withdraw_treasury", role: Role::Admin },
];

const READ_ONLY_ENTRYPOINTS: &[&str] = &[
    "aggregate_price",
    "attestation_payload",
    "balance_at",
    "can_co_creator_perform",
    "ceiling_status",
    "check_access",
    "check_lockup",
    "check_schema_version",
    "compute_fees_for_payment",
    "current_curve_slope_milestone",
    "encode_governance_action_v2",
    "escape_enabled",
    "from_internal",
    "get_action",
    "get_active_fee_tier",
    "get_alerts",
    "get_allowance",
    "get_analytics",
    "get_announcements",
    "get_attester",
    "get_auction_config",
    "get_balance",
    "get_bid_ask_price",
    "get_bond_status",
    "get_bundle_quote",
    "get_buy_cooldown",
    "get_buy_quote",
    "get_buyback_pool_balance",
    "get_buyback_quote",
    "get_circuit_breaker",
    "get_claimable_dividend",
    "get_co_creator",
    "get_co_creator_approval_count",
    "get_co_creator_fee_balance",
    "get_co_creator_role",
    "get_co_creator_threshold",
    "get_co_creators",
    "get_community_poll",
    "get_cooldown_remaining",
    "get_cooldown_status",
    "get_created_at_ledger",
    "get_creator",
    "get_creator_details",
    "get_creator_fee_balance",
    "get_creator_fee_bps",
    "get_creator_fee_config",
    "get_creator_fee_recipient",
    "get_creator_holder_count",
    "get_creator_lifecycle",
    "get_creator_metadata",
    "get_creator_supply",
    "get_creator_treasury_share",
    "get_creators_batch",
    "get_cumulative_window_purchases",
    "get_current_fee",
    "get_current_fee_bps",
    "get_current_milestone",
    "get_curve_exponent",
    "get_curve_preset",
    "get_curve_slope",
    "get_deferred_payout",
    "get_delegate",
    "get_deprecation_proposal",
    "get_deprecation_status",
    "get_dynamic_fee_view",
    "get_early_exit_penalty_bps",
    "get_escalation_config",
    "get_escalation_status",
    "get_escape_reserve",
    "get_fee_config",
    "get_fee_discount",
    "get_fee_router",
    "get_fee_split",
    "get_flash_loan_guard_ledgers",
    "get_freeze_log",
    "get_gate_config",
    "get_global_deadline",
    "get_global_pause_admins",
    "get_global_trading_paused",
    "get_governance_action_nonce_v2",
    "get_governance_action_v2",
    "get_governance_address",
    "get_governance_approval_v2",
    "get_governance_multisig_v2",
    "get_graduated_curve",
    "get_graduated_exponent",
    "get_holder_cap",
    "get_holder_count",
    "get_holder_key_count",
    "get_holder_registry",
    "get_holder_registry_at",
    "get_holder_registry_count",
    "get_holder_registry_range",
    "get_holding_cap",
    "get_is_paused",
    "get_key_balance",
    "get_key_decimals",
    "get_key_market_stats",
    "get_key_metadata",
    "get_key_name",
    "get_key_owner",
    "get_key_rating",
    "get_key_rolling_volume",
    "get_key_stats",
    "get_key_status",
    "get_key_symbol",
    "get_launch_penalty_bps",
    "get_launch_window_cap",
    "get_leaderboard",
    "get_leaderboard_config",
    "get_leaderboard_ledgers",
    "get_liquid_balance",
    "get_locked_allocation",
    "get_locked_key_balance",
    "get_lockup_duration",
    "get_logic_address",
    "get_lp_contract_address",
    "get_lp_pool_fee_balance",
    "get_lp_pool_rewards",
    "get_lp_position",
    "get_lp_rewards",
    "get_lp_total_liquidity",
    "get_max_buy_quantity",
    "get_max_supply",
    "get_merge_proposal",
    "get_merge_status",
    "get_metadata",
    "get_min_hold_for_access",
    "get_multi_buy_budget",
    "get_multisig_admins",
    "get_nonce",
    "get_oracle_address",
    "get_oracle_price",
    "get_pause_state",
    "get_payment_asset_rate",
    "get_payment_asset_reserve",
    "get_payment_base_reserve",
    "get_platform_pause",
    "get_platform_resume_eta",
    "get_policy_update_v2",
    "get_poll_result",
    "get_poll_results",
    "get_position_frozen",
    "get_previous_wasm",
    "get_price",
    "get_price_at_supply",
    "get_price_floor",
    "get_price_impact",
    "get_price_retention",
    "get_price_snapshot_count",
    "get_protocol_admin",
    "get_protocol_fee_bps",
    "get_protocol_fee_recipient",
    "get_protocol_fee_view",
    "get_protocol_proposal",
    "get_protocol_recipient_balance",
    "get_protocol_state_version",
    "get_protocol_status",
    "get_protocol_trade_fee",
    "get_protocol_treasury_share_bps",
    "get_quorum_bps",
    "get_referral_earnings",
    "get_referral_stats",
    "get_referrer",
    "get_reputation",
    "get_rescue_threshold",
    "get_retention_policy",
    "get_retirement_pool_balance",
    "get_retirement_proposal",
    "get_revenue_pool",
    "get_revenue_share",
    "get_reward_pool_balance",
    "get_reward_rate",
    "get_royalty_config",
    "get_royalty_rate",
    "get_self_frozen_balance",
    "get_sell_quote",
    "get_sell_tax_bps",
    "get_snapshot_balance",
    "get_snapshot_meta",
    "get_snapshot_retention",
    "get_split_proposal",
    "get_spread_bps",
    "get_stake_unlock_ledger",
    "get_staked_balance",
    "get_staking_multiplier_tiers",
    "get_staking_position",
    "get_staking_rewards_pool",
    "get_staking_weight",
    "get_storage_version",
    "get_subscription",
    "get_supply",
    "get_supply_info",
    "get_supply_milestones",
    "get_tally",
    "get_tier",
    "get_tier_subscription",
    "get_timelock_delay",
    "get_timelock_proposal",
    "get_tip_history",
    "get_total_key_supply",
    "get_total_staked",
    "get_total_tips",
    "get_trade_limits",
    "get_transfer_proposal",
    "get_transfer_restrictions",
    "get_treasury_address",
    "get_treasury_balance",
    "get_trusted_forwarder",
    "get_twap",
    "get_twap_buffer_size",
    "get_twap_price",
    "get_twap_seconds",
    "get_twap_snapshots",
    "get_unclaimed_dividend",
    "get_unique_trader_count",
    "get_upgrade_approvals",
    "get_upgrade_target",
    "get_vault_pending_rewards",
    "get_vault_share",
    "get_vault_total_shares",
    "get_version",
    "get_vested_airdrop",
    "get_vested_position",
    "get_vesting_info",
    "get_vesting_schedule",
    "get_volume",
    "get_volume_brackets",
    "get_vote_delegate",
    "get_vote_delegators",
    "get_vote_snapshot",
    "get_voting_weight",
    "get_wallet_rolling_volume",
    "get_wallet_whitelist_status",
    "get_weighted_reputation",
    "get_whitelist_status",
    "get_xlm_token_address",
    "governance_schema_version",
    "has_gated_access",
    "has_role",
    "has_traded",
    "hash_governance_action_v2",
    "is_approved_caller",
    "is_auction_pending",
    "is_creator_registered",
    "is_governance_policy_enabled_v2",
    "is_key_frozen",
    "is_key_paused",
    "is_paused",
    "is_policy_allowed_v2",
    "is_protocol_config_initialized",
    "is_subscribed",
    "is_token_allowlisted",
    "is_wallet_blacklisted",
    "is_whitelisted",
    "multi_buy_creator_supply",
    "oracle_report",
    "payment_assets",
    "query_price",
    "redeemed_count",
    "redemption_of",
    "rescuable",
    "simulate_buy",
    "simulate_sell",
    "supply_at",
    "to_internal",
    "tracked_balance",
    "verify_attestation",
    "vested_amount",
];

// ── Harness helpers ─────────────────────────────────────────────────────────

struct MatrixSetup {
    env: Env,
    client: CreatorKeysContractClient<'static>,
    contract_id: Address,
    admin: Address,
    creator: Address,
    holder: Address,
    stranger: Address,
}

fn setup() -> MatrixSetup {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(CreatorKeysContract, ());
    let client: CreatorKeysContractClient<'static> =
        CreatorKeysContractClient::new(&env, &contract_id);
    let admin = set_pricing_and_fees(&env, &client, 1_000, 9_000, 1_000);
    let creator = register_test_creator(&env, &client, "matrixcr");
    let holder = Address::generate(&env);
    let stranger = Address::generate(&env);
    // Give `holder` 3 keys so holder-gated operations have sufficient balance.
    client.buy_keys(&creator, &holder, &3, &50_000, &None);
    advance_ledger(&env, 1, 10);
    MatrixSetup {
        env,
        client,
        contract_id,
        admin,
        creator,
        holder,
        stranger,
    }
}

fn advance_ledger(env: &Env, seq_delta: u32, ts_delta: u64) {
    let mut info = env.ledger().get();
    info.sequence_number = info.sequence_number.saturating_add(seq_delta);
    info.timestamp = info.timestamp.saturating_add(ts_delta);
    env.ledger().set(info);
}

fn expected_invocation(
    env: &Env,
    contract: &Address,
    fn_name: &str,
    args: Vec<Val>,
) -> AuthorizedInvocation {
    AuthorizedInvocation {
        function: AuthorizedFunction::Contract((contract.clone(), Symbol::new(env, fn_name), args)),
        sub_invocations: std::vec![],
    }
}

fn mock_single_auth(
    env: &Env,
    signer: &Address,
    contract: &Address,
    fn_name: &str,
    args: &Vec<Val>,
) {
    env.set_auths(&[]);
    env.mock_auths(&[MockAuth {
        address: signer,
        invoke: &MockAuthInvoke {
            contract,
            fn_name,
            args: args.clone(),
            sub_invokes: &[],
        },
    }]);
}

/// Core table-driven check for a protected entrypoint:
/// 1. Asserts `fn_name` is registered in `AUTH_MATRIX` with `expected_role`.
/// 2. Calls with `env.set_auths(&[])` and asserts it reverts.
/// 3. Calls with `wrong_signer` authorizing the call and asserts it reverts.
/// 4. Calls with `expected_signer` authorizing the call, asserts it succeeds,
///    and checks `env.auths()` matches `(expected_signer, contract, fn_name, args)`.
fn verify_protected_entrypoint<R, E, F>(
    s: &MatrixSetup,
    fn_name: &str,
    expected_role: Role,
    expected_signer: &Address,
    wrong_signer: &Address,
    args: Vec<Val>,
    mut invoke: F,
) where
    F: FnMut() -> Result<R, E>,
{
    let entry = AUTH_MATRIX
        .iter()
        .find(|e| e.name == fn_name)
        .unwrap_or_else(|| panic!("entrypoint `{fn_name}` missing from AUTH_MATRIX"));
    assert_eq!(
        entry.role, expected_role,
        "matrix role mismatch for `{fn_name}`"
    );

    // 1. No auth -> must revert.
    s.env.set_auths(&[]);
    assert!(
        invoke().is_err(),
        "`{fn_name}` must revert when called with no auth (env.set_auths(&[]))"
    );

    // 2. Wrong signer -> must revert.
    mock_single_auth(&s.env, wrong_signer, &s.contract_id, fn_name, &args);
    assert!(
        invoke().is_err(),
        "`{fn_name}` must revert when signed by wrong address"
    );

    // 3. Correct signer -> must succeed and record exact auth entry.
    mock_single_auth(&s.env, expected_signer, &s.contract_id, fn_name, &args);
    assert!(
        invoke().is_ok(),
        "`{fn_name}` must succeed when signed by expected role"
    );
    assert_eq!(
        s.env.auths(),
        std::vec![(
            expected_signer.clone(),
            expected_invocation(&s.env, &s.contract_id, fn_name, args),
        )],
        "recorded env.auths() mismatch for `{fn_name}`"
    );
}

/// Verifies that a role-gated entrypoint rejects a non-authorized caller even
/// when that wrong caller provides their own valid signature.
fn verify_wrong_role_caller_reverts<R, E, F>(
    s: &MatrixSetup,
    fn_name: &str,
    wrong_caller: &Address,
    wrong_args: Vec<Val>,
    mut invoke: F,
) where
    F: FnMut() -> Result<R, E>,
{
    mock_single_auth(&s.env, wrong_caller, &s.contract_id, fn_name, &wrong_args);
    assert!(
        invoke().is_err(),
        "`{fn_name}` must reject wrong role caller even with valid signature"
    );
}

/// Verifies an intentionally permissionless (`Role::Anyone`) entrypoint succeeds
/// with `env.set_auths(&[])` and requires no recorded authorizations.
fn verify_permissionless_entrypoint<R, E, F>(s: &MatrixSetup, fn_name: &str, mut invoke: F)
where
    F: FnMut() -> Result<R, E>,
{
    let entry = AUTH_MATRIX
        .iter()
        .find(|e| e.name == fn_name)
        .unwrap_or_else(|| panic!("entrypoint `{fn_name}` missing from AUTH_MATRIX"));
    match entry.role {
        Role::Anyone(reason) => assert!(
            !reason.trim().is_empty(),
            "permissionless entrypoint `{fn_name}` must state a reason"
        ),
        other => panic!("expected Role::Anyone for `{fn_name}`, found {other:?}"),
    }

    s.env.set_auths(&[]);
    assert!(
        invoke().is_ok(),
        "permissionless entrypoint `{fn_name}` must succeed with no auth"
    );
    assert!(
        s.env.auths().is_empty(),
        "permissionless entrypoint `{fn_name}` must not require auth"
    );
}

// ── Admin role matrix tests ─────────────────────────────────────────────────

#[test]
fn admin_entrypoints_enforce_authorization_matrix() {
    let s = setup();
    let env = &s.env;

    // set_key_price
    {
        let args: Vec<Val> = (s.admin.clone(), 2_000i128).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_key_price",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_key_price(&s.admin, &2_000),
        );
        verify_wrong_role_caller_reverts(
            &s,
            "set_key_price",
            &s.stranger,
            (s.stranger.clone(), 2_500i128).into_val(env),
            || s.client.try_set_key_price(&s.stranger, &2_500),
        );
    }

    // set_fee_config
    {
        let args: Vec<Val> = (s.admin.clone(), 8_500u32, 1_500u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_fee_config",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_fee_config(&s.admin, &8_500, &1_500),
        );
        verify_wrong_role_caller_reverts(
            &s,
            "set_fee_config",
            &s.stranger,
            (s.stranger.clone(), 8_000u32, 2_000u32).into_val(env),
            || s.client.try_set_fee_config(&s.stranger, &8_000, &2_000),
        );
    }

    // set_treasury_address
    {
        let treasury = Address::generate(env);
        let args: Vec<Val> = (s.admin.clone(), treasury.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_treasury_address",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_treasury_address(&s.admin, &treasury),
        );
        verify_wrong_role_caller_reverts(
            &s,
            "set_treasury_address",
            &s.stranger,
            (s.stranger.clone(), treasury.clone()).into_val(env),
            || s.client.try_set_treasury_address(&s.stranger, &treasury),
        );
    }

    // set_protocol_fee_recipient
    {
        let recipient = Address::generate(env);
        let args: Vec<Val> = (s.admin.clone(), recipient.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_protocol_fee_recipient",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || {
                s.client
                    .try_set_protocol_fee_recipient(&s.admin, &recipient)
            },
        );
    }

    // set_trusted_forwarder (regression test for missing admin.require_auth() fixed in #1306)
    {
        let forwarder = Address::generate(env);
        let args: Vec<Val> = (s.admin.clone(), forwarder.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_trusted_forwarder",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_trusted_forwarder(&s.admin, &forwarder),
        );
        verify_wrong_role_caller_reverts(
            &s,
            "set_trusted_forwarder",
            &s.stranger,
            (s.stranger.clone(), forwarder.clone()).into_val(env),
            || s.client.try_set_trusted_forwarder(&s.stranger, &forwarder),
        );
    }

    // set_milestones
    {
        let milestones = Vec::from_array(
            env,
            [supply_milestones::MilestoneTier {
                supply: 1,
                fee_bps: 500,
            }],
        );
        let args: Vec<Val> = (s.admin.clone(), s.creator.clone(), milestones.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_milestones",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || {
                s.client
                    .try_set_milestones(&s.admin, &s.creator, &milestones)
            },
        );
    }

    // set_volume_brackets
    {
        let brackets = Vec::from_array(
            env,
            [dynamic_fees::VolumeBracket {
                min_volume: 0,
                fee_bps: 250,
            }],
        );
        let args: Vec<Val> = (s.admin.clone(), brackets.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_volume_brackets",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_volume_brackets(&s.admin, &brackets),
        );
    }

    // set_circuit_breaker
    {
        let breaker: Option<Address> = None;
        let args: Vec<Val> = (s.admin.clone(), breaker.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_circuit_breaker",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_circuit_breaker(&s.admin, &breaker),
        );
    }

    // allowlist_token & remove_allowlisted_token
    {
        let token = Address::generate(env);
        let args: Vec<Val> = (s.admin.clone(), token.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "allowlist_token",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args.clone(),
            || s.client.try_allowlist_token(&s.admin, &token),
        );
        verify_protected_entrypoint(
            &s,
            "remove_allowlisted_token",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_remove_allowlisted_token(&s.admin, &token),
        );
    }

    // set_min_performance_bond & set_xlm_token_address
    {
        let xlm = env
            .register_stellar_asset_contract_v2(Address::generate(env))
            .address();
        s.env.mock_all_auths();
        s.client.allowlist_token(&s.admin, &xlm);

        let args: Vec<Val> = (s.admin.clone(), 5_000i128).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_min_performance_bond",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_min_performance_bond(&s.admin, &5_000),
        );

        let args: Vec<Val> = (s.admin.clone(), xlm.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_xlm_token_address",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_xlm_token_address(&s.admin, &xlm),
        );
    }

    // set_rescue_threshold
    {
        let token = Address::generate(env);
        let args: Vec<Val> = (s.admin.clone(), token.clone(), 1_000i128).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_rescue_threshold",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_rescue_threshold(&s.admin, &token, &1_000),
        );
    }

    // set_attester
    {
        let pubkey = BytesN::from_array(env, &[7u8; 32]);
        let args: Vec<Val> = (s.admin.clone(), pubkey.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_attester",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_attester(&s.admin, &pubkey),
        );
    }

    // pause & unpause
    {
        let args: Vec<Val> = (s.admin.clone(),).into_val(env);
        verify_protected_entrypoint(
            &s,
            "pause",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args.clone(),
            || s.client.try_pause(&s.admin),
        );
        verify_protected_entrypoint(
            &s,
            "unpause",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_unpause(&s.admin),
        );
    }

    // freeze_key & unfreeze_key
    {
        let reason = String::from_str(env, "incident");
        let args: Vec<Val> = (s.admin.clone(), s.creator.clone(), reason.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "freeze_key",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_freeze_key(&s.admin, &s.creator, &reason),
        );
        let unfreeze_args: Vec<Val> = (s.admin.clone(), s.creator.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "unfreeze_key",
            Role::Admin,
            &s.admin,
            &s.stranger,
            unfreeze_args,
            || s.client.try_unfreeze_key(&s.admin, &s.creator),
        );
    }

    // set_timelock_delay
    {
        let args: Vec<Val> = (s.admin.clone(), 86_400u64).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_timelock_delay",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_timelock_delay(&s.admin, &86_400),
        );
    }

    // compact & compact_supply
    {
        let args: Vec<Val> =
            (s.admin.clone(), s.holder.clone(), s.creator.clone(), 0u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "compact",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_compact(&s.admin, &s.holder, &s.creator, &0),
        );
        let supply_args: Vec<Val> = (s.admin.clone(), s.creator.clone(), 0u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "compact_supply",
            Role::Admin,
            &s.admin,
            &s.stranger,
            supply_args,
            || s.client.try_compact_supply(&s.admin, &s.creator, &0),
        );
    }

    // configure_protocol_governance
    {
        let args: Vec<Val> = (s.admin.clone(), s.creator.clone(), 1u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "configure_protocol_governance",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || {
                s.client
                    .try_configure_protocol_governance(&s.admin, &s.creator, &1)
            },
        );
    }

    // set_fee_split
    {
        let args: Vec<Val> = (
            s.admin.clone(),
            s.creator.clone(),
            3_000u32,
            5_000u32,
            2_000u32,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_fee_split",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || {
                s.client
                    .try_set_fee_split(&s.admin, &s.creator, &3_000, &5_000, &2_000)
            },
        );
        verify_wrong_role_caller_reverts(
            &s,
            "set_fee_split",
            &s.stranger,
            (
                s.stranger.clone(),
                s.creator.clone(),
                3_000u32,
                5_000u32,
                2_000u32,
            )
                .into_val(env),
            || {
                s.client
                    .try_set_fee_split(&s.stranger, &s.creator, &3_000, &5_000, &2_000)
            },
        );
    }

    // set_protocol_admin (last so earlier admin calls keep using `s.admin`)
    {
        let next_admin = Address::generate(env);
        let args: Vec<Val> = (s.admin.clone(), next_admin.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_protocol_admin",
            Role::Admin,
            &s.admin,
            &s.stranger,
            args,
            || s.client.try_set_protocol_admin(&s.admin, &next_admin),
        );
    }
}

// ── Creator role matrix tests ───────────────────────────────────────────────

#[test]
fn creator_entrypoints_enforce_authorization_matrix() {
    let s = setup();
    let env = &s.env;

    // register_creator
    {
        let new_creator = Address::generate(env);
        let params = RegisterCreatorParams {
            creator: new_creator.clone(),
            handle: String::from_str(env, "newcreator"),
        };
        let args: Vec<Val> = (
            params.clone(),
            None::<creator_keys::LockedAllocation>,
            None::<u32>,
            None::<u32>,
            None::<creator_keys::CurvePreset>,
            None::<creator_keys::CoCreatorConfig>,
            None::<creator_keys::WhitelistConfig>,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "register_creator",
            Role::Creator,
            &new_creator,
            &s.stranger,
            args,
            || {
                s.client
                    .try_register_creator(&params, &None, &None, &None, &None, &None, &None)
            },
        );
    }

    // set_creator_metadata
    {
        let meta = CreatorMetadataV1 {
            display_name: String::from_str(env, "Matrix Creator"),
            bio: String::from_str(env, "Bio"),
            avatar_url: String::from_str(env, "https://example.com/a.png"),
            social_links: Vec::new(env),
            website_url: String::from_str(env, "https://example.com"),
        };
        let args: Vec<Val> = (s.creator.clone(), meta.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_creator_metadata",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || s.client.try_set_creator_metadata(&s.creator, &meta),
        );
    }

    // update_creator_fee_recipient
    {
        let new_recipient = Address::generate(env);
        let args: Vec<Val> = (s.creator.clone(), new_recipient.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "update_creator_fee_recipient",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || {
                s.client
                    .try_update_creator_fee_recipient(&s.creator, &new_recipient)
            },
        );
    }

    // buyback (creator buys 1 key first so creator holds balance)
    {
        s.env.mock_all_auths();
        s.client.buy_key(&s.creator, &s.creator, &10_000, &None);
        advance_ledger(env, 1, 10);
        let args: Vec<Val> = (
            s.creator.clone(),
            s.creator.clone(),
            1u32,
            10_000i128,
            None::<i128>,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "buyback",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || {
                s.client
                    .try_buyback(&s.creator, &s.creator, &1, &10_000, &None)
            },
        );
        verify_wrong_role_caller_reverts(
            &s,
            "buyback",
            &s.stranger,
            (
                s.creator.clone(),
                s.stranger.clone(),
                1u32,
                10_000i128,
                None::<i128>,
            )
                .into_val(env),
            || {
                s.client
                    .try_buyback(&s.creator, &s.stranger, &1, &10_000, &None)
            },
        );
    }

    // set_reward_rate
    {
        let args: Vec<Val> = (s.creator.clone(), s.creator.clone(), 500u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_reward_rate",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || s.client.try_set_reward_rate(&s.creator, &s.creator, &500),
        );
    }

    // create_event & close_event
    {
        let now = env.ledger().sequence();
        let params = EventParams {
            creator: s.creator.clone(),
            key_id: s.creator.clone(),
            event_id: 1,
            min_balance: 1,
            max_redemptions: 10,
            start_ledger: now,
            end_ledger: now + 100,
            lock_on_redeem: false,
        };
        let args: Vec<Val> = (params.clone(),).into_val(env);
        verify_protected_entrypoint(
            &s,
            "create_event",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || s.client.try_create_event(&params),
        );

        let close_args: Vec<Val> = (s.creator.clone(), s.creator.clone(), 1u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "close_event",
            Role::Creator,
            &s.creator,
            &s.stranger,
            close_args,
            || s.client.try_close_event(&s.creator, &s.creator, &1),
        );
    }

    // set_gate
    {
        let args: Vec<Val> =
            (s.creator.clone(), content_gating::GateType::Holder, 1u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_gate",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || {
                s.client
                    .try_set_gate(&s.creator, &content_gating::GateType::Holder, &1)
            },
        );
    }

    // grant_role & revoke_role
    {
        let member = Address::generate(env);
        let args: Vec<Val> = (
            s.creator.clone(),
            member.clone(),
            acl_roles::Role::Moderator,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "grant_role",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args.clone(),
            || {
                s.client
                    .try_grant_role(&s.creator, &member, &acl_roles::Role::Moderator)
            },
        );
        verify_protected_entrypoint(
            &s,
            "revoke_role",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || {
                s.client
                    .try_revoke_role(&s.creator, &member, &acl_roles::Role::Moderator)
            },
        );
    }

    // set_transfer_restrictions & manage_transfer_allowlist
    {
        let args: Vec<Val> = (s.creator.clone(), true, 0u64).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_transfer_restrictions",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || {
                s.client
                    .try_set_transfer_restrictions(&s.creator, &true, &0)
            },
        );
        let allow_args: Vec<Val> = (s.creator.clone(), s.holder.clone(), true).into_val(env);
        verify_protected_entrypoint(
            &s,
            "manage_transfer_allowlist",
            Role::Creator,
            &s.creator,
            &s.stranger,
            allow_args,
            || {
                s.client
                    .try_manage_transfer_allowlist(&s.creator, &s.holder, &true)
            },
        );
    }

    // set_sell_tax_bps
    {
        let args: Vec<Val> = (s.creator.clone(), s.creator.clone(), 200u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_sell_tax_bps",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || s.client.try_set_sell_tax_bps(&s.creator, &s.creator, &200),
        );
    }

    // create_snapshot_poll
    {
        let question = String::from_str(env, "Upgrade?");
        let options = Vec::from_array(
            env,
            [String::from_str(env, "Yes"), String::from_str(env, "No")],
        );
        let args: Vec<Val> = (
            s.creator.clone(),
            s.creator.clone(),
            question.clone(),
            options.clone(),
            3_600u64,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "create_snapshot_poll",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || {
                s.client
                    .try_create_snapshot_poll(&s.creator, &s.creator, &question, &options, &3_600)
            },
        );
    }

    // set_price_ceiling
    {
        let args: Vec<Val> = (s.creator.clone(), 50_000i128, 10u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "set_price_ceiling",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || s.client.try_set_price_ceiling(&s.creator, &50_000, &10),
        );
    }

    // add_co_creator & remove_co_creator_role
    {
        let partner = Address::generate(env);
        let args: Vec<Val> = (
            s.creator.clone(),
            s.creator.clone(),
            partner.clone(),
            CoCreatorRole::Content,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "add_co_creator",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || {
                s.client.try_add_co_creator(
                    &s.creator,
                    &s.creator,
                    &partner,
                    &CoCreatorRole::Content,
                )
            },
        );
        let remove_args: Vec<Val> =
            (s.creator.clone(), s.creator.clone(), partner.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "remove_co_creator_role",
            Role::Creator,
            &s.creator,
            &s.stranger,
            remove_args,
            || {
                s.client
                    .try_remove_co_creator_role(&s.creator, &s.creator, &partner)
            },
        );
    }

    // create_community_poll
    {
        let question_hash = BytesN::from_array(env, &[7u8; 32]);
        let expires_ledger = env.ledger().sequence() + 100;
        let args: Vec<Val> = (
            s.creator.clone(),
            s.creator.clone(),
            question_hash.clone(),
            2u32,
            expires_ledger,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "create_community_poll",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || {
                s.client.try_create_community_poll(
                    &s.creator,
                    &s.creator,
                    &question_hash,
                    &2,
                    &expires_ledger,
                )
            },
        );
        verify_wrong_role_caller_reverts(
            &s,
            "create_community_poll",
            &s.stranger,
            (
                s.stranger.clone(),
                s.creator.clone(),
                question_hash.clone(),
                2u32,
                expires_ledger,
            )
                .into_val(env),
            || {
                s.client.try_create_community_poll(
                    &s.stranger,
                    &s.creator,
                    &question_hash,
                    &2,
                    &expires_ledger,
                )
            },
        );
    }

    // propose_transfer & cancel_transfer
    {
        let new_owner = Address::generate(env);
        let args: Vec<Val> = (s.creator.clone(), new_owner.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "propose_transfer",
            Role::Creator,
            &s.creator,
            &s.stranger,
            args,
            || s.client.try_propose_transfer(&s.creator, &new_owner),
        );

        let cancel_args: Vec<Val> = (0u32,).into_val(env);
        verify_protected_entrypoint(
            &s,
            "cancel_transfer",
            Role::Creator,
            &s.creator,
            &s.stranger,
            cancel_args,
            || s.client.try_cancel_transfer(&0),
        );
    }
}

// ── Holder role matrix tests ────────────────────────────────────────────────

#[test]
fn holder_entrypoints_enforce_authorization_matrix() {
    let s = setup();
    let env = &s.env;

    // buy_key
    {
        let args: Vec<Val> = (
            s.creator.clone(),
            s.holder.clone(),
            10_000i128,
            None::<i128>,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "buy_key",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || s.client.try_buy_key(&s.creator, &s.holder, &10_000, &None),
        );
    }

    // buy_keys
    {
        let args: Vec<Val> = (
            s.creator.clone(),
            s.holder.clone(),
            2u32,
            50_000i128,
            None::<i128>,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "buy_keys",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || {
                s.client
                    .try_buy_keys(&s.creator, &s.holder, &2, &50_000, &None)
            },
        );
    }

    // sell_key
    {
        advance_ledger(env, 1, 10);
        let args: Vec<Val> = (s.creator.clone(), s.holder.clone(), None::<i128>).into_val(env);
        verify_protected_entrypoint(
            &s,
            "sell_key",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || s.client.try_sell_key(&s.creator, &s.holder, &None),
        );
    }

    // transfer_keys
    {
        let recipient = Address::generate(env);
        let args: Vec<Val> =
            (s.creator.clone(), s.holder.clone(), recipient.clone(), 1u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "transfer_keys",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || {
                s.client
                    .try_transfer_keys(&s.creator, &s.holder, &recipient, &1)
            },
        );
    }

    // approve
    {
        let spender = Address::generate(env);
        let args: Vec<Val> =
            (s.holder.clone(), spender.clone(), s.creator.clone(), 1u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "approve",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || s.client.try_approve(&s.holder, &spender, &s.creator, &1),
        );
    }

    // swap
    {
        let args: Vec<Val> = (
            s.creator.clone(),
            s.holder.clone(),
            1u32,
            SwapDirection::Buy,
            0u32,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "swap",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || {
                s.client
                    .try_swap(&s.creator, &s.holder, &1, &SwapDirection::Buy, &0)
            },
        );
    }

    // delegate_votes & revoke_delegation
    {
        let delegate = Address::generate(env);
        let args: Vec<Val> = (s.holder.clone(), s.creator.clone(), delegate.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "delegate_votes",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || {
                s.client
                    .try_delegate_votes(&s.holder, &s.creator, &delegate)
            },
        );
        let revoke_args: Vec<Val> = (s.holder.clone(), s.creator.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "revoke_delegation",
            Role::Holder,
            &s.holder,
            &s.stranger,
            revoke_args,
            || s.client.try_revoke_delegation(&s.holder, &s.creator),
        );
    }

    // redeem_event (regression test for missing holder.require_auth() fixed in #1306)
    {
        let now = env.ledger().sequence();
        s.env.mock_all_auths();
        s.client.create_event(&EventParams {
            creator: s.creator.clone(),
            key_id: s.creator.clone(),
            event_id: 42,
            min_balance: 1,
            max_redemptions: 5,
            start_ledger: now,
            end_ledger: now + 50,
            lock_on_redeem: true,
        });
        let args: Vec<Val> = (s.holder.clone(), s.creator.clone(), 42u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "redeem_event",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || s.client.try_redeem_event(&s.holder, &s.creator, &42),
        );
    }

    // send_tip
    {
        let args: Vec<Val> =
            (s.creator.clone(), s.holder.clone(), 500i128, None::<String>).into_val(env);
        verify_protected_entrypoint(
            &s,
            "send_tip",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || s.client.try_send_tip(&s.creator, &s.holder, &500, &None),
        );
    }

    // register_alert & cancel_alert
    {
        let args: Vec<Val> = (
            s.creator.clone(),
            s.holder.clone(),
            price_alerts::AlertDirection::Above,
            5_000i128,
        )
            .into_val(env);
        verify_protected_entrypoint(
            &s,
            "register_alert",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || {
                s.client.try_register_alert(
                    &s.creator,
                    &s.holder,
                    &price_alerts::AlertDirection::Above,
                    &5_000,
                )
            },
        );
        let cancel_args: Vec<Val> = (s.holder.clone(), 1u64).into_val(env);
        verify_protected_entrypoint(
            &s,
            "cancel_alert",
            Role::Holder,
            &s.holder,
            &s.stranger,
            cancel_args,
            || s.client.try_cancel_alert(&s.holder, &1),
        );
    }

    // add_liquidity, claim_lp_rewards, remove_liquidity
    {
        let add_args: Vec<Val> = (s.creator.clone(), s.holder.clone(), 1_000i128).into_val(env);
        verify_protected_entrypoint(
            &s,
            "add_liquidity",
            Role::Holder,
            &s.holder,
            &s.stranger,
            add_args,
            || s.client.try_add_liquidity(&s.creator, &s.holder, &1_000),
        );

        s.env.set_auths(&[]);
        s.client.accrue_lp_trading_fee(&s.creator, &2_000);

        let claim_args: Vec<Val> = (1u64,).into_val(env);
        verify_protected_entrypoint(
            &s,
            "claim_lp_rewards",
            Role::Holder,
            &s.holder,
            &s.stranger,
            claim_args,
            || s.client.try_claim_lp_rewards(&1),
        );

        let remove_args: Vec<Val> = (1u64,).into_val(env);
        verify_protected_entrypoint(
            &s,
            "remove_liquidity",
            Role::Holder,
            &s.holder,
            &s.stranger,
            remove_args,
            || s.client.try_remove_liquidity(&1),
        );
    }

    // vote (live-weight community poll)
    {
        let question_hash = BytesN::from_array(env, &[9u8; 32]);
        let expires_ledger = env.ledger().sequence() + 100;
        s.env.mock_all_auths();
        let poll_id = s.client.create_community_poll(
            &s.creator,
            &s.creator,
            &question_hash,
            &2,
            &expires_ledger,
        );
        let args: Vec<Val> = (s.holder.clone(), poll_id, 0u32).into_val(env);
        verify_protected_entrypoint(
            &s,
            "vote",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || s.client.try_vote(&s.holder, &poll_id, &0),
        );
        verify_wrong_role_caller_reverts(
            &s,
            "vote",
            &s.stranger,
            (s.stranger.clone(), poll_id, 0u32).into_val(env),
            || s.client.try_vote(&s.stranger, &poll_id, &0),
        );
    }

    // bundle_buy
    {
        let items = Vec::from_array(
            env,
            [BundleItem {
                key_id: s.creator.clone(),
                amount: 1,
                max_price: 50_000,
            }],
        );
        let args: Vec<Val> = (s.holder.clone(), items.clone()).into_val(env);
        verify_protected_entrypoint(
            &s,
            "bundle_buy",
            Role::Holder,
            &s.holder,
            &s.stranger,
            args,
            || s.client.try_bundle_buy(&s.holder, &items),
        );
    }
}

// ── Governor role matrix tests ──────────────────────────────────────────────

#[test]
fn governor_entrypoints_enforce_authorization_matrix() {
    let s = setup();
    let env = &s.env;

    s.env.mock_all_auths();
    s.client
        .configure_protocol_governance(&s.admin, &s.creator, &1);

    // create_proposal
    let desc = String::from_str(env, "Lower key price");
    let create_args: Vec<Val> = (
        s.holder.clone(),
        ProtocolParameter::KeyPrice,
        900i128,
        desc.clone(),
    )
        .into_val(env);
    verify_protected_entrypoint(
        &s,
        "create_proposal",
        Role::Governor,
        &s.holder,
        &s.stranger,
        create_args,
        || {
            s.client
                .try_create_proposal(&s.holder, &ProtocolParameter::KeyPrice, &900, &desc)
        },
    );
    verify_wrong_role_caller_reverts(
        &s,
        "create_proposal",
        &s.stranger,
        (
            s.stranger.clone(),
            ProtocolParameter::KeyPrice,
            900i128,
            desc.clone(),
        )
            .into_val(env),
        || {
            s.client
                .try_create_proposal(&s.stranger, &ProtocolParameter::KeyPrice, &900, &desc)
        },
    );

    // cast_proposal_vote
    let vote_args: Vec<Val> = (s.holder.clone(), 0u32, true).into_val(env);
    verify_protected_entrypoint(
        &s,
        "cast_proposal_vote",
        Role::Governor,
        &s.holder,
        &s.stranger,
        vote_args,
        || s.client.try_cast_proposal_vote(&s.holder, &0, &true),
    );
    verify_wrong_role_caller_reverts(
        &s,
        "cast_proposal_vote",
        &s.stranger,
        (s.stranger.clone(), 0u32, true).into_val(env),
        || s.client.try_cast_proposal_vote(&s.stranger, &0, &true),
    );

    // set_multisig_admins
    let m1 = Address::generate(env);
    let m2 = Address::generate(env);
    let admins = Vec::from_array(env, [m1, m2]);
    let msig_args: Vec<Val> = (s.creator.clone(), admins.clone()).into_val(env);
    verify_protected_entrypoint(
        &s,
        "set_multisig_admins",
        Role::Governor,
        &s.creator,
        &s.stranger,
        msig_args,
        || s.client.try_set_multisig_admins(&s.creator, &admins),
    );
}

// ── Intentionally permissionless (Anyone) matrix tests ──────────────────────

#[test]
fn permissionless_entrypoints_succeed_without_auth() {
    let s = setup();
    let env = &s.env;

    // check_and_apply_milestone
    s.env.mock_all_auths();
    let milestones = Vec::from_array(
        env,
        [supply_milestones::MilestoneTier {
            supply: 1,
            fee_bps: 500,
        }],
    );
    s.client.set_milestones(&s.admin, &s.creator, &milestones);
    verify_permissionless_entrypoint(&s, "check_and_apply_milestone", || {
        s.client.try_check_and_apply_milestone(&s.creator)
    });

    // bump_holder_registry_ttl
    verify_permissionless_entrypoint(&s, "bump_holder_registry_ttl", || {
        s.client.try_bump_holder_registry_ttl(&s.creator, &0, &10)
    });

    // close_snapshot_poll (after expiry)
    s.env.mock_all_auths();
    let poll_id = s.client.create_snapshot_poll(
        &s.creator,
        &s.creator,
        &String::from_str(env, "Ship it?"),
        &Vec::from_array(
            env,
            [String::from_str(env, "Yes"), String::from_str(env, "No")],
        ),
        &100,
    );
    advance_ledger(env, 5, 200);
    verify_permissionless_entrypoint(&s, "close_snapshot_poll", || {
        s.client.try_close_snapshot_poll(&poll_id)
    });

    // apply_trade_volume
    verify_permissionless_entrypoint(&s, "apply_trade_volume", || {
        s.client.try_apply_trade_volume(&1_000)
    });

    // accrue_lp_trading_fee
    s.env.mock_all_auths();
    s.client.add_liquidity(&s.creator, &s.holder, &1_000);
    verify_permissionless_entrypoint(&s, "accrue_lp_trading_fee", || {
        s.client.try_accrue_lp_trading_fee(&s.creator, &500)
    });

    // execute_proposal (after voting + timelock)
    s.env.mock_all_auths();
    s.client
        .configure_protocol_governance(&s.admin, &s.creator, &1);
    let proposal_id = s.client.create_proposal(
        &s.holder,
        &ProtocolParameter::KeyPrice,
        &1_200,
        &String::from_str(env, "Adjust price"),
    );
    s.client.cast_proposal_vote(&s.holder, &proposal_id, &true);
    advance_ledger(env, 10, 96 * 60 * 60 + 10);
    verify_permissionless_entrypoint(&s, "execute_proposal", || {
        s.client.try_execute_proposal(&proposal_id)
    });
}

// ── Completeness & build-time parity tests ──────────────────────────────────

fn extract_contract_pub_fns_from_str(source: &str) -> std::vec::Vec<std::string::String> {
    let mut found = std::vec::Vec::new();
    let bytes = source.as_bytes();
    let mut pos = 0usize;
    let marker = "#[contractimpl]";
    while let Some(idx) = source[pos..].find(marker) {
        let after_attr = pos + idx + marker.len();
        let rest = &source[after_attr..];
        let trimmed = rest.trim_start();
        let trim_offset = rest.len() - trimmed.len();
        let impl_start = after_attr + trim_offset;
        let impl_rest = &source[impl_start..];
        let is_creator_keys = impl_rest.starts_with("impl CreatorKeysContract")
            || impl_rest.starts_with("pub impl CreatorKeysContract");
        if !is_creator_keys {
            pos = after_attr;
            continue;
        }
        let Some(open_rel) = impl_rest.find('{') else {
            break;
        };
        let block_start = impl_start + open_rel + 1;
        let mut depth = 1usize;
        let mut i = block_start;
        while i < bytes.len() && depth > 0 {
            match bytes[i] {
                b'{' => depth += 1,
                b'}' => depth -= 1,
                _ => {}
            }
            i += 1;
        }
        let block = &source[block_start..i.saturating_sub(1)];
        let mut bpos = 0usize;
        while let Some(fn_idx) = block[bpos..].find("pub fn ") {
            let name_start = bpos + fn_idx + "pub fn ".len();
            let tail = &block[name_start..];
            let name_len = tail
                .bytes()
                .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
                .count();
            if name_len > 0 {
                found.push(tail[..name_len].to_string());
            }
            bpos = name_start + name_len;
        }
        pos = i;
    }
    found
}

fn collect_all_creator_keys_pub_fns() -> BTreeSet<std::string::String> {
    let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut all = BTreeSet::new();
    for entry in fs::read_dir(&src_dir).expect("read creator-keys/src") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|s| s.to_str()) != Some("rs") {
            continue;
        }
        let fname = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if fname.starts_with("test") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read source file");
        for fn_name in extract_contract_pub_fns_from_str(&text) {
            all.insert(fn_name);
        }
    }
    all
}

fn find_missing_from_matrix(
    discovered: &BTreeSet<std::string::String>,
) -> std::vec::Vec<std::string::String> {
    let mut known = BTreeSet::new();
    for entry in AUTH_MATRIX {
        known.insert(entry.name);
    }
    for name in READ_ONLY_ENTRYPOINTS {
        known.insert(*name);
    }
    discovered
        .iter()
        .filter(|name| !known.contains(name.as_str()))
        .cloned()
        .collect()
}

#[test]
fn matrix_covers_every_public_entrypoint_without_gaps_or_duplicates() {
    let discovered = collect_all_creator_keys_pub_fns();
    assert!(
        !discovered.is_empty(),
        "parser must discover CreatorKeysContract entrypoints"
    );

    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in AUTH_MATRIX {
        *counts.entry(entry.name).or_insert(0) += 1;
        if let Role::Anyone(reason) = entry.role {
            assert!(
                !reason.trim().is_empty(),
                "Role::Anyone entry `{}` must document a reason",
                entry.name
            );
        }
    }
    for &name in READ_ONLY_ENTRYPOINTS {
        *counts.entry(name).or_insert(0) += 1;
    }

    let duplicates: std::vec::Vec<&str> = counts
        .iter()
        .filter_map(|(&name, &count)| (count > 1).then_some(name))
        .collect();
    assert!(
        duplicates.is_empty(),
        "duplicate entries in AUTH_MATRIX / READ_ONLY_ENTRYPOINTS: {duplicates:?}"
    );

    let missing = find_missing_from_matrix(&discovered);
    assert!(
        missing.is_empty(),
        "public CreatorKeysContract entrypoints missing from auth_matrix.rs: {missing:?}"
    );

    let stale: std::vec::Vec<&str> = counts
        .keys()
        .copied()
        .filter(|name| !discovered.contains(*name))
        .collect();
    assert!(
        stale.is_empty(),
        "stale entries in auth_matrix.rs not found in CreatorKeysContract: {stale:?}"
    );
}

#[test]
fn unlisted_public_entrypoint_is_detected() {
    let synthetic = r#"
        #[contractimpl]
        impl CreatorKeysContract {
            pub fn undocumented_state_mutator(env: Env) {}
        }
    "#;
    let discovered: BTreeSet<std::string::String> = extract_contract_pub_fns_from_str(synthetic)
        .into_iter()
        .collect();
    let missing = find_missing_from_matrix(&discovered);
    assert_eq!(missing, std::vec!["undocumented_state_mutator".to_string()]);
}
