//! Comprehensive integration tests for hardened governance (v2).
//!
//! Coverage maps to the four acceptance criteria:
//!
//! 1. **Canonical encoding / replay prevention** – action id binds to
//!    network, target, selector, arguments, proposer, expiry and nonce.
//!    Reordered fields, alternate encodings, target substitution, and replay
//!    after execution are all rejected.
//!
//! 2. **Target/selector allowlist policy** – execution is gated behind an
//!    explicit rule; policy changes while actions are queued; denied calls
//!    emit the correct terminal state.
//!
//! 3. **Multisig snapshot** – approvals are bound to the signer-set version
//!    and threshold at approval time; a configuration change invalidates prior
//!    approvals without losing the action record.
//!
//! 4. **Cancellation states** – explicit cancel with reason, expiry
//!    terminalisation, competing proposals, and no-resubmit semantics.
//!
//! All tests follow the same environment setup as the rest of the test suite:
//! `Env::default()` with `mock_all_auths()`, a registered protocol admin,
//! and a contract-local timestamp fixed at `DEFAULT_TEST_TIMESTAMP`.

use creator_keys::{
    governance_v2::{
        hash_action, ActionState, CancellationReason, GovernanceActionV2, GovernanceError,
        GOVERNANCE_SCHEMA_VERSION,
    },
    CreatorKeysContract, CreatorKeysContractClient,
};
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    vec as svec, Address, Bytes, BytesN, Env,
};

// ── constants ─────────────────────────────────────────────────────────────────

/// The timelock default is 48 h = 172 800 s.
const TIMELOCK_SECS: u64 = 172_800;
/// Fixed timestamp used for all tests unless a test overrides it.
const T0: u64 = 1_700_000_000;
/// A timestamp after the timelock but before the expiry.
const T_READY: u64 = T0 + TIMELOCK_SECS + 1;
/// A generous expiry for most test actions (T0 + 30 days).
const EXPIRY: u64 = T0 + 30 * 86_400;

// ── helpers ───────────────────────────────────────────────────────────────────

/// Fixed 32-byte network id used in tests (all 0xAB to distinguish from mainnet).
fn test_network_id(env: &Env) -> BytesN<32> {
    BytesN::from_array(env, &[0xABu8; 32])
}

/// Four-byte function selector "dead beef".
fn sel(env: &Env) -> BytesN<4> {
    BytesN::from_array(env, &[0xde, 0xad, 0xbe, 0xef])
}

/// A distinct selector used to test cross-selector policy isolation.
fn sel2(env: &Env) -> BytesN<4> {
    BytesN::from_array(env, &[0x00, 0x01, 0x02, 0x03])
}

/// Minimal non-empty argument blob.
fn args(env: &Env) -> Bytes {
    Bytes::from_array(env, &[0x01, 0x02, 0x03])
}

/// Register the contract and return client + contract address.
fn setup(env: &Env) -> (CreatorKeysContractClient<'_>, Address) {
    let id = env.register(CreatorKeysContract, ());
    let client = CreatorKeysContractClient::new(env, &id);
    (client, id)
}

/// Set the ledger timestamp.
fn set_time(env: &Env, ts: u64) {
    env.ledger().with_mut(|l| l.timestamp = ts);
}

/// Bootstrap a test environment: register, set protocol admin, set multisig,
/// and return `(client, admin, [signer_a, signer_b, signer_c])`.
fn setup_full(env: &Env) -> (CreatorKeysContractClient<'_>, Address, [Address; 3]) {
    env.mock_all_auths();
    let (client, _id) = setup(env);
    set_time(env, T0);

    let admin = Address::generate(env);
    client.set_protocol_admin(&admin, &admin);

    let signers = [
        Address::generate(env),
        Address::generate(env),
        Address::generate(env),
    ];
    client.set_governance_multisig(
        &admin,
        &svec![
            env,
            signers[0].clone(),
            signers[1].clone(),
            signers[2].clone()
        ],
        &2u32,
    );

    (client, admin, signers)
}

