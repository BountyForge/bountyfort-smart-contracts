# BountyFort Smart Contracts

BountyFort is a decentralised bounty escrow protocol built on Stellar using Soroban smart contracts. It enables project maintainers to create funded bounties, contributors to submit work, and reviewers to approve payouts through transparent, on-chain rules.

## Features

- **Bounty Creation**: Maintainers can define bounties with metadata, deadlines, and reward amounts.
- **Escrow Funding**: Secure locking of Stellar assets (SAC tokens) until bounty completion.
- **Submission Management**: Multiple contributors can submit work references (hashes) for review.
- **Authorised Payouts**: Payouts are triggered by designated reviewers or maintainers.
- **Cancellation & Refunds**: Support for cancelling inactive or expired bounties with fund recovery.
- **Granular Access Control**: Built-in Soroban authentication for all sensitive operations.

## Project Structure

```text
bountyfort-smart-contracts/
├── contracts/
│   └── bountyfort/      # Main BountyFort contract
├── docs/                # Detailed documentation
├── scripts/             # Build and test scripts
└── tests/               # Integration tests (if applicable)
```

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Soroban CLI](https://soroban.stellar.org/docs/getting-started/setup#install-the-soroban-cli)
- Target `wasm32-unknown-unknown`

### Build

To compile the contracts:

```bash
./scripts/build.sh
```

### Test

To run the unit tests:

```bash
./scripts/test.sh
```

## Usage Example (CLI)

1. **Deploy the contract**:
   ```bash
   soroban contract deploy --wasm target/wasm32-unknown-unknown/release/bountyfort.wasm --source admin --network testnet
   ```

2. **Create a bounty**:
   ```bash
   soroban contract invoke --id <CONTRACT_ID> --source maintainer --network testnet -- \
     create_bounty \
     --maintainer <MAINTAINER_ADDR> \
     --metadata_hash <HASH> \
     --asset <TOKEN_ADDR> \
     --amount 1000000000 \
     --deadline 1735689600 \
     --reviewer <REVIEWER_ADDR>
   ```

3. **Fund the bounty**:
   ```bash
   soroban contract invoke --id <CONTRACT_ID> --source maintainer --network testnet -- \
     fund_bounty --bounty_id 1
   ```

## Security

Please refer to [SECURITY.md](SECURITY.md) for security disclosures and reporting. This project is open-source and provided "as is". Users are encouraged to perform their own review before using these contracts with significant funds.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
