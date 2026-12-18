use common::FeeSplit;
use protocol_fee_contract::{FeeError, ProtocolFeeContract, ProtocolFeeContractClient};
use soroban_sdk::{
    contract, contractimpl,
    testutils::{Address as _, Events as _},
    Address, Env, IntoVal, Symbol, TryFromVal,
};

#[contract]
struct TrackingReceiver;

#[contractimpl]
impl TrackingReceiver {
    pub fn receive_fee(env: Env, amount: i128) {
        let key = Symbol::new(&env, "received");
        let prev: i128 = env.storage().instance().get(&key).unwrap_or(0);
        env.storage().instance().set(&key, &(prev + amount));
    }

    pub fn total_received(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&Symbol::new(&env, "received"))
            .unwrap_or(0)
    }
}

fn setup_env() -> (
    Env,
    ProtocolFeeContractClient<'static>,
    Address,
    Address,
    Address,
    Address,
    Address,
) {
    let env = Env::default();
    env.mock_all_auths();
    let admin = Address::generate(&env);
    let swapper = Address::generate(&env);
    let treasury = env.register(TrackingReceiver, ());
    let lp = env.register(TrackingReceiver, ());
    let staking = env.register(TrackingReceiver, ());
    let contract_id = env.register(ProtocolFeeContract, ());
    let client = ProtocolFeeContractClient::new(&env, &contract_id);
    client.initialize(&admin, &swapper, &treasury, &lp, &staking);
    (env, client, admin, swapper, treasury, lp, staking)
}

#[test]
fn initialize_rejects_double_init_and_requires_admin_auth() {
    let env = Env::default();
    let admin = Address::generate(&env);
    let swapper = Address::generate(&env);
    let treasury = env.register(TrackingReceiver, ());
    let lp = env.register(TrackingReceiver, ());
    let staking = env.register(TrackingReceiver, ());
    let contract_id = env.register(ProtocolFeeContract, ());
    let client = ProtocolFeeContractClient::new(&env, &contract_id);

    // Without auth, initialize fails.
    assert!(client
        .try_initialize(&admin, &swapper, &treasury, &lp, &staking)
        .is_err());

    env.mock_all_auths();
    client.initialize(&admin, &swapper, &treasury, &lp, &staking);

    assert_eq!(client.get_balance(&treasury), 0);
    assert_eq!(client.get_balance(&lp), 0);
    assert_eq!(client.get_balance(&staking), 0);

    // Second initialization is rejected.
    assert_eq!(
        client.try_initialize(&admin, &swapper, &treasury, &lp, &staking),
        Err(Ok(FeeError::AlreadyInitialized))
    );
}

#[test]
fn calls_before_initialization_are_rejected() {
    let env = Env::default();
    env.mock_all_auths();
    let caller = Address::generate(&env);
    let key_id = Address::generate(&env);
    let dest = Address::generate(&env);
    let contract_id = env.register(ProtocolFeeContract, ());
    let client = ProtocolFeeContractClient::new(&env, &contract_id);

    assert_eq!(
        client.try_set_split(
            &caller,
            &FeeSplit {
                treasury_bps: 10_000,
                lp_bps: 0,
                staking_bps: 0,
            }
        ),
        Err(Ok(FeeError::Unauthorized))
    );
    #[allow(deprecated)]
    let collect_res = client.try_collect_fee(&caller, &key_id, &100);
    assert_eq!(collect_res, Err(Ok(FeeError::Unauthorized)));

    assert_eq!(
        client.try_withdraw(&dest),
        Err(Ok(FeeError::Unauthorized))
    );
    assert_eq!(
        client.try_migrate_to_treasury(&caller, &dest),
        Err(Ok(FeeError::Unauthorized))
    );
}

#[test]
fn set_split_enforces_admin_auth_and_validates_boundaries() {
    let (env, client, admin, swapper, treasury, lp, staking) = setup_env();
    let outsider = Address::generate(&env);

    // Non-admin caller rejected.
    assert_eq!(
        client.try_set_split(
            &outsider,
            &FeeSplit {
                treasury_bps: 10_000,
                lp_bps: 0,
                staking_bps: 0,
            }
        ),
        Err(Ok(FeeError::Unauthorized))
    );

    // Missing auth rejected even for admin.
    env.set_auths(&[]);
    assert!(client
        .try_set_split(
            &admin,
            &FeeSplit {
                treasury_bps: 10_000,
                lp_bps: 0,
                staking_bps: 0,
            }
        )
        .is_err());

    env.mock_all_auths();
    // Invalid splits: sum < 10_000, sum > 10_000, single field > 10_000.
    for bad in [
        FeeSplit {
            treasury_bps: 9_999,
            lp_bps: 0,
            staking_bps: 0,
        },
        FeeSplit {
            treasury_bps: 5_000,
            lp_bps: 3_000,
            staking_bps: 2_001,
        },
        FeeSplit {
            treasury_bps: 10_001,
            lp_bps: 0,
            staking_bps: 0,
        },
    ] {
        assert_eq!(
            client.try_set_split(&admin, &bad),
            Err(Ok(FeeError::InvalidSplit))
        );
    }

    // Valid boundary split: 100% to LP.
    client.set_split(
        &admin,
        &FeeSplit {
            treasury_bps: 0,
            lp_bps: 10_000,
            staking_bps: 0,
        },
    );
    let key_id = Address::generate(&env);
    #[allow(deprecated)]
    client.collect_fee(&swapper, &key_id, &250);
    assert_eq!(client.get_balance(&treasury), 0);
    assert_eq!(client.get_balance(&lp), 250);
    assert_eq!(client.get_balance(&staking), 0);
}

