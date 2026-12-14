//! The code every member of the Provenance Lock demo fleet runs. Each release tag changes
//! RELEASE, so every release has its own wasm hash.
#![no_std]
use soroban_sdk::{contract, contractimpl, Env, String};

const RELEASE: &str = "1.30.0";

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// The release this code was built from.
    pub fn version(env: Env) -> String {
        String::from_str(&env, RELEASE)
    }
}
