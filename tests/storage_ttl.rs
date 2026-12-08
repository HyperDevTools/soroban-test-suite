use soroban_sdk::{contract, contractimpl, symbol_short, testutils::storage::Temporary as _, Env};
use soroban_test_suite::prelude::TimeController;

#[contract]
struct Cache;

#[contractimpl]
impl Cache {
    pub fn write(env: Env, value: u32) {
        env.storage()
            .temporary()
            .set(&symbol_short!("cache"), &value);
    }

    pub fn read(env: Env) -> Option<u32> {
        env.storage().temporary().get(&symbol_short!("cache"))
    }
}

#[test]
fn reaches_the_last_live_ledger_of_a_temporary_entry() {
    let env = Env::default();
    let contract_id = env.register_contract(None, Cache);
    let client = CacheClient::new(&env, &contract_id);
    client.write(&42);

    let ttl = || {
        env.as_contract(&contract_id, || {
            env.storage().temporary().get_ttl(&symbol_short!("cache"))
        })
    };
    let remaining = ttl();
    assert!(remaining > 0);

    let time = TimeController::new(&env);
    let timestamp = time.now();
    time.advance_ledgers(remaining, 0);

    assert_eq!(time.now(), timestamp);
    assert_eq!(ttl(), 0);
    assert_eq!(client.read(), Some(42));

    time.next_ledger();
    assert_eq!(client.read(), None);
}
