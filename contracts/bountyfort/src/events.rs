use soroban_sdk::{symbol_short, Address, Env, Symbol};

pub fn bounty_created(env: &Env, bounty_id: u32, maintainer: Address, amount: i128) {
    let topics = (symbol_short!("created"), maintainer);
    env.events().publish(topics, bounty_id);
}

pub fn bounty_funded(env: &Env, bounty_id: u32, amount: i128) {
    let topics = (symbol_short!("funded"), bounty_id);
    env.events().publish(topics, amount);
}

pub fn work_submitted(env: &Env, bounty_id: u32, submission_id: u32, contributor: Address) {
    let topics = (symbol_short!("submit"), bounty_id, contributor);
    env.events().publish(topics, submission_id);
}

pub fn submission_approved(env: &Env, bounty_id: u32, submission_id: u32, contributor: Address) {
    let topics = (symbol_short!("approve"), bounty_id, contributor);
    env.events().publish(topics, submission_id);
}

pub fn payout_completed(env: &Env, bounty_id: u32, contributor: Address, amount: i128) {
    let topics = (symbol_short!("payout"), bounty_id, contributor);
    env.events().publish(topics, amount);
}

pub fn bounty_cancelled(env: &Env, bounty_id: u32) {
    let topics = (symbol_short!("cancel"), bounty_id);
    env.events().publish(topics, ());
}

pub fn refund_issued(env: &Env, bounty_id: u32, receiver: Address, amount: i128) {
    let topics = (symbol_short!("refund"), bounty_id, receiver);
    env.events().publish(topics, amount);
}
