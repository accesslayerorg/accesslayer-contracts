//! #1385: versioned admin rotation and pending-authority reads.

use super::{VestingContract, VestingContractClient};
use soroban_sdk::testutils::{Address as _, Ledger};
use soroban_sdk::{Address, Env};

fn setup() -> (Env, VestingContractClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let id = env.register(VestingContract, ());
    let client = VestingContractClient::new(&env, &id);
    let admin = Address::generate(&env);
    client.init(&admin);
    (env, client, admin)
}

#[test]
fn version_starts_at_zero_and_increments_on_each_rotation() {
    let (env, client, admin) = setup();
    assert_eq!(client.get_admin_version(), 0);

    let first = Address::generate(&env);
    client.propose_admin(&admin, &first);
    client.accept_admin(&first);
    assert_eq!(client.get_admin_version(), 1);
    assert_eq!(client.get_admin(), Some(first.clone()));

    let second = Address::generate(&env);
    client.propose_admin(&first, &second);
    client.accept_admin(&second);
    assert_eq!(client.get_admin_version(), 2);
    assert_eq!(client.get_admin(), Some(second));
}

#[test]
fn a_cancelled_transfer_does_not_change_the_version_or_the_admin() {
    let (env, client, admin) = setup();
    let candidate = Address::generate(&env);
    client.propose_admin(&admin, &candidate);
    client.cancel_admin_transfer(&admin);

    assert_eq!(client.get_admin_version(), 0);
    assert_eq!(client.get_admin(), Some(admin));
    assert!(client.pending_admin().is_none());
}

#[test]
fn pending_state_is_readable_before_acceptance() {
    let (env, client, admin) = setup();
    let candidate = Address::generate(&env);
    client.propose_admin(&admin, &candidate);

    let pending = client.pending_admin().expect("pending transfer");
    assert_eq!(pending.address, candidate);
    assert_eq!(client.get_admin(), Some(admin));
    assert_eq!(client.get_admin_version(), 0);
}

#[test]
fn a_replaced_proposal_cannot_be_accepted() {
    let (env, client, admin) = setup();
    let stale = Address::generate(&env);
    let current = Address::generate(&env);
    client.propose_admin(&admin, &stale);
    client.propose_admin(&admin, &current);

    assert!(client.try_accept_admin(&stale).is_err());
    assert_eq!(client.get_admin_version(), 0);

    client.accept_admin(&current);
    assert_eq!(client.get_admin(), Some(current));
    assert_eq!(client.get_admin_version(), 1);
}

#[test]
fn acceptance_after_the_window_is_rejected() {
    let (env, client, admin) = setup();
    let candidate = Address::generate(&env);
    client.propose_admin(&admin, &candidate);
    let expiry = client
        .pending_admin()
        .expect("pending transfer")
        .expiry_ledger;

    env.ledger().with_mut(|l| l.sequence_number = expiry + 1);

    assert!(client.try_accept_admin(&candidate).is_err());
    assert_eq!(client.get_admin(), Some(admin));
    assert_eq!(client.get_admin_version(), 0);
}

#[test]
fn a_non_admin_cannot_propose_or_cancel() {
    let (env, client, admin) = setup();
    let stranger = Address::generate(&env);
    let candidate = Address::generate(&env);

    assert!(client.try_propose_admin(&stranger, &candidate).is_err());

    client.propose_admin(&admin, &candidate);
    assert!(client.try_cancel_admin_transfer(&stranger).is_err());
    assert!(client.pending_admin().is_some());
}