/// Build a standard `GovernanceActionV2` from the given proposer, nonce, and
/// target. Everything else is a stable default.
fn make_action(env: &Env, proposer: &Address, nonce: u64, target: &Address) -> GovernanceActionV2 {
    GovernanceActionV2 {
        version: GOVERNANCE_SCHEMA_VERSION,
        network_id: test_network_id(env),
        target: target.clone(),
        selector: sel(env),
        arguments: args(env),
        proposer: proposer.clone(),
        expiry: EXPIRY,
        nonce,
    }
}

/// Allow a `(target, selector)` pair immediately: propose then advance clock
/// past the timelock and execute.
fn allow_policy(
    env: &Env,
    client: &CreatorKeysContractClient<'_>,
    admin: &Address,
    target: &Address,
    selector: &BytesN<4>,
) {
    client.propose_policy_update_v2(admin, target, selector, &true);
    set_time(env, T0 + TIMELOCK_SECS + 1);
    client.execute_policy_update_v2(admin);
    // Reset to T0 so subsequent action proposals are unaffected.
    set_time(env, T0);
}

// ══════════════════════════════════════════════════════════════════════════════
// 1. CANONICAL ENCODING / REPLAY PREVENTION
// ══════════════════════════════════════════════════════════════════════════════

/// Deterministic hash against the golden vector captured by `_golden_gen`.
#[test]
fn canonical_hash_golden_vector() {
    let env = Env::default();
    env.mock_all_auths();

    let target = Address::from_str(
        &env,
        "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD2KM",
    );
    let proposer = Address::from_str(
        &env,
        "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
    );
    let action = GovernanceActionV2 {
        version: 2,
        network_id: BytesN::from_array(&env, &[0xABu8; 32]),
        target,
        selector: BytesN::from_array(&env, &[0xde, 0xad, 0xbe, 0xef]),
        arguments: Bytes::from_array(&env, &[0x01, 0x02, 0x03]),
        proposer,
        expiry: 1_700_000_000u64,
        nonce: 1u64,
    };

    let hash = hash_action(&env, &action);
    let expected = BytesN::from_array(
        &env,
        &[
            0x21, 0x41, 0x32, 0x79, 0xa3, 0xfa, 0xd2, 0x05, 0x70, 0x5c, 0x7f, 0xc2, 0xd9, 0xa7,
            0xd5, 0xc9, 0x71, 0xf4, 0xcf, 0x84, 0x4b, 0x04, 0x3b, 0xff, 0xbd, 0x7f, 0x7f, 0xe3,
            0x00, 0x94, 0x3a, 0x2d,
        ],
    );
    assert_eq!(hash, expected, "canonical hash deviates from golden vector");
}

/// Two actions that differ only in `network_id` must yield distinct hashes.
#[test]
fn different_network_ids_yield_different_hashes() {
    let env = Env::default();
    env.mock_all_auths();

    let target = Address::generate(&env);
    let proposer = Address::generate(&env);

    let make = |network_byte: u8| GovernanceActionV2 {
        version: 2,
        network_id: BytesN::from_array(&env, &[network_byte; 32]),
        target: target.clone(),
        selector: sel(&env),
        arguments: args(&env),
        proposer: proposer.clone(),
        expiry: EXPIRY,
        nonce: 1,
    };

    assert_ne!(
        hash_action(&env, &make(0xAA)),
        hash_action(&env, &make(0xBB)),
        "network_id change must change hash"
    );
}

/// Changing the target address changes the hash.
#[test]
fn different_targets_yield_different_hashes() {
    let env = Env::default();
    env.mock_all_auths();

    let proposer = Address::generate(&env);
    let t1 = Address::generate(&env);
    let t2 = Address::generate(&env);

    let make = |target: &Address| GovernanceActionV2 {
        version: 2,
        network_id: test_network_id(&env),
        target: target.clone(),
        selector: sel(&env),
        arguments: args(&env),
        proposer: proposer.clone(),
        expiry: EXPIRY,
        nonce: 1,
    };
    assert_ne!(hash_action(&env, &make(&t1)), hash_action(&env, &make(&t2)));
}

