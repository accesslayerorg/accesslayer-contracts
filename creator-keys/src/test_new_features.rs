#![cfg(test)]

use crate::{
    events::{MetadataUpdatedEvent, METADATA_UPDATED_EVENT_NAME},
    ContractError, CreatorKeysContract, CreatorKeysContractClient, KeyMetadata,
    RegisterCreatorParams, METADATA_DESCRIPTION_MAX_LEN, METADATA_IMAGE_CID_MAX_LEN,
    METADATA_NAME_MAX_LEN,
};
use circuit_breaker::{CircuitBreakerContract, CircuitBreakerContractClient, Thresholds};
use soroban_sdk::{
    testutils::{Address as _, Events as _, Ledger as _},
    Address, Env, IntoVal, String, Symbol,
};

fn setup_test() -> (Env, CreatorKeysContractClient<'static>, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);

    let admin = Address::generate(&env);
    let treasury = Address::generate(&env);
    client.set_protocol_admin(&admin, &admin);
    client.set_key_price(&admin, &100i128);
    client.set_curve_slope(&admin, &100i128);
    client.set_fee_config(&admin, &9000u32, &1000u32);

    (env, client, admin, treasury)
}

fn register_creator(env: &Env, client: &CreatorKeysContractClient, creator: &Address) {
    client.register_creator(
        &RegisterCreatorParams {
            creator: creator.clone(),
            handle: String::from_str(env, "alice"),
        },
        &None,
        &None,
        &None,
        &None,
        &None,
        &None,
    );
}

#[test]
fn test_circuit_breaker_threshold_configuration_and_trigger() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);

    // Default threshold is 30%.
    // Buy 1: supply 0 -> 1. Price moves from base_price (100) to 200 (100% increase > 30%).
    let buyer = Address::generate(&env);
    let result = client.try_buy_key(&creator, &buyer, &1000i128, &None);
    assert_eq!(result, Err(Ok(ContractError::CircuitBreakerTriggered)));

    // Admin sets threshold to 200% (200)
    client.set_circuit_breaker_threshold(&admin, &200u32);

    // Now buy succeeds because price delta (100%) < 200% threshold
    let supply = client.buy_key(&creator, &buyer, &1000i128, &None);
    assert_eq!(supply, 1);
}

#[test]
fn configured_circuit_breaker_suspends_subsequent_swaps() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.set_circuit_breaker_threshold(&admin, &500u32);

    let swapper_contract = client.address.clone();
    let breaker_id = env.register(CircuitBreakerContract, ());
    let breaker = CircuitBreakerContractClient::new(&env, &breaker_id);
    let breaker_admin = Address::generate(&env);
    breaker.initialize(
        &breaker_admin,
        &swapper_contract,
        &Thresholds {
            max_hourly_volume: 1,
            max_single_swap_impact_bps: 20_000,
            max_swaps_per_block: 10,
        },
    );
    client.set_circuit_breaker(&admin, &Some(breaker_id.clone()));

    let trader = Address::generate(&env);
    let result = client.swap(&creator, &trader, &1, &crate::SwapDirection::Buy, &0);
    assert!(result > 0);
    assert!(breaker.is_suspended(&creator));
    assert_eq!(
        client.try_swap(&creator, &trader, &1, &crate::SwapDirection::Buy, &0),
        Err(Ok(ContractError::CircuitBreakerActive))
    );
}

