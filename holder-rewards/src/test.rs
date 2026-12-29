use crate::{
    events::{
        AirdropClaimedEvent, AirdropCreatedEvent, KeySnapshotCreatedEvent,
        AIRDROP_CLAIMED_EVENT_NAME, AIRDROP_CREATED_EVENT_NAME, KEY_SNAPSHOT_CREATED_EVENT_NAME,
    },
    key_snapshots::MAX_SNAPSHOT_HOLDERS,
    AirdropAllocation, ContractError, HolderRewardsContract, HolderRewardsContractClient,
    MAX_AIRDROP_HOLDERS,
};
use soroban_sdk::{
    contract, contractimpl, contracttype,
    testutils::{Address as _, Events, Ledger as _},
    token::{StellarAssetClient, TokenClient},
    xdr::ToXdr,
    Address, Bytes, BytesN, Env, IntoVal, Symbol, TryFromVal, Val, Vec,
};
use test_utils::ShortDeliveringToken;

// ── Mock creator-keys contract ────────────────────────────────────────────────

#[derive(Clone)]
#[contracttype]
pub enum MockKey {
    Registry(Address),
    Balance(Address, Address),
    BalanceAt(Address, Address, u32),
}

/// Minimal stand-in for the creator-keys contract exposing the read-only
/// interface `holder-rewards` depends on.
#[contract]
pub struct MockCreatorKeys;

#[contractimpl]
impl MockCreatorKeys {
    pub fn set_holder_registry(env: Env, key_id: Address, holders: Vec<Address>) {
        env.storage()
            .instance()
            .set(&MockKey::Registry(key_id), &holders);
    }

    pub fn set_key_balance(env: Env, creator: Address, wallet: Address, balance: u32) {
        env.storage()
            .instance()
            .set(&MockKey::Balance(creator, wallet), &balance);
    }

    pub fn get_holder_registry(env: Env, key_id: Address) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&MockKey::Registry(key_id))
            .unwrap_or_else(|| Vec::new(&env))
    }

    pub fn get_key_balance(env: Env, creator: Address, wallet: Address) -> u32 {
        env.storage()
            .instance()
            .get(&MockKey::Balance(creator, wallet))
            .unwrap_or(0)
    }

    pub fn set_balance_at(env: Env, creator: Address, wallet: Address, ledger: u32, balance: u32) {
        env.storage()
            .instance()
            .set(&MockKey::BalanceAt(creator, wallet, ledger), &balance);
    }

    pub fn balance_at(env: Env, holder: Address, key_id: Address, ledger: u32) -> u32 {
        env.storage()
            .instance()
            .get(&MockKey::BalanceAt(key_id, holder, ledger))
            .unwrap_or(0)
    }
}

// ── Setup helpers ─────────────────────────────────────────────────────────────

const REWARD_TOTAL: i128 = 1_000;

fn setup(
    env: &Env,
) -> (
    HolderRewardsContractClient<'_>,
    MockCreatorKeysClient<'_>,
    Address,
    Address,
) {
    let id = env.register(HolderRewardsContract, ());
    let client = HolderRewardsContractClient::new(env, &id);
    let mock_id = env.register(MockCreatorKeys, ());
    let mock = MockCreatorKeysClient::new(env, &mock_id);
    let admin = Address::generate(env);
    client.init(&admin, &mock_id);
    (client, mock, admin, id)
}

/// Register a reward token, mint `mint_amount` to `funder`, and return the
/// token contract address.
fn setup_token(env: &Env, funder: &Address, mint_amount: i128) -> Address {
    let sac = env.register_stellar_asset_contract_v2(Address::generate(env));
    let token_addr = sac.address();
    StellarAssetClient::new(env, &token_addr).mint(funder, &mint_amount);
    token_addr
}

fn setup_allowed_token(
    env: &Env,
    client: &HolderRewardsContractClient,
    admin: &Address,
    funder: &Address,
    mint_amount: i128,
) -> Address {
    let token_addr = setup_token(env, funder, mint_amount);
    client.allowlist_token(admin, &token_addr);
    token_addr
}

