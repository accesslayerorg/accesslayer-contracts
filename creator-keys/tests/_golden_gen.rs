//! Temporary generator: run with `cargo test gen -- --nocapture` to print the
//! canonical-encoding golden vectors. The printed values are verified by the
//! permanent tests in `test_governance_v2_hardening.rs`.

use creator_keys::governance_v2::{canonical_encode, hash_action, GovernanceActionV2};
use soroban_sdk::{Bytes, BytesN, Env};

#[test]
fn gen() {
    let env = Env::default();
    let target = soroban_sdk::Address::from_str(
        &env,
        "CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAD2KM",
    );
    let proposer = soroban_sdk::Address::from_str(
        &env,
        "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF",
    );
    let action = GovernanceActionV2 {
        version: 2,
        network_id: BytesN::from_array(&env, &[0xABu8; 32]),
        target: target.clone(),
        selector: BytesN::from_array(&env, &[0xde, 0xad, 0xbe, 0xef]),
        arguments: Bytes::from_array(&env, &[0x01, 0x02, 0x03]),
        proposer: proposer.clone(),
        expiry: 1_700_000_000u64,
        nonce: 1u64,
    };
    let preimage = canonical_encode(&env, &action);
    let hash = hash_action(&env, &action);
    println!("PREIMAGE_HEX={}", hex_encode(&preimage));
    println!("HASH_HEX={}", hex_encode(&Bytes::from(hash)));
    println!("TARGET={:?}", target);
    println!("PROPOSER={:?}", proposer);
}

fn hex_encode(b: &Bytes) -> String {
    let mut s = String::new();
    for i in 0..b.len() {
        s.push_str(&format!("{:02x}", b.get(i).unwrap()));
    }
    s
}
