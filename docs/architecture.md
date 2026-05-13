# BountyFort Architecture

BountyFort is designed as a trust-minimised escrow system for digital work. It leverages Stellar's Soroban smart contracts to handle fund locking, submission tracking, and automated payouts.

## Escrow Design

The contract acts as a neutral third party. When a bounty is funded:
1. Assets are transferred from the maintainer's account to the contract's own address.
2. The contract tracks the `balance` for each specific bounty ID.
3. Funds are locked until either a submission is approved (payout) or the bounty is cancelled (refund).

## State Transitions

Bounties move through a strict set of states:

- **Open**: The bounty is created but not yet fully funded. Submissions are not allowed.
- **Active**: The bounty is fully funded. Contributors can submit work until the `deadline`.
- **Completed**: A submission has been approved and funds have been paid out. This is a terminal state.
- **Cancelled**: The maintainer has closed the bounty. Any remaining balance is refunded. This is a terminal state.

## Authorisation Model

BountyFort uses Soroban's native `require_auth` pattern:

- **Maintainer**: Can create, fund, and cancel bounties.
- **Reviewer**: Designated at creation. Can approve submissions and trigger payouts.
- **Contributor**: Can submit work references.

The protocol avoids a "god mode" admin. Each bounty's lifecycle is governed by its specific maintainer and reviewer.

## Metadata and Content Hashes

To keep the on-chain footprint small, BountyFort stores 32-byte hashes (`BytesN<32>`) for:
- **Bounty Metadata**: Links to external descriptions, requirements, and assets.
- **Work Submissions**: Links to completed work (e.g., GitHub PRs, IPFS hashes).

## Event Design

BountyFort emits structured events for every state change. These events are designed for easy indexing by off-chain services:

- `created`: `(symbol_short!("created"), maintainer) -> bounty_id`
- `funded`: `(symbol_short!("funded"), bounty_id) -> amount`
- `submit`: `(symbol_short!("submit"), bounty_id, contributor) -> submission_id`
- `approve`: `(symbol_short!("approve"), bounty_id, contributor) -> submission_id`
- `payout`: `(symbol_short!("payout"), bounty_id, contributor) -> amount`
- `cancel`: `(symbol_short!("cancel"), bounty_id) -> ()`
- `refund`: `(symbol_short!("refund"), bounty_id, receiver) -> amount`