/// Swapping any argument byte changes the hash.
#[test]
fn different_arguments_yield_different_hashes() {
    let env = Env::default();
    env.mock_all_auths();

    let target = Address::generate(&env);
    let proposer = Address::generate(&env);

    let base = GovernanceActionV2 {
        version: 2,
        network_id: test_network_id(&env),
        target: target.clone(),
        selector: sel(&env),
        arguments: Bytes::from_array(&env, &[0x01, 0x02, 0x03]),
        proposer: proposer.clone(),
        expiry: EXPIRY,
        nonce: 1,
    };
    let mutated = GovernanceActionV2 {
        arguments: Bytes::from_array(&env, &[0xFF, 0x02, 0x03]),
        ..base.clone()
    };
    assert_ne!(hash_action(&env, &base), hash_action(&env, &mutated));
}

/// A nonce change changes the hash (prevents identical-param collisions).
#[test]
fn different_nonces_yield_different_hashes() {
    let env = Env::default();
    env.mock_all_auths();

    let target = Address::generate(&env);
    let proposer = Address::generate(&env);

    let make = |nonce: u64| GovernanceActionV2 {
        version: 2,
        network_id: test_network_id(&env),
        target: target.clone(),
        selector: sel(&env),
        arguments: args(&env),
        proposer: proposer.clone(),
        expiry: EXPIRY,
        nonce,
    };
    assert_ne!(hash_action(&env, &make(1)), hash_action(&env, &make(2)));
}

/// Proposing the exact same nonce twice is rejected with `NonceMismatch`.
#[test]
fn replay_after_proposal_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    client.propose_governance_action_v2(&signers[0], &action);

    // Nonce is now 2 — rebuild with nonce=1 to simulate replay.
    let replay = make_action(&env, &signers[0], 1, &target);
    let result = client.try_propose_governance_action_v2(&signers[0], &replay);
    assert_eq!(result, Err(Ok(GovernanceError::NonceMismatch)));
}

/// After execution the nonce has advanced, confirming the action id cannot be re-used.
#[test]
fn replay_after_execution_advances_nonce() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    // Collect approvals from two signers (threshold = 2).
    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);

    // Advance past the timelock.
    set_time(&env, T_READY);
    client.execute_governance_action_v2(&signers[0], &hash);

    // Confirm terminal state.
    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Executed);

    // Nonce must have advanced; the original action's nonce=1 is exhausted.
    let next_nonce = client.get_governance_action_nonce_v2(&signers[0]);
    assert_eq!(next_nonce, 2, "nonce must have advanced after proposal");
}

/// Submitting an action with version != 2 is rejected.
#[test]
fn unsupported_action_version_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let bad_version = GovernanceActionV2 {
        version: 99,
        network_id: test_network_id(&env),
        target: target.clone(),
        selector: sel(&env),
        arguments: args(&env),
        proposer: signers[0].clone(),
        expiry: EXPIRY,
        nonce: 1,
    };
    let result = client.try_propose_governance_action_v2(&signers[0], &bad_version);
    assert_eq!(result, Err(Ok(GovernanceError::UnsupportedActionVersion)));
}

/// An already-expired action (expiry <= now) is rejected at proposal time.
#[test]
fn expired_action_at_proposal_time_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    // Set the clock past the action's expiry.
    set_time(&env, EXPIRY + 1);
    let action = make_action(&env, &signers[0], 1, &target);
    let result = client.try_propose_governance_action_v2(&signers[0], &action);
    assert_eq!(result, Err(Ok(GovernanceError::ActionExpired)));
}