/// Register `key_id` with holders `[(wallet, balance), ...]` in the mock.
fn setup_holders(
    env: &Env,
    mock: &MockCreatorKeysClient,
    key_id: &Address,
    holders: &[(Address, u32)],
) {
    let mut registry = Vec::new(env);
    for (wallet, balance) in holders {
        registry.push_back(wallet.clone());
        mock.set_key_balance(key_id, wallet, balance);
    }
    mock.set_holder_registry(key_id, &registry);
}

fn get_events<T>(env: &Env, topic_symbol: &str) -> Vec<T>
where
    T: IntoVal<Env, Val> + TryFromVal<Env, Val>,
{
    let mut matching = Vec::new(env);
    for (_, topics, data) in env.events().all().iter() {
        if let Some(first) = topics.get(0) {
            if Symbol::try_from_val(env, &first) == Ok(Symbol::new(env, topic_symbol)) {
                if let Ok(event) = T::try_from_val(env, &data) {
                    matching.push_back(event);
                }
            }
        }
    }
    matching
}

// ── Pro-rata allocation ───────────────────────────────────────────────────────

#[test]
fn test_pro_rata_allocation_computed_from_snapshot_balances() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    setup_holders(
        &env,
        &mock,
        &key_id,
        &[(alice.clone(), 30), (bob.clone(), 70)],
    );

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    // Alice holds 30/100 keys → 30% of 1_000; Bob holds 70/100 → 70%.
    let alice_alloc = client.get_airdrop_allocation(&airdrop_id, &alice);
    assert_eq!(
        alice_alloc,
        AirdropAllocation {
            claimable: 300,
            claimed: 0
        }
    );
    let bob_alloc = client.get_airdrop_allocation(&airdrop_id, &bob);
    assert_eq!(
        bob_alloc,
        AirdropAllocation {
            claimable: 700,
            claimed: 0
        }
    );
}

#[test]
fn test_claim_transfers_pro_rata_share() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, contract_id) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    setup_holders(
        &env,
        &mock,
        &key_id,
        &[(alice.clone(), 30), (bob.clone(), 70)],
    );

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    let claimed = client.claim_airdrop(&airdrop_id, &alice);
    assert_eq!(claimed, 300);

    let token_client = TokenClient::new(&env, &token);
    assert_eq!(token_client.balance(&alice), 300);
    assert_eq!(token_client.balance(&contract_id), 700);

    let claimed_bob = client.claim_airdrop(&airdrop_id, &bob);
    assert_eq!(claimed_bob, 700);
    assert_eq!(token_client.balance(&bob), 700);
    assert_eq!(token_client.balance(&contract_id), 0);
}

// ── Double claim ──────────────────────────────────────────────────────────────

#[test]
fn test_double_claim_reverts_with_already_claimed() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    assert_eq!(client.claim_airdrop(&airdrop_id, &alice), 1_000);

    let result = client.try_claim_airdrop(&airdrop_id, &alice);
    let err = result.unwrap_err().unwrap();
    assert!(
        matches!(err, ContractError::AlreadyClaimed),
        "expected AlreadyClaimed, got {err:?}"
    );
}

// ── Snapshot isolation ────────────────────────────────────────────────────────

#[test]
fn test_post_snapshot_balance_changes_do_not_affect_allocation() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    setup_holders(
        &env,
        &mock,
        &key_id,
        &[(alice.clone(), 30), (bob.clone(), 70)],
    );

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    // After the snapshot: Alice dumps all her keys, Bob doubles his, and a
    // new holder arrives — none of this may change the frozen allocation.
    mock.set_key_balance(&key_id, &alice, &0u32);
    mock.set_key_balance(&key_id, &bob, &140u32);
    let carol = Address::generate(&env);
    mock.set_key_balance(&key_id, &carol, &10u32);

    let alice_alloc = client.get_airdrop_allocation(&airdrop_id, &alice);
    assert_eq!(
        alice_alloc,
        AirdropAllocation {
            claimable: 300,
            claimed: 0
        }
    );
    let bob_alloc = client.get_airdrop_allocation(&airdrop_id, &bob);
    assert_eq!(
        bob_alloc,
        AirdropAllocation {
            claimable: 700,
            claimed: 0
        }
    );

    // Alice sold everything but can still claim her snapshot share.
    assert_eq!(client.claim_airdrop(&airdrop_id, &alice), 300);
    // Carol bought after the snapshot and gets nothing.
    let carol_alloc = client.get_airdrop_allocation(&airdrop_id, &carol);
    assert_eq!(
        carol_alloc,
        AirdropAllocation {
            claimable: 0,
            claimed: 0
        }
    );
    let result = client.try_claim_airdrop(&airdrop_id, &carol);
    let err = result.unwrap_err().unwrap();
    assert!(
        matches!(err, ContractError::NoAllocation),
        "expected NoAllocation, got {err:?}"
    );
}

