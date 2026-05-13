# Security Policy

## Scope

This security policy applies to the smart contracts located in the `contracts/` directory of the BountyFort repository.

## Reporting a Vulnerability

We take the security of BountyFort seriously. If you find a vulnerability, please report it responsibly by contacting the maintainers directly. Do not open public issues for security vulnerabilities.

## Known Limitations

- The contract relies on the integrity of the provided metadata hashes.
- Reviewers have the power to approve payouts; users should trust the designated reviewer.
- TTL management is implemented to prevent state expiration, but users should monitor long-running bounties.

## Disclaimer

**These contracts have not been audited.** While we strive for high security standards, we recommend an independent review before using these contracts for high-value operations. Use at your own risk.
