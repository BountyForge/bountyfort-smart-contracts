# BountyFort Smart Contracts

[![Stellar](https://img.shields.io/badge/Stellar-Soroban-blue.svg)](https://stellar.org/soroban)
[![Rust](https://img.shields.io/badge/Language-Rust-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

BountyFort is a decentralized bounty escrow protocol engineered for the Stellar network. It provides a trust-minimized framework for project maintainers to fund bounties, contributors to submit verified work, and reviewers to authorize on-chain payouts via Soroban smart contracts.

---

## 🚀 Core Capabilities

- **Secure Asset Escrow**: Automated locking of Stellar Asset Contract (SAC) tokens until performance conditions are met.
- **Atomic Payouts**: Guaranteed single-transaction distribution of rewards to approved contributors.
- **Transparent Workflow**: Immutable tracking of bounty states: `Open` → `Active` → `Completed` | `Cancelled`.
- **Role-Based Access Control**: Granular permissioning for Maintainers, Reviewers, and Contributors using native Soroban authentication.
- **Refund Logic**: Built-in protection for maintainers to recover funds from expired or cancelled initiatives.
- **Event-Driven Architecture**: Structured on-chain events for seamless indexing and frontend synchronization.

## 📂 Repository Structure

```text
bountyfort-smart-contracts/
├── contracts/
│   └── bountyfort/      # Primary logic, storage, and event definitions
├── docs/                # Architectural specs and API documentation
├── scripts/             # Automated build and testing toolchain
└── tests/               # High-coverage unit and integration tests
```

## 🛠️ Technical Setup

### Prerequisites

- **Rust Toolchain**: `rustup` with `wasm32-unknown-unknown` target.
- **Soroban CLI**: For deployment and contract invocation.

### Development Workflow

1. **Build Artifacts**:
   ```bash
   ./scripts/build.sh
   ```
2. **Execute Test Suite**:
   ```bash
   ./scripts/test.sh
   ```

## 💻 CLI Integration Example

### 1. Bounty Creation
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

### 2. Funding Escrow
```bash
soroban contract invoke --id <CONTRACT_ID> --source maintainer --network testnet -- \
  fund_bounty --bounty_id 1
```

## 🛡️ Security & Disclosures

BountyFort prioritizes security through idiomatic Rust patterns and strict state machine transitions.

- **Status**: Open Source / Community Review.
- **Audit**: This codebase has **not** undergone a formal third-party audit.
- **Guidance**: Users are advised to perform independent security reviews before committing significant capital.
- **Policy**: See [SECURITY.md](SECURITY.md) for disclosure protocols.

## 📄 License

This project is licensed under the **MIT License**. See [LICENSE](LICENSE) for the full text.

---
*Built with ❤️ for the Stellar Ecosystem.*
