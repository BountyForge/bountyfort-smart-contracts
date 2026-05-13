use soroban_sdk::{contracttype, Address, BytesN, String};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BountyStatus {
    Open = 0,      // Created, potentially funded
    Active = 1,    // Fully funded and ready for submissions
    Completed = 2, // Payout done
    Cancelled = 3, // Cancelled by maintainer
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SubmissionStatus {
    Pending = 0,
    Approved = 1,
    Rejected = 2,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Bounty {
    pub id: u32,
    pub maintainer: Address,
    pub reviewer: Address,
    pub asset: Address,
    pub amount: i128,
    pub balance: i128,
    pub deadline: u64,
    pub metadata_hash: BytesN<32>,
    pub category: Option<String>,
    pub status: BountyStatus,
    pub created_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Submission {
    pub id: u32,
    pub bounty_id: u32,
    pub contributor: Address,
    pub work_hash: BytesN<32>,
    pub timestamp: u64,
    pub status: SubmissionStatus,
}
