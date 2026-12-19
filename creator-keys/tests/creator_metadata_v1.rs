use creator_keys::{
    events, ContractError, CreatorKeysContract, CreatorKeysContractClient, CreatorMetadataV1,
    MAX_CREATOR_BIO_BYTES, MAX_CREATOR_DISPLAY_NAME_BYTES, MAX_CREATOR_LINK_BYTES,
    MAX_CREATOR_SOCIAL_LINKS,
};
use soroban_sdk::{
    testutils::{Address as _, Events, MockAuth, MockAuthInvoke},
    vec, Address, Env, IntoVal, String, Symbol,
};

fn setup() -> (Env, CreatorKeysContractClient<'static>, Address) {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(&env, &contract_id);
    let creator = Address::generate(&env);
    client.register_creator(
        &creator_keys::RegisterCreatorParams {
            creator: creator.clone(),
            handle: String::from_str(&env, "legacy_creator"),
        },
        &None,
        &None,
        &None,
        &None,
        &None,
        &None,
    );
    (env, client, creator)
}

fn metadata(env: &Env) -> CreatorMetadataV1 {
    CreatorMetadataV1 {
        display_name: String::from_str(env, "Creator Display"),
        bio: String::from_str(env, "A short creator biography."),
        avatar_url: String::from_str(env, "ipfs://avatar"),
        social_links: vec![env, String::from_str(env, "https://example.test/social")],
        website_url: String::from_str(env, "https://example.test"),
    }
}

#[test]
fn legacy_creator_reads_default_then_mixed_v1_sidecar_without_changing_profile() {
    let (env, client, creator) = setup();
    let profile_before = client.get_creator(&creator);
    let missing = client.get_creator_metadata(&creator);
    assert_eq!(missing.schema_version, 0);
    assert_eq!(missing.display_name, String::from_str(&env, ""));
    assert_eq!(missing.bio, String::from_str(&env, ""));
    assert_eq!(missing.avatar_url, String::from_str(&env, ""));
    assert!(missing.social_links.is_empty());
    assert_eq!(missing.website_url, String::from_str(&env, ""));

    let submitted = metadata(&env);
    client.set_creator_metadata(&creator, &submitted);

    let (_, topics, data) = env.events().all().last().unwrap();
    let event_name: Symbol = topics.get(0).unwrap().into_val(&env);
    let event_creator: Address = topics.get(1).unwrap().into_val(&env);
    let schema_version: u32 = data.into_val(&env);
    assert_eq!(event_name, events::CREATOR_METADATA_UPDATED_EVENT_NAME);
    assert_eq!(event_creator, creator);
    assert_eq!(schema_version, 1);

    let stored = client.get_creator_metadata(&creator);
    assert_eq!(stored.schema_version, 1);
    assert_eq!(stored.display_name, submitted.display_name);
    assert_eq!(stored.bio, submitted.bio);
    assert_eq!(stored.avatar_url, submitted.avatar_url);
    assert_eq!(stored.social_links, submitted.social_links);
    assert_eq!(stored.website_url, submitted.website_url);
    assert_eq!(client.get_creator(&creator), profile_before);
    assert_eq!(client.get_creator_metadata(&creator), stored);
}

#[test]
fn metadata_updates_are_repeatable_and_empty_fields_clear_values() {
    let (env, client, creator) = setup();
    let submitted = metadata(&env);
    client.set_creator_metadata(&creator, &submitted);
    client.set_creator_metadata(&creator, &submitted);
    assert_eq!(client.get_creator_metadata(&creator).schema_version, 1);

    let empty = CreatorMetadataV1 {
        display_name: String::from_str(&env, ""),
        bio: String::from_str(&env, ""),
        avatar_url: String::from_str(&env, ""),
        social_links: soroban_sdk::Vec::new(&env),
        website_url: String::from_str(&env, ""),
    };
    client.set_creator_metadata(&creator, &empty);
    let cleared = client.get_creator_metadata(&creator);
    assert_eq!(cleared.schema_version, 1);
    assert_eq!(cleared.display_name, String::from_str(&env, ""));
    assert!(cleared.social_links.is_empty());
}

