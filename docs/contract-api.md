# Contract API

The BountyFort contract exposes the following public functions.

## `create_bounty`

Initialises a new bounty.

- **Parameters**:
  - `maintainer: Address`: The account responsible for the bounty.
  - `metadata_hash: BytesN<32>`: Hash of the bounty description.
  - `asset: Address`: The SAC token address for the reward.
  - `amount: i128`: The reward amount.
  - `deadline: u64`: Ledger timestamp after which submissions are closed.
  - `reviewer: Address`: The account authorised to approve work.
  - `category: Option<String>`: Optional tag for filtering.
- **Returns**: `u32` (Bounty ID).
- **Events**: Emits `created`.

## `fund_bounty`

Transfers the reward amount from the maintainer to the contract escrow.

- **Parameters**:
  - `maintainer: Address`: Must match the bounty maintainer.
  - `bounty_id: u32`: The ID of the bounty to fund.
- **Events**: Emits `funded`.

## `submit_work`

Allows a contributor to submit a work reference.

- **Parameters**:
  - `contributor: Address`: The account submitting the work.
  - `bounty_id: u32`: The ID of the active bounty.
  - `work_hash: BytesN<32>`: Hash of the submitted work.
- **Returns**: `u32` (Submission ID).
- **Events**: Emits `submit`.

## `approve_and_payout`

Approves a submission and immediately pays out the reward.

- **Parameters**:
  - `reviewer: Address`: Must match the bounty reviewer or maintainer.
  - `bounty_id: u32`: The ID of the bounty.
  - `submission_id: u32`: The ID of the submission to approve.
- **Events**: Emits `approve` and `payout`.

## `cancel_bounty`

Cancels a bounty and refunds any escrowed funds.

- **Parameters**:
  - `maintainer: Address`: Must match the bounty maintainer.
  - `bounty_id: u32`: The ID of the bounty to cancel.
- **Events**: Emits `cancel` and `refund` (if funded).

## `get_bounty`

Fetches the current state of a bounty.

- **Parameters**: `bounty_id: u32`
- **Returns**: `Option<Bounty>` struct.

## `get_submission`

Fetches the details of a specific submission.

- **Parameters**: `submission_id: u32`
- **Returns**: `Option<Submission>` struct.
