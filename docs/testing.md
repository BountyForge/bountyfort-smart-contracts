# Testing Guide

BountyFort uses the standard Soroban Rust SDK testing framework.

## Running Tests

To run all unit tests:

```bash
cargo test --package bountyfort
```

Or use the provided script:

```bash
./scripts/test.sh
```

## Test Scenarios

The test suite in `contracts/bountyfort/src/test.rs` covers:

1. **Happy Path**: Full lifecycle from creation -> funding -> submission -> approval -> payout.
2. **Cancellation**: Funding followed by cancellation and verification of the refund.
3. **Expiration**: Ensuring submissions fail after the bounty deadline.
4. **Authorisation**: (Planned/Partial) Verification that only authorised addresses can perform sensitive actions.
5. **Token Integration**: Uses the `StellarAssetContract` mock to simulate real token transfers.

## Mocking Tokens

Tests use `env.register_stellar_asset_contract(admin)` to create a mock token that behaves like a real SAC (Stellar Asset Contract). This allows testing `transfer` and `balance` logic accurately.
