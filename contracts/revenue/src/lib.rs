//! Revenue Sharing Contract
//!
//! Distributes project revenue proportionally to token holders / contributors.

#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, token, Address, Env, Map, Symbol, Vec,
};

// ── Storage Keys ──────────────────────────────────────────────────────────────

const SHARES: Symbol = symbol_short!("SHARES");
const TOTAL: Symbol = symbol_short!("TOTAL");
const CLAIMED: Symbol = symbol_short!("CLAIMED");
const TOKEN: Symbol = symbol_short!("TOKEN");
const ADMIN: Symbol = symbol_short!("ADMIN");

// ── Data Types ────────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone)]
pub struct ShareHolder {
    pub address: Address,
    pub shares: u64, // basis points out of total_shares
}

// ── Contract ──────────────────────────────────────────────────────────────────

#[contract]
pub struct RevenueContract;

#[contractimpl]
impl RevenueContract {
    /// Initialize the revenue contract with token and shareholders.
    pub fn initialize(
        env: Env,
        admin: Address,
        token: Address,
        shareholders: Vec<ShareHolder>,
    ) {
        admin.require_auth();

        let total: u64 = shareholders.iter().map(|s| s.shares).sum();
        assert!(total > 0, "Total shares must be > 0");

        let mut shares_map: Map<Address, u64> = Map::new(&env);
        for sh in shareholders.iter() {
            shares_map.set(sh.address.clone(), sh.shares);
        }

        env.storage().persistent().set(&ADMIN, &admin);
        env.storage().persistent().set(&TOKEN, &token);
        env.storage().persistent().set(&SHARES, &shares_map);
        env.storage().persistent().set(&TOTAL, &total);
    }

    /// Deposit revenue into the contract for distribution.
    pub fn deposit_revenue(env: Env, depositor: Address, amount: i128) {
        depositor.require_auth();
        assert!(amount > 0, "Amount must be positive");

        let token: Address = env.storage().persistent().get(&TOKEN).expect("Not initialized");
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&depositor, &env.current_contract_address(), &amount);
    }

    /// Claim proportional revenue for a shareholder.
    pub fn claim(env: Env, claimant: Address) -> i128 {
        claimant.require_auth();

        let token: Address = env.storage().persistent().get(&TOKEN).expect("Not initialized");
        let shares_map: Map<Address, u64> = env
            .storage()
            .persistent()
            .get(&SHARES)
            .expect("Not initialized");
        let total_shares: u64 = env.storage().persistent().get(&TOTAL).expect("Not initialized");

        let claimant_shares = shares_map.get(claimant.clone()).expect("Not a shareholder");

        let token_client = token::Client::new(&env, &token);
        let contract_balance = token_client.balance(&env.current_contract_address());

        // Calculate claimable amount proportionally
        let claimable = (contract_balance * claimant_shares as i128) / total_shares as i128;
        assert!(claimable > 0, "Nothing to claim");

        token_client.transfer(&env.current_contract_address(), &claimant, &claimable);

        claimable
    }

    /// Get a shareholder's share percentage (basis points).
    pub fn get_shares(env: Env, address: Address) -> u64 {
        let shares_map: Map<Address, u64> = env
            .storage()
            .persistent()
            .get(&SHARES)
            .unwrap_or(Map::new(&env));
        shares_map.get(address).unwrap_or(0)
    }

    /// Get total shares registered.
    pub fn get_total_shares(env: Env) -> u64 {
        env.storage().persistent().get(&TOTAL).unwrap_or(0)
    }
}