// ── Allocation view ───────────────────────────────────────────────────────────

#[test]
fn test_get_airdrop_allocation_tracks_claimed_amount() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    // Before claiming: full allocation claimable, nothing claimed.
    assert_eq!(
        client.get_airdrop_allocation(&airdrop_id, &alice),
        AirdropAllocation {
            claimable: 1_000,
            claimed: 0
        }
    );

    client.claim_airdrop(&airdrop_id, &alice);

    // After claiming: nothing claimable, full allocation reported as claimed.
    assert_eq!(
        client.get_airdrop_allocation(&airdrop_id, &alice),
        AirdropAllocation {
            claimable: 0,
            claimed: 1_000
        }
    );
}

#[test]
fn test_get_airdrop_allocation_returns_zero_for_unknown_wallet() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    let stranger = Address::generate(&env);
    assert_eq!(
        client.get_airdrop_allocation(&airdrop_id, &stranger),
        AirdropAllocation {
            claimable: 0,
            claimed: 0
        }
    );
}

#[test]
fn test_get_airdrop_allocation_reverts_for_unknown_airdrop() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, _, _, _) = setup(&env);

    let wallet = Address::generate(&env);
    let result = client.try_get_airdrop_allocation(&99u64, &wallet);
    let err = result.unwrap_err().unwrap();
    assert!(
        matches!(err, ContractError::AirdropNotFound),
        "expected AirdropNotFound, got {err:?}"
    );
}

// ── Events ────────────────────────────────────────────────────────────────────

#[test]
fn test_airdrop_created_event_emitted_with_correct_data() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    setup_holders(
        &env,
        &mock,
        &key_id,
        &[(alice.clone(), 30), (bob.clone(), 70)],
    );

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    let events: Vec<AirdropCreatedEvent> = get_events(&env, AIRDROP_CREATED_EVENT_NAME);
    assert_eq!(events.len(), 1);
    let event = events.get(0).unwrap();
    assert_eq!(event.airdrop_id, airdrop_id);
    assert_eq!(event.key_id, key_id);
    assert_eq!(event.funder, funder);
    assert_eq!(event.reward_token, token);
    assert_eq!(event.total_amount, REWARD_TOTAL);
    assert_eq!(event.total_snapshot_supply, 100);
    assert_eq!(event.snapshot_ledger, env.ledger().sequence());
}

#[test]
fn test_airdrop_claimed_event_emitted_with_correct_data() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    setup_holders(
        &env,
        &mock,
        &key_id,
        &[(alice.clone(), 30), (bob.clone(), 70)],
    );

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    client.claim_airdrop(&airdrop_id, &alice);

    let events: Vec<AirdropClaimedEvent> = get_events(&env, AIRDROP_CLAIMED_EVENT_NAME);
    assert_eq!(events.len(), 1);
    let event = events.get(0).unwrap();
    assert_eq!(event.airdrop_id, airdrop_id);
    assert_eq!(event.key_id, key_id);
    assert_eq!(event.wallet, alice);
    assert_eq!(event.amount, 300);
}

// ── Authorization and validation ──────────────────────────────────────────────

#[test]
fn test_create_airdrop_reverts_for_unauthorized_caller() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let rando = Address::generate(&env);
    let result = client.try_create_airdrop(&key_id, &rando, &token, &REWARD_TOTAL);
    let err = result.unwrap_err().unwrap();
    assert!(
        matches!(err, ContractError::Unauthorized),
        "expected Unauthorized, got {err:?}"
    );
}

