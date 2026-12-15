//! The code run by the Provenance Lock demo. Two deployments use it:
//! - the 200-member CAP-85 fleet (members have no storage; they only answer version()), and
//! - an ordinary upgradeable contract whose admin is a Provenance Account: upgrade(), set_fee()
//!   and set_admin() all need the admin, exactly like most Soroban contracts written today.
//! Each release tag changes RELEASE, so every release has its own wasm hash.
#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, BytesN, Env, String};

const RELEASE: &str = "99.0.0";

#[contracttype]
enum Key {
    Admin,
    Fee,
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&Key::Admin, &admin);
        env.storage().instance().set(&Key::Fee, &30u32);
    }

    /// The release this code was built from.
    pub fn version(env: Env) -> String {
        String::from_str(&env, RELEASE)
    }

    pub fn admin(env: Env) -> Address {
        env.storage().instance().get(&Key::Admin).unwrap()
    }

    pub fn fee(env: Env) -> u32 {
        env.storage().instance().get(&Key::Fee).unwrap_or(0)
    }

    /// An everyday admin action (allowed by the Provenance Account's policy).
    pub fn set_fee(env: Env, fee: u32) {
        Self::admin(env.clone()).require_auth();
        env.storage().instance().set(&Key::Fee, &fee);
    }

    /// Hands the admin role to someone else (a Provenance Account refuses to sign this).
    pub fn set_admin(env: Env, new_admin: Address) {
        Self::admin(env.clone()).require_auth();
        env.storage().instance().set(&Key::Admin, &new_admin);
    }

    /// Sends every balance to `to` (the kind of change a compromised laptop would ship).
    pub fn withdraw_all(env: Env, to: Address) -> Address {
        let _ = env;
        to
    }

    /// Replaces this contract's code. The admin signs; nothing else is checked here.
    pub fn upgrade(env: Env, new_wasm_hash: BytesN<32>) {
        Self::admin(env.clone()).require_auth();
        env.deployer().update_current_contract_wasm(new_wasm_hash);
    }
}