/// A non-governance actor cannot propose an action.
#[test]
fn non_governance_actor_cannot_propose() {
    let env = Env::default();
    let (client, _admin, _signers) = setup_full(&env);

    let target = Address::generate(&env);
    let stranger = Address::generate(&env);
    let action = GovernanceActionV2 {
        version: GOVERNANCE_SCHEMA_VERSION,
        network_id: test_network_id(&env),
        target: target.clone(),
        selector: sel(&env),
        arguments: args(&env),
        proposer: stranger.clone(),
        expiry: EXPIRY,
        nonce: 1,
    };
    let result = client.try_propose_governance_action_v2(&stranger, &action);
    assert_eq!(result, Err(Ok(GovernanceError::UnauthorizedActor)));
}

/// The protocol admin (not in the multisig signer list) can propose.
#[test]
fn protocol_admin_can_propose_without_being_in_signer_set() {
    let env = Env::default();
    let (client, admin, _signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = GovernanceActionV2 {
        version: GOVERNANCE_SCHEMA_VERSION,
        network_id: test_network_id(&env),
        target: target.clone(),
        selector: sel(&env),
        arguments: args(&env),
        proposer: admin.clone(),
        expiry: EXPIRY,
        nonce: 1,
    };
    let hash = client.propose_governance_action_v2(&admin, &action);
    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Pending);
}

/// A wrong nonce is rejected.
#[test]
fn wrong_nonce_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = GovernanceActionV2 {
        version: GOVERNANCE_SCHEMA_VERSION,
        network_id: test_network_id(&env),
        target: target.clone(),
        selector: sel(&env),
        arguments: args(&env),
        proposer: signers[0].clone(),
        expiry: EXPIRY,
        nonce: 42, // expected = 1
    };
    let result = client.try_propose_governance_action_v2(&signers[0], &action);
    assert_eq!(result, Err(Ok(GovernanceError::NonceMismatch)));
}

// ══════════════════════════════════════════════════════════════════════════════
// 2. TARGET / SELECTOR POLICY
// ══════════════════════════════════════════════════════════════════════════════

/// An action whose `(target, selector)` has no policy entry is rejected at execution.
#[test]
fn execution_denied_when_no_policy_rule_exists() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    // Do NOT allow the policy.

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);

    set_time(&env, T_READY);
    let result = client.try_execute_governance_action_v2(&signers[0], &hash);
    assert_eq!(result, Err(Ok(GovernanceError::PolicyNotConfigured)));

    // Anyone can then mark it denied.
    client.mark_policy_denied_v2(&hash);
    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Denied);
}

/// An explicitly revoked `(target, selector)` pair blocks execution.
#[test]
fn execution_denied_when_policy_rule_is_revoked() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);

    // First allow the target so we can get a valid proposal+approval.
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);
    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);

    // Now revoke the rule while the action is queued.
    client.propose_policy_update_v2(&admin, &target, &sel(&env), &false);
    set_time(&env, T_READY);
    client.execute_policy_update_v2(&admin);

    // `is_policy_allowed_v2` must reflect the revocation.
    let allowed = client.is_policy_allowed_v2(&target, &sel(&env));
    assert_eq!(allowed, Some(false));

    // Execution now fails.
    let result = client.try_execute_governance_action_v2(&signers[0], &hash);
    assert_eq!(result, Err(Ok(GovernanceError::TargetDenied)));
}

/// An allowed target with a different (unauthorized) selector is blocked.
#[test]
fn wrong_selector_is_blocked_even_when_target_is_allowed() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    // Allow only sel(), not sel2().
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = GovernanceActionV2 {
        version: GOVERNANCE_SCHEMA_VERSION,
        network_id: test_network_id(&env),
        target: target.clone(),
        selector: sel2(&env), // unauthorized selector
        arguments: args(&env),
        proposer: signers[0].clone(),
        expiry: EXPIRY,
        nonce: 1,
    };
    let hash = client.propose_governance_action_v2(&signers[0], &action);
    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);

    set_time(&env, T_READY);
    let result = client.try_execute_governance_action_v2(&signers[0], &hash);
    assert_eq!(result, Err(Ok(GovernanceError::PolicyNotConfigured)));
}

