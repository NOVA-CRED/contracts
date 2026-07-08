#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, String};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Access(String, String),
}

#[contract]
pub struct AuthorizationContract;

#[contractimpl]
impl AuthorizationContract {
    pub fn grant_access(env: Env, application_id: String, subject_reference: String) {
        env.storage()
            .persistent()
            .set(&DataKey::Access(application_id, subject_reference), &true);
    }

    pub fn authorize(env: Env, application_id: String, subject_reference: String) -> bool {
        env.storage()
            .persistent()
            .get(&DataKey::Access(application_id, subject_reference))
            .unwrap_or(false)
    }

    pub fn verify_presentation(_env: Env, _application_id: String, _presentation_digest: String) -> bool {
        false
    }
}