#[test]
fn test_referral_system_fee_split_and_validation() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);

    // Set high threshold so buy doesn't trigger circuit breaker
    client.set_circuit_breaker_threshold(&admin, &500u32);

    let buyer = Address::generate(&env);
    let referrer = Address::generate(&env);

    // Buyer or creator as referrer panics with InvalidReferrer
    let res_buyer_ref =
        client.try_buy_key_with_referrer(&creator, &buyer, &1000i128, &None, &Some(buyer.clone()));
    assert_eq!(res_buyer_ref, Err(Ok(ContractError::InvalidReferrer)));

    let res_creator_ref = client.try_buy_key_with_referrer(
        &creator,
        &buyer,
        &1000i128,
        &None,
        &Some(creator.clone()),
    );
    assert_eq!(res_creator_ref, Err(Ok(ContractError::InvalidReferrer)));

    // Valid referral buy
    // Price at supply 0 is 100. Protocol fee at 10% (1000 bps) is 10.
    // Treasury gets 50% (5), referrer gets 50% (5).
    let treasury_bal_before = client.get_treasury_balance();
    client.buy_key_with_referrer(&creator, &buyer, &1000i128, &None, &Some(referrer.clone()));

    let treasury_bal_after = client.get_treasury_balance();
    assert_eq!(treasury_bal_after - treasury_bal_before, 5);

    let ref_earnings = client.get_referral_earnings(&referrer);
    assert_eq!(ref_earnings, 5);

    // Buy without referrer sends full protocol fee (20) to treasury (price at supply 1 is 200, 10% = 20)
    let buyer2 = Address::generate(&env);
    let treasury_bal_before2 = client.get_treasury_balance();
    client.buy_key(&creator, &buyer2, &1000i128, &None);
    let treasury_bal_after2 = client.get_treasury_balance();
    assert_eq!(treasury_bal_after2 - treasury_bal_before2, 20);
}

#[test]
fn test_whitelist_mode_and_permissions() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.set_circuit_breaker_threshold(&admin, &500u32);

    let wallet = Address::generate(&env);
    let attacker = Address::generate(&env);

    // Non-creator caller panics with NotRegistered on whitelist functions
    assert_eq!(
        client.try_enable_whitelist(&attacker),
        Err(Ok(ContractError::NotRegistered))
    );
    assert_eq!(
        client.try_disable_whitelist(&attacker),
        Err(Ok(ContractError::NotRegistered))
    );
    assert_eq!(
        client.try_add_to_whitelist(&attacker, &wallet),
        Err(Ok(ContractError::NotRegistered))
    );
    assert_eq!(
        client.try_remove_from_whitelist(&attacker, &wallet),
        Err(Ok(ContractError::NotRegistered))
    );

    // Enable whitelist
    client.enable_whitelist(&creator);

    // Buy by non-whitelisted wallet fails with NotWhitelisted
    assert_eq!(
        client.try_buy_key(&creator, &wallet, &1000i128, &None),
        Err(Ok(ContractError::NotWhitelisted))
    );

    // Add to whitelist
    client.add_to_whitelist(&creator, &wallet);

    // Buy by whitelisted wallet succeeds
    let supply = client.buy_key(&creator, &wallet, &1000i128, &None);
    assert_eq!(supply, 1);

    // Remove from whitelist
    client.remove_from_whitelist(&creator, &wallet);
    let buyer2 = Address::generate(&env);
    assert_eq!(
        client.try_buy_key(&creator, &buyer2, &1000i128, &None),
        Err(Ok(ContractError::NotWhitelisted))
    );

    // Disable whitelist mode
    client.disable_whitelist(&creator);
    // Any wallet can buy now
    let supply2 = client.buy_key(&creator, &buyer2, &1000i128, &None);
    assert_eq!(supply2, 2);
}

#[test]
fn test_key_burn_reduces_supply_and_balance() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.set_circuit_breaker_threshold(&admin, &500u32);

    let holder = Address::generate(&env);
    client.buy_key(&creator, &holder, &1000i128, &None);

    let balance_before = client.get_key_balance(&creator, &holder);
    let supply_before = client.get_creator_supply(&creator);
    assert_eq!(balance_before, 1);
    assert_eq!(supply_before, 1);

    // Burn with quantity > balance panics with InsufficientBalance
    assert_eq!(
        client.try_burn(&holder, &creator, &2u32),
        Err(Ok(ContractError::InsufficientBalance))
    );

    // Burn 1 key
    let new_supply = client.burn(&holder, &creator, &1u32);
    assert_eq!(new_supply, 0);

    let balance_after = client.get_key_balance(&creator, &holder);
    let supply_after = client.get_creator_supply(&creator);
    assert_eq!(balance_after, 0);
    assert_eq!(supply_after, 0);
}

