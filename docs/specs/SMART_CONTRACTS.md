# Smart contracts

## Proposed execution model

Transactions declare the program, inputs, and accounts with read or write access. Execution must stay within that access across nested calls. Access declarations grant visibility or writability within the runtime. Asset transfers also require explicit authority verified by the native ledger. Execution must be deterministic with bounded compute and storage and atomic state changes. Candidate applications include swaps, escrow, and application payments using [native application assets](ASSETS.md).

Native validation governs NC and WC accounting, validator eligibility, and each application's asset issuance policy. Native asset creation is available without a custom deployed program. Dynamic and fixed-supply assets follow their launch policies.

Applications can remain functional off-chain. On-chain actions require explicit authorization. Explore revocable operational keys for bots and services, with independent owner-controlled rotation that preserves application and asset identity.

## Escrow integration

A release transaction declares the escrow state, vault, and recipient accounts and includes the required signatures. The program checks the release conditions and requests a native transfer under the escrow's vault authority. The ledger verifies the authority and applies the asset's transfer rules. Commit the escrow update and transfer together on success. Fee treatment on failure remains open.

## Open decisions

Choose the execution environment, transaction and program formats, access controls, resource metering and fees, failure semantics, deployment and upgrade rules, and application key rotation and recovery semantics before implementation.