#[test]
fn collect_fee_validates_amount_auth_overflow_and_emits_event() {
    let (env, client, _admin, swapper, treasury, lp, staking) = setup_env();
    let key_id = Address::generate(&env);

    // Zero and negative amounts rejected.
    #[allow(deprecated)]
    {
        assert_eq!(
            client.try_collect_fee(&swapper, &key_id, &0),
            Err(Ok(FeeError::InvalidAmount))
        );
        assert_eq!(
            client.try_collect_fee(&swapper, &key_id, &-10),
            Err(Ok(FeeError::InvalidAmount))
        );
        assert_eq!(
            client.try_collect_fee(&swapper, &key_id, &i128::MAX),
            Err(Ok(FeeError::ArithmeticOverflow))
        );
    }

    // Missing swapper auth rejected.
    env.set_auths(&[]);
    #[allow(deprecated)]
    let unauth = client.try_collect_fee(&swapper, &key_id, &100);
    assert!(unauth.is_err());

    env.mock_all_auths();
    #[allow(deprecated)]
    client.collect_fee(&swapper, &key_id, &1_000);
    assert_eq!(client.get_balance(&treasury), 500);
    assert_eq!(client.get_balance(&lp), 250);
    assert_eq!(client.get_balance(&staking), 250);

    let events = env.events().all();
    let mut found = false;
    for (_, topics, data) in events.iter() {
        if let Some(first) = topics.get(0) {
            let sym: Symbol = first.into_val(&env);
            if sym == Symbol::new(&env, "FeeCollected") {
                let payload = <(i128, i128, i128, i128)>::try_from_val(&env, &data).unwrap();
                assert_eq!(payload, (1_000, 500, 250, 250));
                found = true;
            }
        }
    }
    assert!(found);
}

#[test]
fn withdraw_handles_zero_balance_and_transfers_exact_amounts_to_each_destination() {
    let (env, client, _admin, swapper, treasury, lp, staking) = setup_env();

    // Withdrawing when balance is 0 returns 0 and does not invoke receiver.
    assert_eq!(client.withdraw(&treasury), 0);
    assert_eq!(
        TrackingReceiverClient::new(&env, &treasury).total_received(),
        0
    );

    let key_id = Address::generate(&env);
    #[allow(deprecated)]
    client.collect_fee(&swapper, &key_id, &400);

    assert_eq!(client.withdraw(&treasury), 200);
    assert_eq!(client.withdraw(&lp), 100);
    assert_eq!(client.withdraw(&staking), 100);

    assert_eq!(client.get_balance(&treasury), 0);
    assert_eq!(client.get_balance(&lp), 0);
    assert_eq!(client.get_balance(&staking), 0);

    assert_eq!(
        TrackingReceiverClient::new(&env, &treasury).total_received(),
        200
    );
    assert_eq!(TrackingReceiverClient::new(&env, &lp).total_received(), 100);
    assert_eq!(
        TrackingReceiverClient::new(&env, &staking).total_received(),
        100
    );
}

#[test]
fn migrate_to_treasury_requires_admin_transfers_exact_total_and_emits_event() {
    let (env, client, admin, swapper, treasury, lp, staking) = setup_env();
    let outsider = Address::generate(&env);
    let canonical = env.register(TrackingReceiver, ());

    // Non-admin rejected.
    assert_eq!(
        client.try_migrate_to_treasury(&outsider, &canonical),
        Err(Ok(FeeError::Unauthorized))
    );

    // Missing admin auth rejected.
    env.set_auths(&[]);
    assert!(client.try_migrate_to_treasury(&admin, &canonical).is_err());

    env.mock_all_auths();
    let key_id = Address::generate(&env);
    #[allow(deprecated)]
    client.collect_fee(&swapper, &key_id, &1_000);

    let migrated = client.migrate_to_treasury(&admin, &canonical);
    assert_eq!(migrated, 1_000);
    assert_eq!(
        TrackingReceiverClient::new(&env, &canonical).total_received(),
        1_000
    );
    assert_eq!(client.get_balance(&treasury), 0);
    assert_eq!(client.get_balance(&lp), 0);
    assert_eq!(client.get_balance(&staking), 0);

    let events = env.events().all();
    let mut found = false;
    for (_, topics, data) in events.iter() {
        if let Some(first) = topics.get(0) {
            let sym: Symbol = first.into_val(&env);
            if sym == Symbol::new(&env, "MigratedToTreasury") {
                let total = i128::try_from_val(&env, &data).unwrap();
                assert_eq!(total, 1_000);
                found = true;
            }
        }
    }
    assert!(found);
}