#[test]
fn test_admin_can_create_airdrop_for_any_key() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let token = setup_allowed_token(&env, &client, &admin, &admin, REWARD_TOTAL);
    let airdrop_id = client.create_airdrop(&key_id, &admin, &token, &REWARD_TOTAL);
    assert_eq!(
        client.get_airdrop_allocation(&airdrop_id, &alice),
        AirdropAllocation {
            claimable: REWARD_TOTAL,
            claimed: 0
        }
    );
}

#[test]
fn test_create_airdrop_reverts_on_non_positive_amount() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let result = client.try_create_airdrop(&key_id, &funder, &token, &0i128);
    let err = result.unwrap_err().unwrap();
    assert!(
        matches!(err, ContractError::NotPositiveAmount),
        "expected NotPositiveAmount, got {err:?}"
    );
}

#[test]
fn test_create_airdrop_reverts_when_key_has_no_holders() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    // Registry contains only wallets whose balance has since gone to zero.
    let ghost = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(ghost, 0)]);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let result = client.try_create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);
    let err = result.unwrap_err().unwrap();
    assert!(
        matches!(err, ContractError::NoHolders),
        "expected NoHolders, got {err:?}"
    );
}

#[test]
fn test_create_airdrop_reverts_when_holder_limit_exceeded() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let mut registry = Vec::new(&env);
    for _ in 0..=MAX_AIRDROP_HOLDERS {
        let wallet = Address::generate(&env);
        mock.set_key_balance(&key_id, &wallet, &1u32);
        registry.push_back(wallet);
    }
    mock.set_holder_registry(&key_id, &registry);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    let result = client.try_create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);
    let err = result.unwrap_err().unwrap();
    assert!(
        matches!(err, ContractError::HolderLimitExceeded),
        "expected HolderLimitExceeded, got {err:?}"
    );
}

// ── Funding ───────────────────────────────────────────────────────────────────

#[test]
fn test_create_airdrop_escrows_funder_tokens() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, contract_id) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, REWARD_TOTAL);
    client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);

    let token_client = TokenClient::new(&env, &token);
    assert_eq!(token_client.balance(&funder), 0);
    assert_eq!(token_client.balance(&contract_id), REWARD_TOTAL);
}

#[test]
fn test_multiple_airdrops_get_distinct_ids_and_independent_snapshots() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let funder = key_id.clone(); // the key creator funds the airdrop
    let token = setup_allowed_token(&env, &client, &admin, &funder, 2 * REWARD_TOTAL);
    let first = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);
    let second = client.create_airdrop(&key_id, &funder, &token, &REWARD_TOTAL);
    assert_eq!(first, 1);
    assert_eq!(second, 2);

    // Both airdrops are claimable independently.
    assert_eq!(client.claim_airdrop(&first, &alice), REWARD_TOTAL);
    assert_eq!(client.claim_airdrop(&second, &alice), REWARD_TOTAL);
}

#[test]
fn test_short_delivering_token_reverts_claim_and_leaves_state_unchanged() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, contract_id) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 100)]);

    let funder = key_id.clone();
    let (short_token, short_token_id) = ShortDeliveringToken::register(&env);
    short_token.mint(&funder, &REWARD_TOTAL);
    client.allowlist_token(&admin, &short_token_id);
    let airdrop_id = client.create_airdrop(&key_id, &funder, &short_token_id, &REWARD_TOTAL);

    short_token.set_shortfall(&10);
    assert_eq!(
        client.try_claim_airdrop(&airdrop_id, &alice),
        Err(Ok(ContractError::UnsupportedToken))
    );
    assert_eq!(short_token.balance(&alice), 0);
    assert_eq!(short_token.balance(&contract_id), REWARD_TOTAL);
    assert_eq!(client.get_airdrop(&airdrop_id).total_claimed, 0);
    assert_eq!(
        client.get_airdrop_allocation(&airdrop_id, &alice).claimable,
        REWARD_TOTAL
    );
}

// ── Key-holder balance snapshots ──────────────────────────────────────────────

fn test_dsha(env: &Env, data: &Bytes) -> BytesN<32> {
    let first = Bytes::from_array(env, &env.crypto().sha256(data).to_array());
    env.crypto().sha256(&first).to_bytes()
}