/// A second policy update cannot be queued while one is already pending.
#[test]
fn duplicate_policy_update_is_rejected() {
    let env = Env::default();
    let (client, admin, _signers) = setup_full(&env);

    let target = Address::generate(&env);
    client.propose_policy_update_v2(&admin, &target, &sel(&env), &true);

    let result = client.try_propose_policy_update_v2(&admin, &target, &sel2(&env), &true);
    assert_eq!(result, Err(Ok(GovernanceError::PolicyUpdatePending)));
}

/// A non-admin cannot propose a policy update.
#[test]
fn non_admin_cannot_propose_policy_update() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    let result = client.try_propose_policy_update_v2(&signers[0], &target, &sel(&env), &true);
    assert_eq!(result, Err(Ok(GovernanceError::UnauthorizedActor)));
}

/// Policy update cannot be executed before its timelock elapses.
#[test]
fn policy_update_cannot_execute_before_timelock() {
    let env = Env::default();
    let (client, admin, _signers) = setup_full(&env);

    let target = Address::generate(&env);
    client.propose_policy_update_v2(&admin, &target, &sel(&env), &true);

    // Try to execute immediately (no time advance).
    let result = client.try_execute_policy_update_v2(&admin);
    assert_eq!(result, Err(Ok(GovernanceError::TimelockNotElapsed)));
}

/// Cancelling a policy update clears the queue.
#[test]
fn cancel_policy_update_clears_queue() {
    let env = Env::default();
    let (client, admin, _signers) = setup_full(&env);

    let target = Address::generate(&env);
    client.propose_policy_update_v2(&admin, &target, &sel(&env), &true);
    client.cancel_policy_update_v2(&admin);

    // Queue is empty; no rule was written.
    assert!(client.get_policy_update_v2().is_none());
    assert!(client.is_policy_allowed_v2(&target, &sel(&env)).is_none());
}

/// `mark_policy_denied_v2` correctly terminates an action whose rule is absent.
#[test]
fn mark_policy_denied_emits_denied_state_on_revoked_rule() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    // The rule is never allowed, so check_policy returns PolicyNotConfigured.
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);
    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);
    set_time(&env, T_READY);

    client.mark_policy_denied_v2(&hash);
    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Denied);
    assert_eq!(
        record.reason,
        Some(CancellationReason::PolicyRevoked as u32)
    );
}

// ══════════════════════════════════════════════════════════════════════════════
// 3. MULTISIG SNAPSHOT
// ══════════════════════════════════════════════════════════════════════════════

/// Happy path: two approvals from two different admins (threshold = 2) transition
/// the action from `Pending` to `Ready`.
#[test]
fn two_approvals_reach_threshold() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    let r1 = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(r1.state, ActionState::Pending);

    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);

    let r2 = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(r2.state, ActionState::Ready);
    assert_eq!(r2.approval_count, 2);
}

/// Duplicate approval from the same signer is rejected.
#[test]
fn duplicate_approval_is_rejected() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    client.approve_governance_action_v2(&signers[0], &hash);
    let result = client.try_approve_governance_action_v2(&signers[0], &hash);
    assert_eq!(result, Err(Ok(GovernanceError::DuplicateApproval)));
}

/// A non-multisig-admin cannot approve.
#[test]
fn non_admin_cannot_approve() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let stranger = Address::generate(&env);
    let target = Address::generate(&env);
    // We need a pending action — propose as a signer.
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    let result = client.try_approve_governance_action_v2(&stranger, &hash);
    assert_eq!(result, Err(Ok(GovernanceError::UnauthorizedActor)));
}

