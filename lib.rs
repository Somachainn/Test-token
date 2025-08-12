#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Env};

#[contract]
pub struct MyToken;

#[contractimpl]
impl MyToken {
    pub fn initialize(env: Env, admin: Address, name: String, symbol: String, decimals: u32) {
        soroban_sdk::token::Client::initialize(&env, &admin, &name, &symbol, decimals);
    }
}