fn test_leaf_hash(env: &Env, wallet: &Address, balance: u32) -> BytesN<32> {
    let wallet_xdr = wallet.clone().to_xdr(env);
    let mut pre = Bytes::new(env);
    pre.extend_from_slice(b"accesslayer.holder_snapshot.v1");
    pre.extend_from_array(&[0x00u8]);
    pre.extend_from_array(&wallet_xdr.len().to_be_bytes());
    pre.append(&wallet_xdr);
    pre.extend_from_array(&balance.to_be_bytes());
    test_dsha(env, &pre)
}

fn test_node_hash(env: &Env, a: &BytesN<32>, b: &BytesN<32>) -> BytesN<32> {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    let mut pre = Bytes::new(env);
    pre.extend_from_slice(b"accesslayer.holder_snapshot.v1");
    pre.extend_from_array(&[0x01u8]);
    pre.extend_from_array(&lo.to_array());
    pre.extend_from_array(&hi.to_array());
    test_dsha(env, &pre)
}

fn sorted_nonzero(env: &Env, entries: &[(Address, u32)]) -> (Vec<Address>, Vec<u32>) {
    let mut idxs: Vec<u32> = Vec::new(env);
    for (i, (_, balance)) in entries.iter().enumerate() {
        if *balance > 0 {
            idxs.push_back(i as u32);
        }
    }
    let mut i = 1u32;
    while i < idxs.len() {
        if let Some(key_idx) = idxs.get(i) {
            let (kw, kb) = &entries[key_idx as usize];
            let kx = kw.clone().to_xdr(env);
            let mut j = i;
            while j > 0 {
                if let Some(prev_idx) = idxs.get(j - 1) {
                    let (pw, pb) = &entries[prev_idx as usize];
                    let px = pw.clone().to_xdr(env);
                    if px < kx || (px == kx && *pb <= *kb) {
                        break;
                    }
                    idxs.set(j, prev_idx);
                    j -= 1;
                }
            }
            idxs.set(j, key_idx);
        }
        i += 1;
    }
    let mut wallets = Vec::new(env);
    let mut balances = Vec::new(env);
    for idx in idxs.iter() {
        wallets.push_back(entries[idx as usize].0.clone());
        balances.push_back(entries[idx as usize].1);
    }
    (wallets, balances)
}

fn leaves_of(env: &Env, wallets: &Vec<Address>, balances: &Vec<u32>) -> Vec<BytesN<32>> {
    let mut leaves = Vec::new(env);
    for i in 0..wallets.len() {
        if let (Some(w), Some(b)) = (wallets.get(i), balances.get(i)) {
            leaves.push_back(test_leaf_hash(env, &w, b));
        }
    }
    leaves
}

fn expected_root(env: &Env, leaves: &Vec<BytesN<32>>) -> BytesN<32> {
    if leaves.is_empty() {
        let mut pre = Bytes::new(env);
        pre.extend_from_slice(b"accesslayer.holder_snapshot.v1");
        pre.extend_from_array(&[0x02u8]);
        return test_dsha(env, &pre);
    }
    let mut level = leaves.clone();
    while level.len() > 1 {
        let len = level.len();
        let mut next: Vec<BytesN<32>> = Vec::new(env);
        let mut i = 0u32;
        while i < len {
            if i + 1 < len {
                if let (Some(l), Some(r)) = (level.get(i), level.get(i + 1)) {
                    next.push_back(test_node_hash(env, &l, &r));
                }
            } else if let Some(last) = level.get(i) {
                next.push_back(last);
            }
            i += 2;
        }
        level = next;
    }
    level.get(0).unwrap()
}

fn expected_proof(env: &Env, leaves: &Vec<BytesN<32>>, index: u32) -> Vec<BytesN<32>> {
    let mut proof = Vec::new(env);
    let mut level = leaves.clone();
    let mut pos = index;
    while level.len() > 1 {
        let len = level.len();
        if pos % 2 == 1 {
            if let Some(sib) = level.get(pos - 1) {
                proof.push_back(sib);
            }
        } else if pos + 1 < len {
            if let Some(sib) = level.get(pos + 1) {
                proof.push_back(sib);
            }
        }
        let mut next: Vec<BytesN<32>> = Vec::new(env);
        let mut i = 0u32;
        while i < len {
            if i + 1 < len {
                if let (Some(l), Some(r)) = (level.get(i), level.get(i + 1)) {
                    next.push_back(test_node_hash(env, &l, &r));
                }
            } else if let Some(last) = level.get(i) {
                next.push_back(last);
            }
            i += 2;
        }
        level = next;
        pos /= 2;
    }
    proof
}

