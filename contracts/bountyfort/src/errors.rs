use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum BountyError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    BountyNotFound = 4,
    InvalidState = 5,
    InsufficientFunding = 6,
    BountyExpired = 7,
    BountyNotExpired = 8,
    DuplicatePayout = 9,
    InvalidSubmission = 10,
    TransferFailed = 11,
    AlreadyFunded = 12,
    NotFunded = 13,
    SubmissionNotFound = 14,
}
