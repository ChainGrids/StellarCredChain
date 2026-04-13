#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn test_init_and_get_score() {
    let env = Env::default();
    let contract_id = env.register(CredChain, ());
    let client = CredChainClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    client.init_user(&user);

    assert_eq!(client.get_score(&user), 0);
}

#[test]
fn test_add_score() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(CredChain, ());
    let client = CredChainClient::new(&env, &contract_id);

    let caller = Address::generate(&env);
    let user = Address::generate(&env);

    client.init_user(&user);
    client.add_score(&caller, &user, &10);
    client.add_score(&caller, &user, &5);

    assert_eq!(client.get_score(&user), 15);
}

#[test]
fn test_reduce_score() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(CredChain, ());
    let client = CredChainClient::new(&env, &contract_id);

    let caller = Address::generate(&env);
    let user = Address::generate(&env);

    client.init_user(&user);
    client.add_score(&caller, &user, &20);
    client.reduce_score(&caller, &user, &5);

    assert_eq!(client.get_score(&user), 15);
}

#[test]
fn test_score_floors_at_zero() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(CredChain, ());
    let client = CredChainClient::new(&env, &contract_id);

    let caller = Address::generate(&env);
    let user = Address::generate(&env);

    client.init_user(&user);
    client.add_score(&caller, &user, &5);
    client.reduce_score(&caller, &user, &100); // way more than score

    assert_eq!(client.get_score(&user), 0); // floors at 0, not negative
}

#[test]
#[should_panic(expected = "user already initialized")]
fn test_double_init_panics() {
    let env = Env::default();
    let contract_id = env.register(CredChain, ());
    let client = CredChainClient::new(&env, &contract_id);

    let user = Address::generate(&env);
    client.init_user(&user);
    client.init_user(&user); // should panic
}
