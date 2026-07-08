#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, String};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Issuer(String),
    Schema(String),
}

#[contract]
pub struct CredentialRegistryContract;

#[contractimpl]
impl CredentialRegistryContract {
    pub fn register_issuer(env: Env, issuer_id: String, metadata: String) {
        env.storage().persistent().set(&DataKey::Issuer(issuer_id), &metadata);
    }

    pub fn register_schema(env: Env, schema_id: String, metadata: String) {
        env.storage().persistent().set(&DataKey::Schema(schema_id), &metadata);
    }

    pub fn get_issuer(env: Env, issuer_id: String) -> Option<String> {
        env.storage().persistent().get(&DataKey::Issuer(issuer_id))
    }

    pub fn get_schema(env: Env, schema_id: String) -> Option<String> {
        env.storage().persistent().get(&DataKey::Schema(schema_id))
    }
}
