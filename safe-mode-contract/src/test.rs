extern crate std;

use crate::{Action, Error, Mode, ModeChangedEvent, SafeModeContract, SafeModeContractClient};
use soroban_sdk::{
    symbol_short,
    testutils::{Address as _, Events, Ledger},
    Address, Env, String, Symbol, TryFromVal,
};

#[test]
fn transitions_and_mode_guards_work() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SafeModeContract, ());
    let client = SafeModeContractClient::new(&env, &id);
    let admin = Address::generate(&env);

    client.initialize(&admin);
    assert_eq!(client.mode(), Mode::Normal);
    client.set_mode(&admin, &Mode::SafeMode, &String::from_str(&env, "incident"));
    assert_eq!(
        client.try_require_mode(&Action::Risk),
        Err(Ok(Error::SafeMode))
    );
    assert!(client.try_require_mode(&Action::Exit).is_ok());
    assert_eq!(
        client.try_set_mode(&admin, &Mode::Normal, &String::from_str(&env, "clear")),
        Err(Ok(Error::Timelock))
    );
    env.as_contract(&id, || {
        env.storage().instance().set(
            &common::keys::safe_mode_contract::Key::PendingNormal(100),
            &true,
        );
    });
    env.ledger().set_sequence_number(101);
    client.activate_normal(&admin);
    assert_eq!(client.mode(), Mode::Normal);
}

#[test]
fn paused_mode_only_allows_admin_actions() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SafeModeContract, ());
    let client = SafeModeContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    client.set_mode(&admin, &Mode::Paused, &String::from_str(&env, "pause"));
    assert_eq!(
        client.try_require_mode(&Action::Risk),
        Err(Ok(Error::Paused))
    );
    assert!(client.try_require_mode(&Action::Admin).is_ok());
}

#[test]
fn mode_changes_emit_events_and_failures_emit_none() {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(SafeModeContract, ());
    let client = SafeModeContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    let rogue = Address::generate(&env);

    client.initialize(&admin);
    let init_events = env.events().all();
    assert_eq!(init_events.len(), 1);
    let (_, t_init, d_init) = init_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&env, &t_init.get(0).unwrap()),
        Ok(symbol_short!("init"))
    );
    assert_eq!(Mode::try_from_val(&env, &d_init), Ok(Mode::Normal));

    // Re-init failure emits no events.
    assert_eq!(client.try_initialize(&admin), Err(Ok(Error::Unauthorized)));
    assert_eq!(env.events().all().len(), 0);

    // Unauthorized set_mode emits no events.
    assert_eq!(
        client.try_set_mode(&rogue, &Mode::Paused, &String::from_str(&env, "bad")),
        Err(Ok(Error::Unauthorized))
    );
    assert_eq!(env.events().all().len(), 0);

    // Normal -> Paused emits both legacy `mode` and structured `mode_chg`.
    client.set_mode(
        &admin,
        &Mode::Paused,
        &String::from_str(&env, "maintenance"),
    );
    let pause_events = env.events().all();
    assert_eq!(pause_events.len(), 2);
    let (_, t0, _) = pause_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&env, &t0.get(0).unwrap()),
        Ok(symbol_short!("mode"))
    );
    let (_, t1, d1) = pause_events.get(1).unwrap();
    assert_eq!(
        Symbol::try_from_val(&env, &t1.get(0).unwrap()),
        Ok(symbol_short!("mode_chg"))
    );
    let chg1 = ModeChangedEvent::try_from_val(&env, &d1).unwrap();
    assert_eq!(chg1.old_mode, Mode::Normal);
    assert_eq!(chg1.new_mode, Mode::Paused);

    // Paused -> SafeMode records old_mode = Paused, new_mode = SafeMode.
    client.set_mode(&admin, &Mode::SafeMode, &String::from_str(&env, "escalate"));
    let safe_events = env.events().all();
    assert_eq!(safe_events.len(), 2);
    let (_, _, d2) = safe_events.get(1).unwrap();
    let chg2 = ModeChangedEvent::try_from_val(&env, &d2).unwrap();
    assert_eq!(chg2.old_mode, Mode::Paused);
    assert_eq!(chg2.new_mode, Mode::SafeMode);

    // SafeMode -> Normal triggers Timelock error and emits no event.
    assert_eq!(
        client.try_set_mode(&admin, &Mode::Normal, &String::from_str(&env, "recover")),
        Err(Ok(Error::Timelock))
    );
    assert_eq!(env.events().all().len(), 0);

    // activate_normal without a matured pending window fails with Timelock and emits no event.
    assert_eq!(client.try_activate_normal(&admin), Err(Ok(Error::Timelock)));
    assert_eq!(env.events().all().len(), 0);

    // Matured activate_normal emits mode_chg from SafeMode -> Normal.
    env.as_contract(&id, || {
        env.storage().instance().set(
            &common::keys::safe_mode_contract::Key::PendingNormal(100),
            &true,
        );
    });
    env.ledger().set_sequence_number(101);
    client.activate_normal(&admin);
    let act_events = env.events().all();
    assert_eq!(act_events.len(), 1);
    let (_, t_act, d_act) = act_events.get(0).unwrap();
    assert_eq!(
        Symbol::try_from_val(&env, &t_act.get(0).unwrap()),
        Ok(symbol_short!("mode_chg"))
    );
    let chg_act = ModeChangedEvent::try_from_val(&env, &d_act).unwrap();
    assert_eq!(chg_act.old_mode, Mode::SafeMode);
    assert_eq!(chg_act.new_mode, Mode::Normal);
    assert_eq!(chg_act.reason, String::from_str(&env, "activate_normal"));
}