// ===========================================================================
// #780 — Key metadata initialisation and update tests
// ===========================================================================

#[test]
fn test_initialise_key_stores_metadata() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);

    let metadata = KeyMetadata {
        name: String::from_str(&env, "Alice"),
        symbol: String::from_str(&env, "ALICE"),
        description: String::from_str(&env, "Crypto enthusiast"),
        image_cid: String::from_str(&env, "bafy-alice-image"),
    };

    client.initialise_key(&creator, &metadata);

    let stored = client.get_key_metadata(&creator);
    assert_eq!(stored, Some(metadata));
}

#[test]
fn test_initialise_key_panics_on_duplicate() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);

    let metadata = KeyMetadata {
        name: String::from_str(&env, "Alice"),
        symbol: String::from_str(&env, "ALICE"),
        description: String::from_str(&env, "Bio"),
        image_cid: String::from_str(&env, "bafy-avatar"),
    };

    client.initialise_key(&creator, &metadata);

    // Second initialisation should fail
    let result = client.try_initialise_key(&creator, &metadata);
    assert_eq!(result, Err(Ok(ContractError::KeyAlreadyInitialised)));
}

#[test]
fn test_initialise_key_panics_on_empty_name() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);

    let metadata = KeyMetadata {
        name: String::from_str(&env, ""),
        symbol: String::from_str(&env, "ALICE"),
        description: String::from_str(&env, "Bio"),
        image_cid: String::from_str(&env, "bafy-avatar"),
    };

    let result = client.try_initialise_key(&creator, &metadata);
    assert_eq!(result, Err(Ok(ContractError::DisplayNameEmpty)));
}

#[test]
fn test_initialise_key_panics_on_name_too_long() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);

    // Create a name exceeding METADATA_NAME_MAX_LEN (64 bytes)
    let long_name = "a".repeat((METADATA_NAME_MAX_LEN + 1) as usize);
    let metadata = KeyMetadata {
        name: String::from_str(&env, &long_name),
        symbol: String::from_str(&env, "ALICE"),
        description: String::from_str(&env, "Bio"),
        image_cid: String::from_str(&env, "bafy-avatar"),
    };

    let result = client.try_initialise_key(&creator, &metadata);
    assert_eq!(result, Err(Ok(ContractError::NameTooLong)));
}

#[test]
fn test_initialise_key_panics_on_unregistered_creator() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);

    let metadata = KeyMetadata {
        name: String::from_str(&env, "Alice"),
        symbol: String::from_str(&env, "ALICE"),
        description: String::from_str(&env, "Bio"),
        image_cid: String::from_str(&env, "bafy-avatar"),
    };

    let result = client.try_initialise_key(&creator, &metadata);
    assert_eq!(result, Err(Ok(ContractError::NotRegistered)));
}