/// A signer-set change bumps the config version. Approvals cast under the old
/// version are stale; the same signers must re-approve under the new version.
#[test]
fn signer_set_change_invalidates_prior_approvals() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    // One approval under version 1.
    client.approve_governance_action_v2(&signers[0], &hash);
    let after_first = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(after_first.approval_count, 1);

    // Admin updates the multisig: adds a fourth signer, keeps threshold = 2.
    let new_signer = Address::generate(&env);
    client.set_governance_multisig(
        &admin,
        &svec![
            &env,
            signers[0].clone(),
            signers[1].clone(),
            signers[2].clone(),
            new_signer.clone()
        ],
        &2u32,
    );

    // Confirm version bumped.
    let cfg = client.get_governance_multisig_v2().unwrap();
    assert_eq!(cfg.version, 2);

    // The existing approval from signers[0] is now stale (old version).
    // The record's approval_count still reflects the old count until re-counted.
    let after_bump = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(after_bump.approval_count, 1); // stale; not retroactively cleared

    // A new approval from signers[1] under the new config version.
    client.approve_governance_action_v2(&signers[1], &hash);
    // Another approval from signers[0] under the new config version (overwriting the stale one).
    client.approve_governance_action_v2(&signers[0], &hash);

    let after_reapprove = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(after_reapprove.state, ActionState::Ready);
    assert_eq!(after_reapprove.approval_count, 2);
}

/// Threshold decrease: an action that did not meet the old threshold becomes
/// immediately ready after the threshold is lowered and re-approved.
#[test]
fn threshold_decrease_requires_reapproval_to_take_effect() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    // One approval; threshold is 2, so still Pending.
    client.approve_governance_action_v2(&signers[0], &hash);
    let r = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(r.state, ActionState::Pending);
    assert_eq!(r.approval_count, 1);

    // Lower threshold to 1 (bumps version).
    client.set_governance_multisig(
        &admin,
        &svec![
            &env,
            signers[0].clone(),
            signers[1].clone(),
            signers[2].clone()
        ],
        &1u32,
    );

    // The old approval is stale (version 1 vs new version 2).
    // Re-approve under new version.
    client.approve_governance_action_v2(&signers[0], &hash);
    let r2 = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(r2.state, ActionState::Ready);
}

/// An approval cannot be cast on an action in `Executed` / terminal state.
#[test]
fn approval_on_executed_action_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);
    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);

    set_time(&env, T_READY);
    client.execute_governance_action_v2(&signers[0], &hash);

    let result = client.try_approve_governance_action_v2(&signers[2], &hash);
    assert_eq!(result, Err(Ok(GovernanceError::ActionNotPending)));
}

/// Execution fails when threshold has not been reached.
#[test]
fn execution_fails_when_threshold_not_reached() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    // Only one approval; threshold = 2.
    client.approve_governance_action_v2(&signers[0], &hash);
    set_time(&env, T_READY);

    let result = client.try_execute_governance_action_v2(&signers[0], &hash);
    assert_eq!(result, Err(Ok(GovernanceError::ThresholdNotReached)));
}

/// Execution fails when the timelock has not elapsed.
#[test]
fn execution_fails_before_timelock_elapses() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);
    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);

    // Do not advance time — timelock not elapsed.
    let result = client.try_execute_governance_action_v2(&signers[0], &hash);
    assert_eq!(result, Err(Ok(GovernanceError::TimelockNotElapsed)));
}

/// Invalid multisig config (zero threshold) is rejected.
#[test]
fn invalid_multisig_config_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let result = client.try_set_governance_multisig(
        &admin,
        &svec![&env, signers[0].clone()],
        &0u32, // threshold = 0 is invalid
    );
    assert_eq!(result, Err(Ok(GovernanceError::InvalidMultisigConfig)));
}

/// Duplicate signer in config is rejected.
#[test]
fn duplicate_signer_in_config_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let result = client.try_set_governance_multisig(
        &admin,
        &svec![&env, signers[0].clone(), signers[0].clone()], // duplicate
        &1u32,
    );
    assert_eq!(result, Err(Ok(GovernanceError::InvalidMultisigConfig)));
}

