#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, String};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Accumulator(String),
    Revoked(String, String),
}

#[contract]
pub struct RevocationRegistryContract;

#[contractimpl]
impl RevocationRegistryContract {
    pub fn update_accumulator(env: Env, registry_id: String, accumulator_root: String) {
        env.storage()
            .persistent()
            .set(&DataKey::Accumulator(registry_id), &accumulator_root);
    }

    pub fn revoke_credential(env: Env, registry_id: String, credential_id: String) {
        env.storage()
            .persistent()
            .set(&DataKey::Revoked(registry_id, credential_id), &true);
    }

    pub fn verify_membership(env: Env, registry_id: String, credential_id: String) -> bool {
        let revoked = env
            .storage()
            .persistent()
            .get(&DataKey::Revoked(registry_id.clone(), credential_id))
            .unwrap_or(false);
        let has_accumulator: bool = env
            .storage()
            .persistent()
            .has(&DataKey::Accumulator(registry_id));
        has_accumulator && !revoked
    }
}
