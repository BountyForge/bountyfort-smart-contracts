use soroban_sdk::{contracttype, Address, Env};
use crate::types::{Bounty, Submission};

#[contracttype]
pub enum DataKey {
    Bounty(u32),
    Submission(u32),
    BountyCount,
    SubmissionCount,
    BountySubmissions(u32), // Vec of submission IDs for a bounty
}

pub fn get_bounty_count(env: &Env) -> u32 {
    env.storage().instance().get(&DataKey::BountyCount).unwrap_or(0)
}

pub fn increment_bounty_count(env: &Env) -> u32 {
    let count = get_bounty_count(env) + 1;
    env.storage().instance().set(&DataKey::BountyCount, &count);
    count
}

pub fn get_submission_count(env: &Env) -> u32 {
    env.storage().instance().get(&DataKey::SubmissionCount).unwrap_or(0)
}

pub fn increment_submission_count(env: &Env) -> u32 {
    let count = get_submission_count(env) + 1;
    env.storage().instance().set(&DataKey::SubmissionCount, &count);
    count
}

pub fn read_bounty(env: &Env, id: u32) -> Option<Bounty> {
    env.storage().persistent().get(&DataKey::Bounty(id))
}

pub fn write_bounty(env: &Env, bounty: &Bounty) {
    env.storage().persistent().set(&DataKey::Bounty(bounty.id), bounty);
}

pub fn read_submission(env: &Env, id: u32) -> Option<Submission> {
    env.storage().persistent().get(&DataKey::Submission(id))
}

pub fn write_submission(env: &Env, submission: &Submission) {
    env.storage().persistent().set(&DataKey::Submission(submission.id), submission);
}

pub fn add_bounty_submission(env: &Env, bounty_id: u32, submission_id: u32) {
    let key = DataKey::BountySubmissions(bounty_id);
    let mut submissions: soroban_sdk::Vec<u32> = env.storage().persistent().get(&key).unwrap_or(soroban_sdk::Vec::new(env));
    submissions.push_back(submission_id);
    env.storage().persistent().set(&key, &submissions);
}

pub fn get_bounty_submissions(env: &Env, bounty_id: u32) -> soroban_sdk::Vec<u32> {
    env.storage().persistent().get(&DataKey::BountySubmissions(bounty_id)).unwrap_or(soroban_sdk::Vec::new(env))
}

pub fn extend_bounty_ttl(env: &Env, bounty_id: u32, threshold: u32, extend_to: u32) {
    env.storage().persistent().extend_ttl(&DataKey::Bounty(bounty_id), threshold, extend_to);
}