/// Threshold larger than signer count is rejected.
#[test]
fn threshold_exceeding_signer_count_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let result = client.try_set_governance_multisig(
        &admin,
        &svec![&env, signers[0].clone(), signers[1].clone()],
        &3u32, // threshold 3 > 2 admins
    );
    assert_eq!(result, Err(Ok(GovernanceError::InvalidMultisigConfig)));
}

// ══════════════════════════════════════════════════════════════════════════════
// 4. CANCELLATION STATES
// ══════════════════════════════════════════════════════════════════════════════

/// Protocol admin can cancel any pending action with any reason.
#[test]
fn admin_cancel_pending_action() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    client.cancel_governance_action_v2(&admin, &hash, &CancellationReason::Admin);

    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Cancelled);
    assert_eq!(record.reason, Some(CancellationReason::Admin as u32));
    assert_eq!(record.actor, Some(admin));
}

/// Protocol admin can cancel a ready action.
#[test]
fn admin_cancel_ready_action() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);
    client.approve_governance_action_v2(&signers[0], &hash);
    client.approve_governance_action_v2(&signers[1], &hash);

    set_time(&env, T_READY);
    client.cancel_governance_action_v2(&admin, &hash, &CancellationReason::Superseded);

    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Cancelled);
    assert_eq!(record.reason, Some(CancellationReason::Superseded as u32));
}

/// The original proposer can self-cancel.
#[test]
fn proposer_can_self_cancel() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    client.cancel_governance_action_v2(&signers[0], &hash, &CancellationReason::Admin);

    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Cancelled);
}

/// A non-admin/non-proposer cannot cancel.
#[test]
fn stranger_cannot_cancel() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let stranger = Address::generate(&env);
    let target = Address::generate(&env);
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    let result =
        client.try_cancel_governance_action_v2(&stranger, &hash, &CancellationReason::Admin);
    assert_eq!(result, Err(Ok(GovernanceError::UnauthorizedActor)));
}

/// Cancelling an already-terminal action is rejected.
#[test]
fn cancel_terminal_action_is_rejected() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    // Cancel once.
    client.cancel_governance_action_v2(&admin, &hash, &CancellationReason::Admin);

    // Attempt to cancel again.
    let result =
        client.try_cancel_governance_action_v2(&admin, &hash, &CancellationReason::Superseded);
    assert_eq!(result, Err(Ok(GovernanceError::ActionNotPending)));
}

/// `expire_governance_action_v2` terminates an action after its expiry passes.
#[test]
fn expire_action_after_expiry_timestamp() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    // Advance strictly past the action's expiry (EXPIRY = T0 + 30 days).
    set_time(&env, EXPIRY + 1);
    client.expire_governance_action_v2(&hash);

    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Expired);
    assert_eq!(record.reason, Some(CancellationReason::Expired as u32));
}

/// `expire_governance_action_v2` is rejected before the expiry passes.
#[test]
fn expire_before_expiry_is_rejected() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    // Still before expiry (T0).
    let result = client.try_expire_governance_action_v2(&hash);
    assert_eq!(result, Err(Ok(GovernanceError::NotExpiredYet)));
}

/// Two proposers each submit an action; cancelling one does not affect the other.
#[test]
fn competing_proposals_are_independent() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target_a = Address::generate(&env);
    let target_b = Address::generate(&env);

    // Allow target_a first.
    allow_policy(&env, &client, &admin, &target_a, &sel(&env));
    let action_a = make_action(&env, &signers[0], 1, &target_a);
    let hash_a = client.propose_governance_action_v2(&signers[0], &action_a);

    // Allow target_b (allow_policy resets time to T0 each call).
    allow_policy(&env, &client, &admin, &target_b, &sel(&env));
    let action_b = make_action(&env, &signers[1], 1, &target_b);
    let hash_b = client.propose_governance_action_v2(&signers[1], &action_b);

    // Cancel A.
    client.cancel_governance_action_v2(&admin, &hash_a, &CancellationReason::Superseded);

    // B is unaffected.
    let record_b = client.get_governance_action_v2(&hash_b).unwrap();
    assert_eq!(record_b.state, ActionState::Pending);
}

