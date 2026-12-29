use crate::contract_test_env::{register_creator_keys, register_test_creator, test_env_with_auths};
use creator_keys::CreatorKeysContractClient;
use soroban_sdk::{
    testutils::{Address as _, Ledger as _},
    Address, Env,
};
use std::{
    any::Any,
    panic::{catch_unwind, AssertUnwindSafe},
};

const TEST_TIMESTAMP: u64 = 1_700_000_000;

#[derive(Clone, Debug)]
struct ResourceRecord {
    step: String,
    score: u64,
    read_entries: u32,
    write_entries: u32,
    read_bytes: u32,
    write_bytes: u32,
}

pub struct ScenarioRun {
    seed: u64,
    state: u64,
    resources: Vec<ResourceRecord>,
}

impl ScenarioRun {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            state: if seed == 0 { 1 } else { seed },
            resources: Vec::new(),
        }
    }

    pub fn range(&mut self, minimum: u64, maximum: u64) -> u64 {
        assert!(minimum <= maximum);
        minimum + self.next_u64() % (maximum - minimum + 1)
    }

    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for index in (1..values.len()).rev() {
            let swap = (self.next_u64() as usize) % (index + 1);
            values.swap(index, swap);
        }
    }

    pub fn step<T>(
        &mut self,
        env: &Env,
        name: &str,
        operation: impl FnOnce() -> T,
        check_invariants: impl FnOnce(),
    ) -> T {
        env.cost_estimate().budget().reset_unlimited();
        let result = catch_unwind(AssertUnwindSafe(|| {
            let value = operation();
            let resources = env.cost_estimate().resources();
            let score = (u64::from(resources.read_entries) + u64::from(resources.write_entries))
                .saturating_mul(1_024)
                .saturating_add(u64::from(resources.read_bytes))
                .saturating_add(u64::from(resources.write_bytes));
            let record = ResourceRecord {
                step: name.to_owned(),
                score,
                read_entries: resources.read_entries,
                write_entries: resources.write_entries,
                read_bytes: resources.read_bytes,
                write_bytes: resources.write_bytes,
            };
            check_invariants();
            (value, record)
        }));

        let (value, record) = match result {
            Ok(value) => value,
            Err(payload) => panic!(
                "scenario seed=0x{:016x} failed at step '{}': {}",
                self.seed,
                name,
                panic_message(payload.as_ref())
            ),
        };

        println!(
            "scenario seed=0x{:016x} step='{}' resources={:?}",
            self.seed, name, record
        );
        self.resources.push(record);
        value
    }

    pub fn report(&mut self) {
        self.resources
            .sort_by_key(|record| std::cmp::Reverse(record.score));
        println!("scenario seed=0x{:016x} most expensive steps:", self.seed);
        for record in self.resources.iter().take(3) {
            println!(
                "  step='{}' score={} entries={}/{} bytes={}/{}",
                record.step,
                record.score,
                record.read_entries,
                record.write_entries,
                record.read_bytes,
                record.write_bytes
            );
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut value = self.state;
        value ^= value << 13;
        value ^= value >> 7;
        value ^= value << 17;
        self.state = value;
        value
    }
}

pub fn scenario_env(seed: u64) -> (Env, ScenarioRun) {
    let env = test_env_with_auths();
    env.ledger().set_timestamp(TEST_TIMESTAMP);
    (env, ScenarioRun::new(seed))
}

pub fn setup_creator(
    env: &Env,
    client: &CreatorKeysContractClient<'_>,
    handle: &str,
    key_price: i128,
) -> (Address, Address) {
    let admin = Address::generate(env);
    client.set_protocol_admin(&admin, &admin);
    client.set_key_price(&admin, &key_price);
    client.set_fee_config(&admin, &9_000, &1_000);
    let creator = register_test_creator(env, client, handle);
    (admin, creator)
}

pub fn new_creator_client(env: &Env) -> CreatorKeysContractClient<'_> {
    register_creator_keys(env).0
}

pub fn assert_core_invariants(
    client: &CreatorKeysContractClient<'_>,
    creator: &Address,
    holders: &[Address],
) {
    let holder_supply: u32 = holders
        .iter()
        .map(|holder| client.get_key_balance(creator, holder))
        .sum();
    assert_eq!(
        client.get_total_key_supply(creator),
        holder_supply,
        "total supply must equal the sum of holder balances"
    );
    assert!(
        client.get_treasury_balance() >= 0,
        "treasury cannot be insolvent"
    );
    assert!(
        client.get_creator_fee_balance(creator) >= 0,
        "creator fee balance cannot be insolvent"
    );
}

fn panic_message(payload: &dyn Any) -> &str {
    if let Some(message) = payload.downcast_ref::<&str>() {
        message
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message
    } else {
        "non-string panic payload"
    }
}
