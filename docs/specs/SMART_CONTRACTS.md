# Smart contracts

## Proposed execution model

Transactions declare the program, inputs, and requested state access. Explore deterministic execution with explicit authorization, bounded compute and storage, and atomic state changes. Candidate applications include swaps, escrow, and application payments using [native application assets](ASSETS.md).

Native validation governs NC and WC accounting, validator eligibility, and each application's asset issuance policy. Native asset creation is available without a custom deployed program. Dynamic and fixed-supply assets follow their launch policies.

Applications can remain functional off-chain. On-chain actions require explicit authorization. Explore revocable operational keys for bots and services, with independent owner-controlled rotation that preserves application and asset identity.

## Open decisions

Choose the execution environment, transaction and program formats, access controls, resource metering and fees, failure semantics, deployment and upgrade rules, and application key rotation and recovery semantics before implementation.
