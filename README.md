# NullCat

[Project website](https://nullcat.org)

NullCat is a planned independent blockchain written in Rust. Its native token is NullCat (NC). The `nullcat` repository covers blockchain infrastructure and is in initial development. The project aims to support a decentralized economy where open-source developers can earn compensation.

[LegacyBound.dev](https://legacybound.dev) is the planned Git forge for verifiable repository ownership, authorization and rewards. NullCat Wallet is the planned non-custodial, multi-chain wallet. Each is a separate project. LegacyBound will become the canonical source host, with GitHub retained as an independent public mirror and complete Git history preserved. Ordinary collaboration requires no cryptocurrency payment. Eligible participants can earn account-bound WetCat (WC), while voluntary NC staking is independent. Forge Bounties (`make-money`) is unrelated.

- [Whitepaper, draft v0.5.1](WHITEPAPER.md)
- [Development plan and verification](DEVELOPMENT.md)
- [Architectural decision log](docs/DECISIONS.md)
- [Open questions and dependencies](docs/OPEN_QUESTIONS.md)
- [Contributor rules](AGENTS.md)
- [Proposed license for legal review](LICENSE.draft.md)

The approved architecture uses a 50 million NC genesis mint, deterministic issuance and burns, and no fixed global NC or WC supply cap. Rotating, stake-weighted validator committees provide Tendermint-style BFT finality, with passive staking and verifiable storage as independent roles. Native pruning and authenticated finalized snapshots support low-resource nodes.

Native application assets launch in tiers of 100,000 whole units per 0.00015 NC, up to 1 billion at genesis. The transaction fee is separate. Dynamic supply is the default, with a fixed-supply option at creation. Smart contracts are a proposed execution layer for swaps, escrow and payments.

## Specifications

| Domain | Specifications |
| --- | --- |
| Economics | [Monetary protocol](docs/specs/MONETARY_PROTOCOL.md), [Rewards](docs/specs/REWARDS.md), [WetCat](docs/specs/WETCAT.md), [Fees](docs/specs/FEES.md), [Simulation](docs/specs/SIMULATION.md) |
| Chain | [Consensus](docs/specs/CONSENSUS.md), [Networking](docs/specs/NETWORKING.md), [Ledger](docs/specs/LEDGER.md), [Storage](docs/specs/STORAGE.md), [Genesis](docs/specs/GENESIS.md) |
| Applications | [Native assets](docs/specs/ASSETS.md), [Smart contracts](docs/specs/SMART_CONTRACTS.md), [Repositories](docs/specs/REPOSITORIES.md), [Identity](docs/specs/IDENTITY.md), [Wallet](docs/specs/WALLET.md) |
| Cross-cutting | [Security](docs/specs/SECURITY.md), [Cryptography](docs/specs/CRYPTOGRAPHY.md), [Governance](docs/specs/GOVERNANCE.md), [Market integration](docs/specs/MARKET_INTEGRATION.md) |

Whitepaper v0.5.1 is the architectural reference. Mathematical models and tunable coefficients are provisional for simulation. Engineering selections are benchmark candidates. The [simulation matrix](docs/specs/SIMULATION.md#primary-adoption-matrix) defines nine baselines at seven checkpoints. Open questions record implementation choices awaiting approval.

## Licensing

[BSD-3-Clause](LICENSE) is the active license. [NCOSL](LICENSE.draft.md) is a proposed permissive license derived from BSD-3-Clause that remains inactive pending professional legal review. The project intends to transition only after legal review, explicit adoption and authorization from the relevant rights holders. NCOSL is intended as the ecosystem default. Hosted repository owners choose their own licenses.

Contributor copyright stays with its holders unless separately transferred. Contributions are accepted under BSD-3-Clause. Keep authorship and third-party provenance with each contribution. Before relicensing, obtain and retain explicit written authorization from the relevant rights holders for the final license text and covered contributions, or through a separately reviewed contributor agreement that covers the change. A contribution or sign-off alone does not grant relicensing authorization. If clearance is unavailable, keep the affected material under its existing terms where legally permissible, replace it or omit it from the relicensed release. Existing BSD-3-Clause releases retain their terms.

## Research simulator

The independent Rust simulator supports a native comparative dashboard and headless scenario runs. From `simulator/`, run `cargo run --release -- gui` for the dashboard, or `cargo run --release --no-default-features -- run --days 30 --seeds 42 --out smoke-report` for a short headless run across all nine scenarios. See the [simulator guide](docs/SIMULATOR.md) for prerequisites, validation, full-duration runs and export formats.