#[test]
fn test_update_metadata_updates_only_mutable_fields_and_emits_changed_values() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    let initial = KeyMetadata {
        name: String::from_str(&env, "Alice"),
        symbol: String::from_str(&env, "ALICE"),
        description: String::from_str(&env, "Old description"),
        image_cid: String::from_str(&env, "bafy-old-image"),
    };
    client.initialise_key(&creator, &initial);

    client.update_metadata(
        &creator,
        &String::from_str(&env, "New description"),
        &String::from_str(&env, "bafy-old-image"),
    );

    let (_, topics, data) = env.events().all().last().unwrap();
    let event_name: Symbol = topics.get(0).unwrap().into_val(&env);
    assert_eq!(event_name, METADATA_UPDATED_EVENT_NAME);
    let event: MetadataUpdatedEvent = data.into_val(&env);
    assert_eq!(event.creator_id, creator);
    assert_eq!(
        event.description,
        Some(String::from_str(&env, "New description"))
    );
    assert_eq!(event.image_cid, None);

    let stored = client.get_metadata(&creator).unwrap();
    assert_eq!(stored.name, initial.name);
    assert_eq!(stored.symbol, initial.symbol);
    assert_eq!(
        stored.description,
        String::from_str(&env, "New description")
    );
    assert_eq!(stored.image_cid, String::from_str(&env, "bafy-old-image"));

    client.update_metadata(
        &creator,
        &String::from_str(&env, "New description"),
        &String::from_str(&env, "bafy-new-image"),
    );
    let (_, _, data) = env.events().all().last().unwrap();
    let event: MetadataUpdatedEvent = data.into_val(&env);
    assert_eq!(event.description, None);
    assert_eq!(
        event.image_cid,
        Some(String::from_str(&env, "bafy-new-image"))
    );

    let stored = client.get_metadata(&creator).unwrap();
    assert_eq!(stored.name, initial.name);
    assert_eq!(stored.symbol, initial.symbol);
    assert_eq!(
        stored.description,
        String::from_str(&env, "New description")
    );
    assert_eq!(stored.image_cid, String::from_str(&env, "bafy-new-image"));
}

#[test]
fn test_update_metadata_requires_creator_authorization() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.initialise_key(
        &creator,
        &KeyMetadata {
            name: String::from_str(&env, "Alice"),
            symbol: String::from_str(&env, "ALICE"),
            description: String::from_str(&env, "Description"),
            image_cid: String::from_str(&env, "bafy-image"),
        },
    );

    env.mock_auths(&[]);
    assert!(client
        .try_update_metadata(
            &creator,
            &String::from_str(&env, "Changed"),
            &String::from_str(&env, "bafy-changed"),
        )
        .is_err());
}

#[test]
fn test_update_metadata_rejects_uninitialized_key_and_oversized_fields() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    assert_eq!(
        client.try_update_metadata(
            &creator,
            &String::from_str(&env, "description"),
            &String::from_str(&env, "image"),
        ),
        Err(Ok(ContractError::NotRegistered))
    );

    let initial = KeyMetadata {
        name: String::from_str(&env, "Alice"),
        symbol: String::from_str(&env, "ALICE"),
        description: String::from_str(&env, "Description"),
        image_cid: String::from_str(&env, "bafy-image"),
    };
    client.initialise_key(&creator, &initial);
    let long_description = "x".repeat((METADATA_DESCRIPTION_MAX_LEN + 1) as usize);
    assert_eq!(
        client.try_update_metadata(
            &creator,
            &String::from_str(&env, &long_description),
            &String::from_str(&env, "bafy-image"),
        ),
        Err(Ok(ContractError::BioTooLong))
    );
    let long_image_cid = "x".repeat((METADATA_IMAGE_CID_MAX_LEN + 1) as usize);
    assert_eq!(
        client.try_update_metadata(
            &creator,
            &String::from_str(&env, "Description"),
            &String::from_str(&env, &long_image_cid),
        ),
        Err(Ok(ContractError::BioTooLong))
    );
}

#[test]
fn test_get_key_metadata_returns_none_for_uninitialised() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);

    let result = client.get_key_metadata(&creator);
    assert_eq!(result, None);
}

