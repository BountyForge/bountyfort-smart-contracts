#![no_std]
use soroban_sdk::{contract, contractimpl, Address, BytesN, Env, String, token};

mod types;
mod errors;
mod storage;
mod events;

#[cfg(test)]
mod test;

use crate::types::{Bounty, BountyStatus, Submission, SubmissionStatus};
use crate::errors::BountyError;
use crate::storage::*;

#[contract]
pub struct BountyFortContract;

#[contractimpl]
impl BountyFortContract {
    /// Creates a new bounty.
    pub fn create_bounty(
        env: Env,
        maintainer: Address,
        metadata_hash: BytesN<32>,
        asset: Address,
        amount: i128,
        deadline: u64,
        reviewer: Address,
        category: Option<String>,
    ) -> Result<u32, BountyError> {
        maintainer.require_auth();

        if amount <= 0 {
            return Err(BountyError::InsufficientFunding);
        }

        let bounty_id = increment_bounty_count(&env);
        let bounty = Bounty {
            id: bounty_id,
            maintainer: maintainer.clone(),
            reviewer,
            asset,
            amount,
            balance: 0,
            deadline,
            metadata_hash,
            category,
            status: BountyStatus::Open,
            created_at: env.ledger().timestamp(),
        };

        write_bounty(&env, &bounty);
        events::bounty_created(&env, bounty_id, maintainer, amount);

        Ok(bounty_id)
    }

    /// Funds a bounty by transferring assets from the maintainer to the contract.
    pub fn fund_bounty(env: Env, maintainer: Address, bounty_id: u32) -> Result<(), BountyError> {
        maintainer.require_auth();

        let mut bounty = read_bounty(&env, bounty_id).ok_or(BountyError::BountyNotFound)?;

        if bounty.status != BountyStatus::Open {
            return Err(BountyError::InvalidState);
        }

        if bounty.balance >= bounty.amount {
            return Err(BountyError::AlreadyFunded);
        }

        let client = token::Client::new(&env, &bounty.asset);
        client.transfer(&maintainer, &env.current_contract_address(), &bounty.amount);

        bounty.balance = bounty.amount;
        bounty.status = BountyStatus::Active;
        write_bounty(&env, &bounty);

        events::bounty_funded(&env, bounty_id, bounty.amount);

        Ok(())
    }

    /// Contributor submits work for a bounty.
    pub fn submit_work(
        env: Env,
        contributor: Address,
        bounty_id: u32,
        work_hash: BytesN<32>,
    ) -> Result<u32, BountyError> {
        contributor.require_auth();

        let bounty = read_bounty(&env, bounty_id).ok_or(BountyError::BountyNotFound)?;

        if bounty.status != BountyStatus::Active {
            return Err(BountyError::InvalidState);
        }

        if env.ledger().timestamp() > bounty.deadline {
            return Err(BountyError::BountyExpired);
        }

        let submission_id = increment_submission_count(&env);
        let submission = Submission {
            id: submission_id,
            bounty_id,
            contributor: contributor.clone(),
            work_hash,
            timestamp: env.ledger().timestamp(),
            status: SubmissionStatus::Pending,
        };

        write_submission(&env, &submission);
        add_bounty_submission(&env, bounty_id, submission_id);

        events::work_submitted(&env, bounty_id, submission_id, contributor);

        Ok(submission_id)
    }

    /// Reviewer approves a submission and triggers payout.
    pub fn approve_and_payout(
        env: Env,
        reviewer: Address,
        bounty_id: u32,
        submission_id: u32,
    ) -> Result<(), BountyError> {
        reviewer.require_auth();

        let mut bounty = read_bounty(&env, bounty_id).ok_or(BountyError::BountyNotFound)?;
        let mut submission = read_submission(&env, submission_id).ok_or(BountyError::SubmissionNotFound)?;

        if reviewer != bounty.reviewer && reviewer != bounty.maintainer {
            return Err(BountyError::Unauthorized);
        }

        if bounty.status != BountyStatus::Active {
            return Err(BountyError::InvalidState);
        }

        if submission.bounty_id != bounty_id {
            return Err(BountyError::InvalidSubmission);
        }

        if submission.status != SubmissionStatus::Pending {
            return Err(BountyError::InvalidState);
        }

        // Payout
        let client = token::Client::new(&env, &bounty.asset);
        client.transfer(&env.current_contract_address(), &submission.contributor, &bounty.amount);

        submission.status = SubmissionStatus::Approved;
        bounty.status = BountyStatus::Completed;
        bounty.balance = 0;

        write_submission(&env, &submission);
        write_bounty(&env, &bounty);

        events::submission_approved(&env, bounty_id, submission_id, submission.contributor.clone());
        events::payout_completed(&env, bounty_id, submission.contributor, bounty.amount);

        Ok(())
    }

    /// Maintainer cancels a bounty and receives a refund if funded.
    pub fn cancel_bounty(env: Env, maintainer: Address, bounty_id: u32) -> Result<(), BountyError> {
        maintainer.require_auth();

        let mut bounty = read_bounty(&env, bounty_id).ok_or(BountyError::BountyNotFound)?;

        if maintainer != bounty.maintainer {
            return Err(BountyError::Unauthorized);
        }

        if bounty.status == BountyStatus::Completed || bounty.status == BountyStatus::Cancelled {
            return Err(BountyError::InvalidState);
        }

        // Refund if funded
        if bounty.balance > 0 {
            let client = token::Client::new(&env, &bounty.asset);
            client.transfer(&env.current_contract_address(), &maintainer, &bounty.balance);
            
            events::refund_issued(&env, bounty_id, maintainer.clone(), bounty.balance);
            bounty.balance = 0;
        }

        bounty.status = BountyStatus::Cancelled;
        write_bounty(&env, &bounty);

        events::bounty_cancelled(&env, bounty_id);

        Ok(())
    }

    /// Extends the TTL of a bounty record.
    pub fn extend_bounty_ttl(env: Env, bounty_id: u32) -> Result<(), BountyError> {
        let _ = read_bounty(&env, bounty_id).ok_or(BountyError::BountyNotFound)?;
        
        // Extend TTL: threshold 1 day (17280 ledgers), extend to 30 days (518400 ledgers)
        // Assuming ~5s per ledger
        extend_bounty_ttl(&env, bounty_id, 17280, 518400);
        
        Ok(())
    }

    /// Get bounty details.
    pub fn get_bounty(env: Env, bounty_id: u32) -> Option<Bounty> {
        read_bounty(&env, bounty_id)
    }

    /// Get submission details.
    pub fn get_submission(env: Env, submission_id: u32) -> Option<Submission> {
        read_submission(&env, submission_id)
    }

    /// Get all submission IDs for a bounty.
    pub fn get_bounty_submissions(env: Env, bounty_id: u32) -> soroban_sdk::Vec<u32> {
        get_bounty_submissions(&env, bounty_id)
    }
}