#[test]
fn test_key_snapshot_uses_historical_ledger_balances_and_metadata() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    let bob = Address::generate(&env);
    let carol = Address::generate(&env);

    env.ledger().set_sequence_number(100);
    // Live balances at ledger 100, replaced later at ledger 200.
    setup_holders(
        &env,
        &mock,
        &key_id,
        &[(carol.clone(), 0), (alice.clone(), 30), (bob.clone(), 70)],
    );
    for (wallet, balance) in [
        (alice.clone(), 30u32),
        (bob.clone(), 70u32),
        (carol.clone(), 0u32),
    ] {
        mock.set_balance_at(&key_id, &wallet, &100, &balance);
    }

    env.ledger().set_sequence_number(200);
    // Live balances after ledger 100, which must never be used for ledger 100.
    mock.set_key_balance(&key_id, &alice, &999);
    mock.set_key_balance(&key_id, &bob, &0);
    mock.set_key_balance(&key_id, &carol, &500);
    for (wallet, balance) in [
        (alice.clone(), 999u32),
        (bob.clone(), 0u32),
        (carol.clone(), 500u32),
    ] {
        mock.set_balance_at(&key_id, &wallet, &200, &balance);
    }

    // Creator takes snapshot at ledger 100.
    let id1 = client.take_snapshot(&key_id, &key_id, &100);
    assert_eq!(id1, 1);
    let created1: Vec<KeySnapshotCreatedEvent> = get_events(&env, "ksnap_tk");
    assert_eq!(created1.len(), 1);
    assert_eq!(created1.get(0).unwrap().snapshot_id, 1);
    assert_eq!(
        KEY_SNAPSHOT_CREATED_EVENT_NAME,
        Symbol::new(&env, "ksnap_tk")
    );
    let meta1 = client.get_snapshot(&id1);
    assert_eq!(meta1.holder_count, 2);
    assert_eq!(meta1.total_supply_at_snapshot, 100);

    let record1 = client.get_key_snapshot(&id1);
    assert_eq!(record1.snapshot_id, 1);
    assert_eq!(record1.key_id, key_id);
    assert_eq!(record1.ledger_seq, 100);
    assert_eq!(record1.merkle_root, meta1.merkle_root);

    let e100 = [
        (alice.clone(), 30u32),
        (bob.clone(), 70u32),
        (carol.clone(), 0u32),
    ];
    let (w100, b100) = sorted_nonzero(&env, &e100);
    let leaves100 = leaves_of(&env, &w100, &b100);
    assert_eq!(record1.merkle_root, expected_root(&env, &leaves100));

    // Post-ledger balances and post-ledger holders are not in the ledger-100 root.
    for i in 0..2u32 {
        let proof = expected_proof(&env, &leaves100, i);
        assert!(client.verify_balance(&id1, &w100.get(i).unwrap(), &b100.get(i).unwrap(), &proof));
    }
    let w0_proof = expected_proof(&env, &leaves100, 0);
    assert!(!client.verify_balance(&id1, &alice, &999, &w0_proof));
    assert!(!client.verify_balance(&id1, &bob, &70, &w0_proof));
    assert!(!client.verify_balance(&id1, &carol, &500, &Vec::new(&env)));

    // Admin takes snapshot at ledger 200; distinct id and totals.
    let id2 = client.take_snapshot(&key_id, &admin, &200);
    assert_eq!(id2, 2);
    let meta2 = client.get_snapshot(&id2);
    assert_eq!(meta2.holder_count, 2);
    assert_eq!(meta2.total_supply_at_snapshot, 1499);
    let e200 = [(alice.clone(), 999u32), (carol.clone(), 500u32)];
    let (w200, b200) = sorted_nonzero(&env, &e200);
    assert_eq!(
        meta2.merkle_root,
        expected_root(&env, &leaves_of(&env, &w200, &b200))
    );
    assert_ne!(meta1.merkle_root, meta2.merkle_root);

    let id3 = client.take_snapshot(&key_id, &admin, &200);
    assert_eq!(id3, 3);
    let created2: Vec<KeySnapshotCreatedEvent> = get_events(&env, "ksnap_tk");
    assert_eq!(created2.len(), 1);
    assert_eq!(created2.get(0).unwrap().snapshot_id, 3);
}