#[test]
fn test_holding_cap_buy_transfer_and_update() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.set_circuit_breaker_threshold(&admin, &500u32);

    // Only a registered creator may set the cap, within the admin bound.
    let attacker = Address::generate(&env);
    assert_eq!(
        client.try_set_holding_cap(&attacker, &1),
        Err(Ok(ContractError::NotRegistered))
    );
    client.set_holding_cap_bound(&admin, &5);
    assert_eq!(
        client.try_set_holding_cap(&creator, &6),
        Err(Ok(ContractError::InvalidHolderCap))
    );
    assert_eq!(
        client.try_set_holding_cap(&creator, &0),
        Err(Ok(ContractError::InvalidHolderCap))
    );
    assert_eq!(client.get_holding_cap(&creator), None);
    client.set_holding_cap(&creator, &1);
    assert_eq!(client.get_holding_cap(&creator), Some(1));

    // At-cap buy is rejected.
    let buyer = Address::generate(&env);
    client.buy_key(&creator, &buyer, &1000i128, &None);
    assert_eq!(
        client.try_buy_key(&creator, &buyer, &1000i128, &None),
        Err(Ok(ContractError::WalletCapExceeded))
    );

    // Over-cap transfer is rejected.
    let other = Address::generate(&env);
    client.buy_key(&creator, &other, &1000i128, &None);
    assert_eq!(
        client.try_transfer_keys(&creator, &buyer, &other, &1),
        Err(Ok(ContractError::WalletCapExceeded))
    );

    // Raising the cap allows the transfer.
    client.set_holding_cap(&creator, &2);
    client.transfer_keys(&creator, &buyer, &other, &1);
    assert_eq!(client.get_key_balance(&creator, &other), 2);
}

#[test]
fn test_early_access_mode_whitelist_and_permissions() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.set_circuit_breaker_threshold(&admin, &500u32);

    let wallet = Address::generate(&env);
    let attacker = Address::generate(&env);
    assert_eq!(
        client.try_set_early_access_mode(&attacker, &creator, &true),
        Err(Ok(ContractError::Unauthorized))
    );
    assert_eq!(
        client.try_update_whitelist(&attacker, &creator, &wallet, &true),
        Err(Ok(ContractError::Unauthorized))
    );

    // Non-whitelisted wallet is rejected during early access.
    client.set_early_access_mode(&creator, &creator, &true);
    assert_eq!(
        client.try_buy_key(&creator, &wallet, &1000i128, &None),
        Err(Ok(ContractError::NotWhitelisted))
    );

    // Admin can whitelist; the wallet can then buy.
    assert!(!client.get_wallet_whitelist_status(&creator, &wallet));
    client.update_whitelist(&admin, &creator, &wallet, &true);
    assert!(client.get_wallet_whitelist_status(&creator, &wallet));
    assert_eq!(client.buy_key(&creator, &wallet, &1000i128, &None), 1);

    // Removal blocks again; disabling the mode opens trading to everyone.
    client.update_whitelist(&creator, &creator, &wallet, &false);
    assert!(!client.get_wallet_whitelist_status(&creator, &wallet));
    assert_eq!(
        client.try_buy_key(&creator, &wallet, &1000i128, &None),
        Err(Ok(ContractError::NotWhitelisted))
    );
    assert_eq!(
        client.try_set_early_access_mode(&admin, &creator, &false),
        Err(Ok(ContractError::Unauthorized))
    );
    client.set_early_access_mode(&creator, &creator, &false);
    assert_eq!(client.buy_key(&creator, &wallet, &1000i128, &None), 2);
}

#[test]
fn test_early_access_mode_toggle_emits_event() {
    let (env, client, _admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);

    client.set_early_access_mode(&creator, &creator, &true);
    assert_eq!(env.events().all().len(), 1);
}

