#![no_std]

use soroban_sdk::{contract, contractimpl, Env};

#[contract]
pub struct CounterContract;

#[contractimpl]
impl CounterContract {

    // Increment counter
    pub fn increment(env: Env) -> u32 {
        let mut count: u32 = match env.storage().instance().get(&"count") {
            Some(v) => v,
            None => 0,
        };

        count += 1;

        env.storage().instance().set(&"count", &count);

        count
    }

    // Get current value
    pub fn get(env: Env) -> u32 {
        match env.storage().instance().get(&"count") {
            Some(v) => v,
            None => 0,
        }
    }
}