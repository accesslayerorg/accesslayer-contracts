//! Tests for issue #1512: key whitelist Merkle root updates gated by admin
//! signatures.

mod contract_test_env;

use contract_test_env::{register_creator_keys, test_env_with_auths};
use creator_keys::events::{WhitelistRootUpdatedEvent, WHITELIST_ROOT_UPDATED_EVENT_NAME};
use creator_keys::whitelist_merkle_root::{
    whitelist_leaf, MAX_ROOT_HISTORY, MAX_WHITELIST_SIGNERS,
};
use creator_keys::WhitelistRootError;
use soroban_sdk::testutils::{Address as _, Events};
use soroban_sdk::{vec, Address, Bytes, BytesN, Env, String, Symbol, TryFromVal, Vec};

fn register_creator(env: &Env, client: &creator_keys::CreatorKeysContractClient<'_>) -> Address {
    let creator = Address::generate(env);
    client.register_creator(
        &creator_keys::RegisterCreatorParams {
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
    creator
}

fn root(env: &Env, seed: u8) -> BytesN<32> {
    BytesN::from_array(env, &[seed; 32])
}

/// Sorted-pair SHA-256 over two nodes, mirroring the contract's proof walk.
fn hash_pair(env: &Env, a: &BytesN<32>, b: &BytesN<32>) -> BytesN<32> {
    let (low, high) = if a <= b { (a, b) } else { (b, a) };
    let mut buf = Bytes::from_array(env, &low.to_array());
    buf.extend_from_array(&high.to_array());
    env.crypto().sha256(&buf).to_bytes()
}

/// The `wl_root` event published by the last call, if any.
fn root_event(env: &Env) -> Option<WhitelistRootUpdatedEvent> {
    env.events().all().iter().find_map(|(_, topics, data)| {
        let is_root_event = topics.iter().any(|topic| {
            Symbol::try_from_val(env, &topic)
                .map(|symbol| symbol == WHITELIST_ROOT_UPDATED_EVENT_NAME)
                .unwrap_or(false)
        });
        if is_root_event {
            WhitelistRootUpdatedEvent::try_from_val(env, &data).ok()
        } else {
            None
        }
    })
}

#[test]
fn creator_alone_can_publish_root_without_multisig_admins() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let commitment = root(&env, 7);

    let stored = client.update_whitelist_root(&creator, &commitment, &vec![&env, creator.clone()]);

    assert_eq!(stored.root, commitment);
    assert_eq!(stored.version, 1);
    assert_eq!(stored.threshold, 1);
    assert_eq!(stored.signer_count, 1);
    assert_eq!(stored.updated_ledger, env.ledger().sequence());
}

#[test]
fn getter_returns_the_stored_root_and_last_updated_ledger() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);

    assert!(client.get_whitelist_root(&creator).is_none());

    client.update_whitelist_root(&creator, &root(&env, 1), &vec![&env, creator.clone()]);

    let stored = client.get_whitelist_root(&creator).unwrap();
    assert_eq!(stored.root, root(&env, 1));
    assert_eq!(stored.updated_ledger, env.ledger().sequence());
}

#[test]
fn each_update_bumps_the_version_and_records_the_previous_root() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let signers = vec![&env, creator.clone()];

    client.update_whitelist_root(&creator, &root(&env, 1), &signers);
    let second = client.update_whitelist_root(&creator, &root(&env, 2), &signers);

    assert_eq!(second.root, root(&env, 2));
    assert_eq!(second.version, 2);

    let history = client.get_whitelist_root_history(&creator);
    assert_eq!(history.len(), 1);
    assert_eq!(history.get(0).unwrap().root, root(&env, 1));
    assert_eq!(history.get(0).unwrap().version, 1);
    assert_eq!(
        history.get(0).unwrap().replaced_at_ledger,
        env.ledger().sequence()
    );

    // The live root is not duplicated into history.
    let current = client.get_whitelist_root(&creator).unwrap();
    assert_eq!(current.root, root(&env, 2));
    assert!(history.iter().all(|entry| entry.root != current.root));
}