#[test]
fn metadata_write_accepts_creator_authorization_for_the_exact_invocation() {
    let (env, client, creator) = setup();
    let contract_id = client.address.clone();
    let submitted = metadata(&env);
    let invocation = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "set_creator_metadata",
        args: (creator.clone(), submitted.clone()).into_val(&env),
        sub_invokes: &[],
    };
    env.mock_auths(&[MockAuth {
        address: &creator,
        invoke: &invocation,
    }]);

    client.set_creator_metadata(&creator, &submitted);
    assert_eq!(
        client.get_creator_metadata(&creator).display_name,
        submitted.display_name
    );
}

#[test]
fn metadata_write_rejects_outsider_authorization_without_state_change() {
    let (env, client, creator) = setup();
    let contract_id = client.address.clone();
    let outsider = Address::generate(&env);
    let submitted = metadata(&env);
    let invocation = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "set_creator_metadata",
        args: (creator.clone(), submitted.clone()).into_val(&env),
        sub_invokes: &[],
    };
    env.mock_auths(&[MockAuth {
        address: &outsider,
        invoke: &invocation,
    }]);

    assert!(client
        .try_set_creator_metadata(&creator, &submitted)
        .is_err());
    let unchanged = client.get_creator_metadata(&creator);
    assert_eq!(unchanged.schema_version, 0);
    assert_eq!(unchanged.display_name, String::from_str(&env, ""));
}

#[test]
fn metadata_bounds_accept_maximum_values_and_reject_oversized_values_atomically() {
    let (env, client, creator) = setup();
    let max_value = |length: u32| String::from_str(&env, &"x".repeat(length as usize));
    let at_limits = CreatorMetadataV1 {
        display_name: max_value(MAX_CREATOR_DISPLAY_NAME_BYTES),
        bio: max_value(MAX_CREATOR_BIO_BYTES),
        avatar_url: max_value(MAX_CREATOR_LINK_BYTES),
        social_links: vec![
            &env,
            max_value(MAX_CREATOR_LINK_BYTES),
            max_value(MAX_CREATOR_LINK_BYTES),
            max_value(MAX_CREATOR_LINK_BYTES),
            max_value(MAX_CREATOR_LINK_BYTES),
            max_value(MAX_CREATOR_LINK_BYTES),
        ],
        website_url: max_value(MAX_CREATOR_LINK_BYTES),
    };
    assert_eq!(at_limits.social_links.len(), MAX_CREATOR_SOCIAL_LINKS);
    client.set_creator_metadata(&creator, &at_limits);
    let before = client.get_creator_metadata(&creator);

    let mut oversized = at_limits.clone();
    oversized.display_name = max_value(MAX_CREATOR_DISPLAY_NAME_BYTES + 1);
    let result = client.try_set_creator_metadata(&creator, &oversized);
    assert_eq!(result, Err(Ok(ContractError::InvalidCreatorMetadata)));
    assert_eq!(client.get_creator_metadata(&creator), before);

    let mut invalid_values = std::vec::Vec::new();
    oversized = at_limits.clone();
    oversized.bio = max_value(MAX_CREATOR_BIO_BYTES + 1);
    invalid_values.push(oversized);
    oversized = at_limits.clone();
    oversized.avatar_url = max_value(MAX_CREATOR_LINK_BYTES + 1);
    invalid_values.push(oversized);
    oversized = at_limits.clone();
    oversized.website_url = max_value(MAX_CREATOR_LINK_BYTES + 1);
    invalid_values.push(oversized);
    oversized = at_limits.clone();
    oversized
        .social_links
        .push_back(max_value(MAX_CREATOR_LINK_BYTES + 1));
    invalid_values.push(oversized);
    oversized = at_limits;
    oversized.social_links.push_back(max_value(1));
    invalid_values.push(oversized);

    for invalid in invalid_values {
        let result = client.try_set_creator_metadata(&creator, &invalid);
        assert_eq!(result, Err(Ok(ContractError::InvalidCreatorMetadata)));
        assert_eq!(client.get_creator_metadata(&creator), before);
    }
}

#[test]
fn unknown_creator_metadata_has_stable_empty_default() {
    let (env, client, _) = setup();
    let unknown = Address::generate(&env);
    let result = client.get_creator_metadata(&unknown);
    assert_eq!(result.schema_version, 0);
    assert_eq!(result.display_name, String::from_str(&env, ""));
    assert!(result.social_links.is_empty());
}