#[test]
fn test_key_snapshot_verify_balance_accepts_valid_and_rejects_invalid_proofs() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let mut entries = [
        (Address::generate(&env), 5u32),
        (Address::generate(&env), 10u32),
        (Address::generate(&env), 15u32),
        (Address::generate(&env), 20u32),
        (Address::generate(&env), 25u32),
        (Address::generate(&env), 0u32),
    ];
    env.ledger().set_sequence_number(50);
    let (ws, _) = sorted_nonzero(&env, &entries[..5]);
    if entries[0].0 == ws.get(0).unwrap() && entries[1].0 == ws.get(1).unwrap() {
        entries.swap(0, 1);
    }
    setup_holders(&env, &mock, &key_id, &entries);
    for (wallet, balance) in entries.iter() {
        mock.set_balance_at(&key_id, wallet, &50, balance);
    }

    let id = client.take_snapshot(&key_id, &admin, &50);
    let (wallets, balances) = sorted_nonzero(&env, &entries);
    let leaves = leaves_of(&env, &wallets, &balances);
    assert_eq!(wallets.len(), 5);
    assert_eq!(
        client.get_snapshot(&id).merkle_root,
        expected_root(&env, &leaves)
    );

    for i in 0..5u32 {
        let proof = expected_proof(&env, &leaves, i);
        assert!(client.verify_balance(
            &id,
            &wallets.get(i).unwrap(),
            &balances.get(i).unwrap(),
            &proof
        ));
    }

    // Wrong balance, wrong wallet, zero balance, tampered/extra/missing siblings, unknown id.
    let p0 = expected_proof(&env, &leaves, 0);
    assert!(!client.verify_balance(
        &id,
        &wallets.get(0).unwrap(),
        &(balances.get(0).unwrap() + 1),
        &p0
    ));
    assert!(!client.verify_balance(
        &id,
        &wallets.get(1).unwrap(),
        &balances.get(0).unwrap(),
        &p0
    ));
    assert!(!client.verify_balance(&id, &wallets.get(0).unwrap(), &0, &Vec::new(&env)));
    assert!(!client.verify_balance(
        &id,
        &wallets.get(0).unwrap(),
        &balances.get(0).unwrap(),
        &Vec::new(&env)
    ));

    let mut tampered = p0.clone();
    tampered.set(0, BytesN::from_array(&env, &[0x11u8; 32]));
    assert!(!client.verify_balance(
        &id,
        &wallets.get(0).unwrap(),
        &balances.get(0).unwrap(),
        &tampered
    ));

    let mut extended = p0.clone();
    extended.push_back(p0.get(0).unwrap());
    assert!(!client.verify_balance(
        &id,
        &wallets.get(0).unwrap(),
        &balances.get(0).unwrap(),
        &extended
    ));

    assert!(!client.verify_balance(
        &999,
        &wallets.get(0).unwrap(),
        &balances.get(0).unwrap(),
        &p0
    ));

    // 3-leaf carry-up and 1-leaf tree cases.
    for n in [1usize, 3usize] {
        let sub_entries = &entries[..n];
        setup_holders(&env, &mock, &key_id, sub_entries);
        for (w, b) in sub_entries.iter() {
            mock.set_balance_at(&key_id, w, &50, b);
        }
        let sid = client.take_snapshot(&key_id, &admin, &50);
        let (sw, sb) = sorted_nonzero(&env, sub_entries);
        let sleaves = leaves_of(&env, &sw, &sb);
        assert_eq!(
            client.get_snapshot(&sid).merkle_root,
            expected_root(&env, &sleaves)
        );
        for i in 0..(n as u32) {
            let proof = expected_proof(&env, &sleaves, i);
            assert!(client.verify_balance(&sid, &sw.get(i).unwrap(), &sb.get(i).unwrap(), &proof));
            assert!(!client.verify_balance(
                &sid,
                &sw.get(i).unwrap(),
                &(sb.get(i).unwrap() + 1),
                &proof
            ));
        }
    }
}