#[test]
fn history_keeps_a_bounded_trailing_window_of_superseded_roots() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let signers = vec![&env, creator.clone()];

    let updates = MAX_ROOT_HISTORY + 3;
    for seed in 1..=updates {
        client.update_whitelist_root(&creator, &root(&env, seed as u8), &signers);
    }

    let history = client.get_whitelist_root_history(&creator);
    assert_eq!(history.len(), MAX_ROOT_HISTORY);

    // Oldest entries were dropped; the newest superseded root is the second to
    // last update.
    let newest = history.get(history.len() - 1).unwrap();
    assert_eq!(newest.root, root(&env, (updates - 1) as u8));
    let oldest_kept = history.get(0).unwrap();
    assert_eq!(
        oldest_kept.root,
        root(&env, (updates - MAX_ROOT_HISTORY) as u8)
    );
}

#[test]
fn first_publish_has_no_history() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);

    client.update_whitelist_root(&creator, &root(&env, 1), &vec![&env, creator.clone()]);

    assert_eq!(client.get_whitelist_root_history(&creator).len(), 0);
}

#[test]
fn zero_root_is_rejected() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);

    let result =
        client.try_update_whitelist_root(&creator, &root(&env, 0), &vec![&env, creator.clone()]);

    assert_eq!(result, Err(Ok(WhitelistRootError::EmptyRoot)));
    assert!(client.get_whitelist_root(&creator).is_none());
}

#[test]
fn unregistered_key_cannot_publish_a_root() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let stranger = Address::generate(&env);

    let result =
        client.try_update_whitelist_root(&stranger, &root(&env, 3), &vec![&env, stranger.clone()]);

    assert_eq!(result, Err(Ok(WhitelistRootError::NotRegistered)));
}

#[test]
fn address_outside_the_admin_set_is_rejected() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let admin = Address::generate(&env);
    let outsider = Address::generate(&env);
    client.set_multisig_admins(&creator, &vec![&env, admin.clone()]);

    let result = client.try_update_whitelist_root(
        &creator,
        &root(&env, 4),
        &vec![&env, admin.clone(), outsider],
    );

    assert_eq!(result, Err(Ok(WhitelistRootError::UnauthorizedSigner)));
    assert!(client.get_whitelist_root(&creator).is_none());
}

#[test]
fn repeated_admin_signature_is_rejected() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let admin = Address::generate(&env);
    client.set_multisig_admins(&creator, &vec![&env, admin.clone()]);

    let result = client.try_update_whitelist_root(
        &creator,
        &root(&env, 5),
        &vec![&env, admin.clone(), admin.clone()],
    );

    assert_eq!(result, Err(Ok(WhitelistRootError::DuplicateSigner)));
    assert!(client.get_whitelist_root(&creator).is_none());
}

#[test]
fn default_threshold_requires_the_whole_admin_set() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let admin_a = Address::generate(&env);
    let admin_b = Address::generate(&env);
    client.set_multisig_admins(&creator, &vec![&env, admin_a.clone(), admin_b.clone()]);

    let partial =
        client.try_update_whitelist_root(&creator, &root(&env, 6), &vec![&env, admin_a.clone()]);
    assert_eq!(partial, Err(Ok(WhitelistRootError::InsufficientSignatures)));

    let stored = client.update_whitelist_root(
        &creator,
        &root(&env, 6),
        &vec![&env, admin_a.clone(), admin_b.clone()],
    );
    assert_eq!(stored.version, 1);
    assert_eq!(stored.threshold, 2);
    assert_eq!(stored.signer_count, 2);
}

#[test]
fn lowered_threshold_accepts_fewer_signatures() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let admin_a = Address::generate(&env);
    let admin_b = Address::generate(&env);
    let admin_c = Address::generate(&env);
    client.set_multisig_admins(
        &creator,
        &vec![&env, admin_a.clone(), admin_b.clone(), admin_c.clone()],
    );

    client.set_whitelist_admin_threshold(&creator, &2);

    let stored = client.update_whitelist_root(
        &creator,
        &root(&env, 8),
        &vec![&env, admin_a.clone(), admin_b.clone()],
    );
    assert_eq!(stored.threshold, 2);
    assert_eq!(stored.signer_count, 3);

    let single = client.try_update_whitelist_root(&creator, &root(&env, 9), &vec![&env, admin_c]);
    assert_eq!(single, Err(Ok(WhitelistRootError::InsufficientSignatures)));
}

