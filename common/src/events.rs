use soroban_sdk::{symbol_short, Address, Env, IntoVal, Symbol, Val};

/// Canonical event symbol emitted when a contract finishes initialization.
pub const INIT_EVENT: Symbol = symbol_short!("init");

/// Canonical event symbol emitted when a contract configuration value changes.
pub const CONFIG_UPDATED_EVENT: Symbol = symbol_short!("cfg_upd");

/// Canonical event symbol emitted when a contract safety or operational mode changes.
pub const MODE_CHANGED_EVENT: Symbol = symbol_short!("mode_chg");

/// Canonical event symbol emitted when pause state toggles on a contract.
pub const PAUSE_CHANGED_EVENT: Symbol = symbol_short!("pau_chg");

/// Publishes a standardized initialization event after all initialization state writes succeed.
pub fn publish_init<D: IntoVal<Env, Val>>(env: &Env, admin: &Address, data: D) {
    env.events().publish((INIT_EVENT, admin.clone()), data);
}

/// Publishes a configuration change event with an explicit event symbol and subject topic.
pub fn publish_config_change<T: IntoVal<Env, Val>, D: IntoVal<Env, Val>>(
    env: &Env,
    event: Symbol,
    subject: T,
    data: D,
) {
    env.events().publish((event, subject), data);
}

/// Publishes a contract mode transition event keyed by the authorizing actor.
pub fn publish_mode_change<D: IntoVal<Env, Val>>(env: &Env, actor: &Address, data: D) {
    env.events()
        .publish((MODE_CHANGED_EVENT, actor.clone()), data);
}

/// Publishes a pause-state transition event containing `(old_paused, new_paused)`.
pub fn publish_pause_change(env: &Env, actor: &Address, old_paused: bool, new_paused: bool) {
    env.events().publish(
        (PAUSE_CHANGED_EVENT, actor.clone()),
        (old_paused, new_paused),
    );
}

/// Publishes a generic single-subject state-change event.
pub fn publish_event<T: IntoVal<Env, Val>, D: IntoVal<Env, Val>>(
    env: &Env,
    event: Symbol,
    subject: T,
    data: D,
) {
    env.events().publish((event, subject), data);
}

/// Publishes a generic dual-subject state-change event.
pub fn publish_event_2<T1: IntoVal<Env, Val>, T2: IntoVal<Env, Val>, D: IntoVal<Env, Val>>(
    env: &Env,
    event: Symbol,
    subject1: T1,
    subject2: T2,
    data: D,
) {
    env.events().publish((event, subject1, subject2), data);
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use soroban_sdk::{
        contract,
        testutils::{Address as _, Events},
        TryFromVal,
    };

    #[contract]
    struct TestEmitter;

    #[test]
    fn shared_event_helpers_publish_expected_topics_and_data() {
        let env = Env::default();
        let contract_id = env.register(TestEmitter, ());
        let admin = Address::generate(&env);
        let subject = Address::generate(&env);

        env.as_contract(&contract_id, || {
            publish_init(&env, &admin, 42u32);
            publish_config_change(&env, CONFIG_UPDATED_EVENT, subject.clone(), (1u32, 2u32));
            publish_mode_change(&env, &admin, (0u32, 1u32));
            publish_pause_change(&env, &admin, false, true);
            publish_event(&env, symbol_short!("vol_rec"), subject.clone(), 100i128);
            publish_event_2(
                &env,
                symbol_short!("auc_bid"),
                7u64,
                subject.clone(),
                500i128,
            );
        });

        let events = env.events().all();
        assert_eq!(events.len(), 6);

        let (_, t0, d0) = events.get(0).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &t0.get(0).unwrap()),
            Ok(INIT_EVENT)
        );
        assert_eq!(
            Address::try_from_val(&env, &t0.get(1).unwrap()),
            Ok(admin.clone())
        );
        assert_eq!(u32::try_from_val(&env, &d0), Ok(42u32));

        let (_, t1, d1) = events.get(1).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &t1.get(0).unwrap()),
            Ok(CONFIG_UPDATED_EVENT)
        );
        assert_eq!(
            Address::try_from_val(&env, &t1.get(1).unwrap()),
            Ok(subject.clone())
        );
        assert_eq!(<(u32, u32)>::try_from_val(&env, &d1), Ok((1u32, 2u32)));

        let (_, t2, d2) = events.get(2).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &t2.get(0).unwrap()),
            Ok(MODE_CHANGED_EVENT)
        );
        assert_eq!(<(u32, u32)>::try_from_val(&env, &d2), Ok((0u32, 1u32)));

        let (_, t3, d3) = events.get(3).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &t3.get(0).unwrap()),
            Ok(PAUSE_CHANGED_EVENT)
        );
        assert_eq!(<(bool, bool)>::try_from_val(&env, &d3), Ok((false, true)));

        let (_, t4, d4) = events.get(4).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &t4.get(0).unwrap()),
            Ok(symbol_short!("vol_rec"))
        );
        assert_eq!(i128::try_from_val(&env, &d4), Ok(100i128));

        let (_, t5, d5) = events.get(5).unwrap();
        assert_eq!(
            Symbol::try_from_val(&env, &t5.get(0).unwrap()),
            Ok(symbol_short!("auc_bid"))
        );
        assert_eq!(u64::try_from_val(&env, &t5.get(1).unwrap()), Ok(7u64));
        assert_eq!(
            Address::try_from_val(&env, &t5.get(2).unwrap()),
            Ok(subject)
        );
        assert_eq!(i128::try_from_val(&env, &d5), Ok(500i128));
    }
}
