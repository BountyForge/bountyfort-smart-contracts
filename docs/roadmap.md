# Roadmap

The following features and improvements are planned for future releases of BountyFort.

## Short-term Improvements

- **Milestone-based Payouts**: Support for partial payouts based on project milestones rather than a single lump sum.
- **Multiple Reviewers**: Support for a multi-sig or quorum-based review process.
- **Enhanced TTL Handling**: Automated TTL extension logic integrated with contract calls.

## Ecosystem Integration

- **Event Indexing**: Examples of using Mercury or other indexers to track BountyFort events for frontends.
- **Frontend SDK**: A TypeScript SDK to simplify interaction with the BountyFort contracts.
- **CLI Tooling**: Dedicated CLI for maintainers to manage bounties.

## Security & Robustness

- **Dispute Resolution Module**: An optional module allowing for third-party arbitration in case of disagreements.
- **Property-based Testing**: Implementing `proptest` to verify state machine transitions under a wide range of inputs.
- **Formal Lifecycle Spec**: A TLA+ or similar specification of the bounty state machine.