#[test]
fn test_registered_referral_rewards_every_trade_and_claim() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.set_circuit_breaker_threshold(&admin, &500u32);

    let referee = Address::generate(&env);
    let referrer = Address::generate(&env);

    assert_eq!(
        client.try_register_referral(&referee, &referee),
        Err(Ok(ContractError::SelfReferral))
    );
    client.set_referral_fee_bps(&admin, &2000);
    client.register_referral(&referee, &referrer);
    assert_eq!(client.get_referrer(&referee), Some(referrer.clone()));
    assert_eq!(
        client.try_register_referral(&referee, &referrer),
        Err(Ok(ContractError::AlreadyRegistered))
    );

    // First trade: price 100, protocol fee 10, referrer gets 20% = 2 (1x tier).
    client.buy_key(&creator, &referee, &1000i128, &None);
    assert_eq!(client.get_referral_earnings(&referrer), 2);

    // Second trade pays again: price 200, protocol fee 20, 20% = 4.
    client.buy_key(&creator, &referee, &1000i128, &None);
    assert_eq!(client.get_referral_earnings(&referrer), 6);

    // Claim returns the accumulated amount and resets the balance.
    assert_eq!(client.claim_referral_rewards(&referrer), 6);
    assert_eq!(client.get_referral_earnings(&referrer), 0);
    assert_eq!(
        client.try_claim_referral_rewards(&referrer),
        Err(Ok(ContractError::NotPositiveAmount))
    );
}

#[test]
fn test_referral_tier_multipliers_stats_and_sell_reward() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.set_circuit_breaker_threshold(&admin, &500u32);
    client.set_referral_fee_bps(&admin, &2000u32);

    let referrer = Address::generate(&env);

    // Ten referrals put the referrer in tier 2 (1.5x).
    for _ in 0..10 {
        let referee = Address::generate(&env);
        client.register_referral(&referee, &referrer);
    }
    let stats = client.get_referral_stats(&referrer);
    assert_eq!(stats.referral_count, 10);
    assert_eq!(stats.tier, 2);
    assert_eq!(stats.total_rewards_earned, 0);

    // Buy: price 100, protocol fee 10, 20% = 2, x1.5 = 3.
    let trader = Address::generate(&env);
    client.register_referral(&trader, &referrer);
    client.buy_key(&creator, &trader, &1000i128, &None);
    assert_eq!(client.get_referral_earnings(&referrer), 3);
    let stats = client.get_referral_stats(&referrer);
    assert_eq!(stats.referral_count, 11);
    assert_eq!(stats.tier, 2);
    assert_eq!(stats.total_rewards_earned, 3);

    // Thirty-nine more referrals reach 50 and tier 3 (2x).
    for _ in 0..39 {
        let referee = Address::generate(&env);
        client.register_referral(&referee, &referrer);
    }
    let stats = client.get_referral_stats(&referrer);
    assert_eq!(stats.referral_count, 50);
    assert_eq!(stats.tier, 3);

    // Sell: price 100, protocol fee 10, 20% = 2, x2 = 4.
    env.ledger()
        .set_sequence_number(env.ledger().sequence() + 10);
    client.sell_key(&creator, &trader, &None);
    assert_eq!(client.get_referral_earnings(&referrer), 7);
    assert_eq!(client.get_referral_stats(&referrer).total_rewards_earned, 7);
}

#[test]
// Invariant: INV-FEE-007 (referral reward is capped at the protocol fee share)
fn test_referral_reward_capped_at_protocol_fee_at_high_rate() {
    let (env, client, admin, _treasury) = setup_test();
    let creator = Address::generate(&env);
    register_creator(&env, &client, &creator);
    client.set_circuit_breaker_threshold(&admin, &500u32);
    client.set_referral_fee_bps(&admin, &10_000u32);

    let referrer = Address::generate(&env);
    for _ in 0..10 {
        let referee = Address::generate(&env);
        client.register_referral(&referee, &referrer);
    }

    let trader = Address::generate(&env);
    client.register_referral(&trader, &referrer);

    // Tier 2 at a 100% rate computes 15 on a protocol fee of 10. The reward
    // caps at 10, so the treasury share is 0 and the trade does not overflow.
    let treasury_before = client.get_treasury_balance();
    client.buy_key(&creator, &trader, &1000i128, &None);
    assert_eq!(client.get_referral_earnings(&referrer), 10);
    assert_eq!(
        client.get_referral_stats(&referrer).total_rewards_earned,
        10
    );
    assert_eq!(client.get_treasury_balance(), treasury_before);
}