#[test]
fn threshold_must_stay_within_the_signer_set() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let admin = Address::generate(&env);

    let too_large = client.try_set_whitelist_admin_threshold(&creator, &2);
    assert_eq!(too_large, Err(Ok(WhitelistRootError::InvalidThreshold)));

    let zero = client.try_set_whitelist_admin_threshold(&creator, &0);
    assert_eq!(zero, Err(Ok(WhitelistRootError::InvalidThreshold)));

    client.set_multisig_admins(&creator, &vec![&env, admin.clone()]);
    client.set_whitelist_admin_threshold(&creator, &1);
    let stored = client.update_whitelist_root(&creator, &root(&env, 10), &vec![&env, admin]);
    assert_eq!(stored.threshold, 1);
}

#[test]
fn threshold_change_needs_the_creator() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let admin = Address::generate(&env);
    client.set_multisig_admins(&creator, &vec![&env, admin.clone()]);

    // Only the creator can lower the threshold, so the recorded auth tree for
    // this call must contain the creator.
    client.set_whitelist_admin_threshold(&creator, &1);
    let auths = env.auths();
    assert!(auths.iter().any(|(address, _)| *address == creator));
}

#[test]
fn too_many_signatures_are_rejected() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let mut signatures: Vec<Address> = Vec::new(&env);
    for _ in 0..=MAX_WHITELIST_SIGNERS {
        signatures.push_back(creator.clone());
    }

    let result = client.try_update_whitelist_root(&creator, &root(&env, 11), &signatures);

    assert_eq!(result, Err(Ok(WhitelistRootError::TooManySignatures)));
}

#[test]
fn event_reports_the_previous_root_the_new_root_and_the_admin_count() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let admin_a = Address::generate(&env);
    let admin_b = Address::generate(&env);
    client.set_multisig_admins(&creator, &vec![&env, admin_a.clone(), admin_b.clone()]);
    let signatures = vec![&env, admin_a.clone(), admin_b.clone()];

    client.update_whitelist_root(&creator, &root(&env, 12), &signatures);
    let first = root_event(&env).expect("root update must emit wl_root");
    assert_eq!(first.key_id, creator);
    assert_eq!(first.old_root, None);
    assert_eq!(first.new_root, root(&env, 12));
    assert_eq!(first.admin_count, 2);

    client.update_whitelist_root(&creator, &root(&env, 13), &signatures);
    let second = root_event(&env).expect("rotation must emit wl_root");
    assert_eq!(second.old_root, Some(root(&env, 12)));
    assert_eq!(second.new_root, root(&env, 13));
    assert_eq!(second.admin_count, 2);
}

#[test]
fn rejected_update_emits_no_event() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let admin_a = Address::generate(&env);
    let admin_b = Address::generate(&env);
    client.set_multisig_admins(&creator, &vec![&env, admin_a.clone(), admin_b.clone()]);

    let _ = client.try_update_whitelist_root(&creator, &root(&env, 14), &vec![&env, admin_a]);

    assert!(root_event(&env).is_none());
}

#[test]
fn proof_verifies_members_and_rejects_outsiders() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);

    let member = Address::generate(&env);
    let other = Address::generate(&env);
    let outsider = Address::generate(&env);

    let member_leaf = whitelist_leaf(&env, &creator, &member);
    let other_leaf = whitelist_leaf(&env, &creator, &other);
    let commitment = hash_pair(&env, &member_leaf, &other_leaf);

    client.update_whitelist_root(&creator, &commitment, &vec![&env, creator.clone()]);

    assert!(client.verify_whitelist_merkle_proof(
        &creator,
        &member,
        &vec![&env, other_leaf.clone()]
    ));
    assert!(client.verify_whitelist_merkle_proof(
        &creator,
        &other,
        &vec![&env, member_leaf.clone()]
    ));
    assert!(!client.verify_whitelist_merkle_proof(&creator, &outsider, &vec![&env, other_leaf]));
}

#[test]
fn proof_verification_fails_without_a_published_root() {
    let env = test_env_with_auths();
    let (client, _) = register_creator_keys(&env);
    let creator = register_creator(&env, &client);
    let wallet = Address::generate(&env);

    assert!(!client.verify_whitelist_merkle_proof(&creator, &wallet, &Vec::new(&env)));
}

#[test]
fn leaf_is_bound_to_the_key() {
    let env = test_env_with_auths();
    let key_a = Address::generate(&env);
    let key_b = Address::generate(&env);
    let wallet = Address::generate(&env);

    assert_ne!(
        whitelist_leaf(&env, &key_a, &wallet),
        whitelist_leaf(&env, &key_b, &wallet)
    );
}