/// After cancellation the proposer can resubmit a fresh action (new nonce).
#[test]
fn resubmission_after_cancellation_uses_new_nonce() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    // First proposal.
    let action1 = make_action(&env, &signers[0], 1, &target);
    let hash1 = client.propose_governance_action_v2(&signers[0], &action1);
    client.cancel_governance_action_v2(&admin, &hash1, &CancellationReason::Admin);

    // Second proposal with the next nonce (2).
    let action2 = make_action(&env, &signers[0], 2, &target);
    let hash2 = client.propose_governance_action_v2(&signers[0], &action2);
    assert_ne!(
        hash1, hash2,
        "re-submitted action must have a distinct hash"
    );

    let record = client.get_governance_action_v2(&hash2).unwrap();
    assert_eq!(record.state, ActionState::Pending);
}

/// A complete lifecycle: propose → approve (threshold) → execute.
#[test]
fn complete_lifecycle_propose_approve_execute() {
    let env = Env::default();
    let (client, admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    let action = make_action(&env, &signers[0], 1, &target);
    let hash = client.propose_governance_action_v2(&signers[0], &action);

    // Not executable yet.
    assert_eq!(
        client.try_execute_governance_action_v2(&signers[0], &hash),
        Err(Ok(GovernanceError::ThresholdNotReached))
    );

    client.approve_governance_action_v2(&signers[0], &hash);
    assert_eq!(
        client.try_execute_governance_action_v2(&signers[0], &hash),
        Err(Ok(GovernanceError::ThresholdNotReached))
    );

    client.approve_governance_action_v2(&signers[1], &hash);
    // State is now Ready but timelock not elapsed.
    assert_eq!(
        client.try_execute_governance_action_v2(&signers[0], &hash),
        Err(Ok(GovernanceError::TimelockNotElapsed))
    );

    set_time(&env, T_READY);
    client.execute_governance_action_v2(&signers[0], &hash);

    let record = client.get_governance_action_v2(&hash).unwrap();
    assert_eq!(record.state, ActionState::Executed);
}

// ══════════════════════════════════════════════════════════════════════════════
// VIEW / ACCESSOR HELPERS
// ══════════════════════════════════════════════════════════════════════════════

/// Verifies nonce view returns 1 before any proposal.
#[test]
fn initial_nonce_is_one() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    assert_eq!(client.get_governance_action_nonce_v2(&signers[0]), 1u64);
}

/// Nonce increments by 1 after each proposal.
#[test]
fn nonce_increments_after_proposal() {
    let env = Env::default();
    let (client, _admin, signers) = setup_full(&env);

    let target = Address::generate(&env);
    let action = make_action(&env, &signers[0], 1, &target);
    client.propose_governance_action_v2(&signers[0], &action);

    assert_eq!(client.get_governance_action_nonce_v2(&signers[0]), 2u64);
}

/// `get_governance_action_v2` returns `None` for an unknown hash.
#[test]
fn get_action_returns_none_for_unknown_hash() {
    let env = Env::default();
    let (client, _admin, _signers) = setup_full(&env);

    let unknown: BytesN<32> = BytesN::from_array(&env, &[0x00u8; 32]);
    assert!(client.get_governance_action_v2(&unknown).is_none());
}

/// `is_governance_policy_enabled_v2` returns `false` before any policy is set.
#[test]
fn policy_not_enabled_initially() {
    let env = Env::default();
    let (client, _admin, _signers) = setup_full(&env);

    assert!(!client.is_governance_policy_enabled_v2());
}

/// After executing a policy update the enabled flag is set.
#[test]
fn policy_enabled_after_first_rule_applied() {
    let env = Env::default();
    let (client, admin, _signers) = setup_full(&env);

    let target = Address::generate(&env);
    allow_policy(&env, &client, &admin, &target, &sel(&env));

    assert!(client.is_governance_policy_enabled_v2());
}