#[test]
fn test_key_snapshot_auth_and_error_paths() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, _admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    let alice = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(alice.clone(), 10)]);
    mock.set_balance_at(&key_id, &alice, &10, &10);
    env.ledger().set_sequence_number(10);

    let stranger = Address::generate(&env);
    assert_eq!(
        client.try_take_snapshot(&key_id, &stranger, &10),
        Err(Ok(ContractError::Unauthorized))
    );
    assert_eq!(
        client.try_take_snapshot(&key_id, &key_id, &11),
        Err(Ok(ContractError::FutureLedger))
    );
    assert_eq!(
        client.try_get_snapshot(&999),
        Err(Ok(ContractError::SnapshotNotFound))
    );
    assert_eq!(
        client.try_get_key_snapshot(&999),
        Err(Ok(ContractError::SnapshotNotFound))
    );

    // Missing signature is rejected by require_auth.
    env.mock_auths(&[]);
    assert!(client.try_take_snapshot(&key_id, &key_id, &10).is_err());
}

#[test]
fn test_key_snapshot_empty_and_holder_limit() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, mock, admin, _) = setup(&env);

    let key_id = Address::generate(&env);
    env.ledger().set_sequence_number(50);

    // No holders at all -> deterministic empty root, never verifies.
    setup_holders(&env, &mock, &key_id, &[]);
    let empty_id = client.take_snapshot(&key_id, &admin, &50);
    let empty_meta = client.get_snapshot(&empty_id);
    assert_eq!(empty_meta.holder_count, 0);
    assert_eq!(empty_meta.total_supply_at_snapshot, 0);
    assert_eq!(empty_meta.merkle_root, expected_root(&env, &Vec::new(&env)));
    assert!(!client.verify_balance(&empty_id, &Address::generate(&env), &1, &Vec::new(&env)));
    assert!(!client.verify_balance(&empty_id, &Address::generate(&env), &0, &Vec::new(&env)));

    // Holders with zero checkpointed balances are excluded (also empty tree).
    let z1 = Address::generate(&env);
    setup_holders(&env, &mock, &key_id, &[(z1.clone(), 50)]);
    mock.set_key_balance(&key_id, &z1, &50);
    mock.set_balance_at(&key_id, &z1, &50, &0);
    let zero_id = client.take_snapshot(&key_id, &key_id, &50);
    let zero_meta = client.get_snapshot(&zero_id);
    assert_eq!(zero_meta.holder_count, 0);
    assert_eq!(zero_meta.merkle_root, empty_meta.merkle_root);

    // Exactly MAX_SNAPSHOT_HOLDERS succeeds; one more fails cleanly.
    let mut reg_max = Vec::new(&env);
    let mut reg_over = Vec::new(&env);
    for _ in 0..MAX_SNAPSHOT_HOLDERS {
        let w = Address::generate(&env);
        mock.set_balance_at(&key_id, &w, &50, &2);
        reg_max.push_back(w.clone());
        reg_over.push_back(w);
    }
    let extra = Address::generate(&env);
    mock.set_balance_at(&key_id, &extra, &50, &2);
    reg_over.push_back(extra);

    mock.set_holder_registry(&key_id, &reg_max);
    let max_id = client.take_snapshot(&key_id, &admin, &50);
    assert_eq!(
        client.get_snapshot(&max_id).holder_count,
        MAX_SNAPSHOT_HOLDERS
    );
    assert_eq!(
        client.get_snapshot(&max_id).total_supply_at_snapshot,
        2 * MAX_SNAPSHOT_HOLDERS
    );

    mock.set_holder_registry(&key_id, &reg_over);
    assert_eq!(
        client.try_take_snapshot(&key_id, &admin, &50),
        Err(Ok(ContractError::SnapshotHolderLimitExceeded))
    );
}
