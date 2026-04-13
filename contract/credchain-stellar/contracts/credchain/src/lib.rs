#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, Address, Env};

// Storage key type for reputation entries
#[contracttype]
pub enum DataKey {
    Score(Address),
    Initialized(Address),
}

#[contract]
pub struct CredChain;

#[contractimpl]
impl CredChain {
    /// Initialize a user's reputation score to 0.
    /// Prevents re-initialization once set.
    pub fn init_user(env: Env, user: Address) {
        let key = DataKey::Initialized(user.clone());
        if env.storage().persistent().has(&key) {
            panic!("user already initialized");
        }
        env.storage().persistent().set(&DataKey::Score(user.clone()), &0_i128);
        env.storage().persistent().set(&key, &true);

        env.events().publish((symbol_short!("init"), user), ());
    }

    /// Add reputation points to a user (positive action).
    /// Caller must authenticate — only authorized parties can call this.
    pub fn add_score(env: Env, caller: Address, user: Address, value: i128) {
        caller.require_auth();
        assert!(value > 0, "value must be positive");

        let key = DataKey::Score(user.clone());
        let current: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        env.storage().persistent().set(&key, &(current + value));

        env.events().publish((symbol_short!("add"), user), value);
    }

    /// Reduce reputation points from a user (negative action / dispute).
    /// Score is floored at 0 — can't go negative.
    pub fn reduce_score(env: Env, caller: Address, user: Address, value: i128) {
        caller.require_auth();
        assert!(value > 0, "value must be positive");

        let key = DataKey::Score(user.clone());
        let current: i128 = env.storage().persistent().get(&key).unwrap_or(0);
        let new_score = if current >= value { current - value } else { 0 };
        env.storage().persistent().set(&key, &new_score);

        env.events().publish((symbol_short!("reduce"), user), value);
    }

    /// Get the current reputation score for a wallet address.
    pub fn get_score(env: Env, user: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::Score(user))
            .unwrap_or(0)
    }
}
