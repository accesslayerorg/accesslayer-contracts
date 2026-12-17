//! The existing fee-recipient transition event must remain an auditable
//! record of a routing change without implying creator ownership migration.

mod contract_test_env;

use contract_test_env::{register_creator_keys, register_test_creator, test_env_with_auths};
use creator_keys::events::{self, CreatorFeeRecipientUpdatedEvent};
use soroban_sdk::{
    testutils::{Address as _, Events},
    Address, Env, IntoVal, Symbol,
};

fn rotation_events(env: &Env) -> std::vec::Vec<CreatorFeeRecipientUpdatedEvent> {
    env.events()
        .all()
        .iter()
        .filter_map(|(_, topics, data)| {
            let name: Symbol = topics.get(0)?.into_val(env);
            (name == events::CREATOR_FEE_RECIPIENT_UPDATED_EVENT_NAME).then(|| data.into_val(env))
        })
        .collect()
}

#[test]
fn real_rotation_emits_existing_transition_payload_and_repeat_is_noop() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_test_creator(&env, &client, "alice");
    let old_recipient = client.get_creator_fee_recipient(&creator);
    let new_recipient = Address::generate(&env);

    client.update_creator_fee_recipient(&creator, &new_recipient);
    let emitted = rotation_events(&env);
    assert_eq!(emitted.len(), 1);
    assert_eq!(emitted[0].creator_id, creator);
    assert_eq!(emitted[0].old_recipient, old_recipient);
    assert_eq!(emitted[0].new_recipient, new_recipient);

    // Repeating the now-current address is an authorized no-op: no duplicate
    // event and no change to the creator identity or accrued state.
    client.update_creator_fee_recipient(&creator, &new_recipient);
    assert!(rotation_events(&env).is_empty());
    assert_eq!(client.get_creator_fee_recipient(&creator), new_recipient);
    assert_eq!(client.get_creator(&creator).creator, creator);
}
