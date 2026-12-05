# Architectural decision log

Permanent record of established project constraints. Append subsequent approvals with rationale, affected specifications and superseded entries. Proposed mechanisms appear in the specifications and are tracked in [open questions](OPEN_QUESTIONS.md).

| ID | Established direction | Rationale |
| --- | --- | --- |
| D-001 | Native Rust chain, separate forge and wallet repositories | Keep monetary infrastructure independent of application operators and wallet clients. |
| D-002 | Hard limit on outstanding NC with a proposed ceiling of 100 trillion NC, fee burns and deterministic reward minting | Bound monetary supply while allowing future issuance after burns. |
| D-003 | Dynamic staking entry burn and participant-neutral monetary rules | Preserve earning access and avoid privileged developer and founder claims. |
| D-004 | P2P operation, compact encoding and consumer-hardware participation | Reduce barriers to independent validation and data distribution. |
| D-005 | On-chain repository registry and independent off-chain Git storage, with supplier-side private authorization | Verify control changes without storing Git objects on-chain. |
| D-006 | Developer accounts independent of optional wallets, with account-level claims and independent recovery | Preserve ownership and earnings across wallet loss or compromise. |
| D-007 | Browser-first non-custodial wallet, native chain support and eventual Ledger signing | Keep secrets local and external currency activity on its native network. |
| D-008 | Permissive licensing objective and governance without automatic insider privileges | Preserve software freedoms and equal protocol treatment. |
| D-009 | Demonstrate forge utility before public promotion and pursue liquidity for adoption | Separate market adoption from founder compensation and development finance. |
| D-010 | Documentation and legal drafting before implementation | Review dependencies and approve relevant specifications before committing to protocol behavior. |
| D-011 | BSD-3-Clause active, with NCOSL pending professional review, rights-holder authorization and explicit adoption | Establish standard permissive terms now and preserve contributor control over any future relicensing. |
| D-012 | Ratify the 100 trillion NC cap and five decimal places with `u64` balances and checked `u128` intermediates | Supersedes D-002's provisional cap and v0.2.0's open NC precision. Five is the maximum precision that fits the whole cap in eight bytes. Lifetime issuance must be representable beyond `u64`. |
| D-013 | Adopt WetCat as the consensus-restricted account-bound asset | Supersedes v0.2.0's optional unnamed asset proposal. The proposed 5 WC to 1 NC initial ratio remains pending. |
| D-014 | Separate voluntary NC staking from WC earnings and require issuance capacity for both | Extends D-003 while keeping staking mechanics open. |
| D-015 | Require low burned fees with no congestion price or priority bids and free ordinary collaboration | Extends D-002. The sub-cent standard transaction goal is a target. |
| D-016 | Preserve Git interoperability and complete migration history. Measure meaningful work and batch reward evidence and settlement where practical | Extends D-005 and reduces unnecessary writes and activity-based reward gaming. |
| D-017 | Prioritize native centralized-exchange integration for initial market access | Refines D-009. Exchange targets are prospective and operation remains independent of external services. |
| D-018 | Prohibit administrative monetary bypasses and unilateral upgrades, require verifiable genesis and test without privileged authority | Extends D-003 and D-008 to reduce insider abuse. |
| D-019 | Make LegacyBound the intended canonical source host and retain GitHub as an independent public mirror | Supersedes v0.2.0's characterization of GitHub as temporary infrastructure. |
| D-020 | Retain BSD-3-Clause and intend NCOSL as the future ecosystem default subject to review and authorization | Extends D-011. Hosted repositories keep freedom of license choice. |
| D-021 | Approve uncapped NC and WC monetary architecture and a 50 million NC genesis mint | Supersedes the fixed-cap provisions of D-002 and D-012 and the earlier provisional genesis amount. Preserves permanent fee burns and no privileged issuance. Genesis distribution and validator bootstrapping remain open. |
| D-022 | Use five NC and three WC decimals, `u64` balances, `u128` aggregates and checked fixed-point arithmetic | Extends D-012's representation requirements. Integer capacity is a technical safety boundary. Wider intermediate strategies and rounding remain open. |
| D-023 | Approve initial 5 WC : 1 NC conversion and a dynamic base-account limit initially equal to 1% of genesis NC in redemption value | Supersedes D-013's pending ratio. WC awards and appreciation consume the shared issuance budget through liabilities. Redemption settles liabilities and replaces earlier fixed-cap reservation assumptions. |
| D-024 | Adopt one shared issuance budget and approve the ceiling, utilization, staking burn and proportional reward models for simulation | Extends D-003 and D-014. Provisional coefficients and allocations are tunable. Reward-period accounting, input metrics and production formulas require approval. |
| D-025 | Approve permissionless PoS with randomized stake-weighted rotating committees, Tendermint-style BFT finality and separate validator bonds | Supersedes the earlier open consensus-family choice. Committee mechanics, security assumptions, primitives and collateral and penalty parameters remain open. |
| D-026 | Require native pruning, authenticated finalized snapshots and independently operated storage roles | Replaces the earlier treatment of pruning as a candidate mechanism. Retention and checkpoint mechanics, state commitments and snapshot encoding remain open. |
| D-027 | Approve verifiable repository and ledger archival storage rewards paid in NC from the shared budget | Extends D-005 and D-024. The 10% allocation and scoring model are provisional. Proofs, replication requirements and anti-farming mathematics remain open. |
| D-028 | Approve contribution eligibility boundaries and preserve a freely floating NC market | Extends D-016 and D-017. Imports do not earn retroactive rewards. Market liquidity and listings remain independent of blockchain operation. |

The superseding entries above apply only to the identified provisions. Approved architecture governs subsequent design. Provisional models establish simulation baselines, their coefficients are tunable, and unresolved technical specifications still require explicit approval. See [whitepaper v0.4.0](../WHITEPAPER.md) and [simulation requirements](specs/SIMULATION.md).

## v0.5.0 decisions

| ID | Status and decision | Relationship to earlier decisions |
| --- | --- | --- |
| D-029 | Approved genesis state contains exactly 50 million NC and zero WC. Genesis is the sole exceptional mint. | Clarifies D-021. Recipients, distribution, liquidity and production bootstrap are deferred to launch. |
| D-030 | Approve provisional normalization, daily smoothing, category distribution and the effective supply invariant. | Extends D-024. Measurement, period accounting and rounding are unresolved. Coefficients are tunable. |
| D-031 | Approve provisional WC index, dynamic cap, cap-crossing treatment and contribution scoring and conversion. | Completes the baseline mechanisms left open in D-023 and extends D-028. Production evidence, timing and numerical policies remain open. |
| D-032 | Extend progressive burns to new validator bonds. Permit continuously locked stake to change roles without a second burn. | Refines D-003 and D-024. The post-burn bond minimum and withdrawal delays are provisional. |
| D-033 | Approve provisional committee, voting, epoch, MVB, validator reward and penalty models. | Refines D-025. Handover, secure randomness, evidence and time semantics need specification. |
| D-034 | Select cryptographic and compression benchmark candidates with distinct key roles and no custom primitives. | Extends D-004 and D-025. The suite and exact ciphersuites require validation. |
| D-035 | Approve canonical binary encoding constraints and specialized transaction families. Select preliminary layouts, sparse Merkle commitments and snapshot profiles. | Extends D-004 and D-026. Layouts and engineering parameters are provisional. |
| D-036 | Adopt replication-aware pruning and migration safety requirements. | Extends D-026 and D-027. Replica thresholds are tunable, and proofs and independence remain unresolved. |
| D-037 | Select rust-libp2p and modular transport and discovery candidates with prioritized traffic and independent bootstrap paths. | Extends D-004. Limits and stack selections are subject to benchmark and security review. |
| D-038 | Adopt independent passive staker and active validator governance chambers. | Extends D-008 and D-018. Thresholds and periods are provisional. Upgrade execution and emergency rules remain unresolved. |
| D-039 | Require integrated simulation and separate engineering benchmarks. | Extends D-024 through D-027. Synthetic scores are economic inputs and confer no production assurance. |

## v0.5.1 decisions

| ID | Provisional simulation decision | Relationship to prior baseline |
| --- | --- | --- |
| D-040 | Use fixed start-of-year issuance references, 365 deterministic daily periods and a shared daily envelope. Burned NC does not refill the budget and unused allocations expire. | Refines D-024 and D-030. Replaces open annual reference and period-length choices for simulation. |
| D-041 | Adopt startup values, trailing 30-day targets, zero-target normalization and the independent monetary pressure constraint. | Refines D-030 and the D-032 burn model. Exact observation cutoff and startup-window policy remain open. |
| D-042 | Apply global appreciation to all outstanding WC at the pre-award snapshot. Use provisional 12-place index precision and the post-appreciation cap reference. | Resolves D-031 baseline eligibility and cap-reference questions. Exact quantization remains open. |
| D-043 | Preserve fractional redemptions as account-bound liabilities and settle against one atomic daily transition with invariant checks. | Extends D-030 and D-031. Replaces the effective supply identity that omitted redemption credits. |
| D-044 | Use participating voting power including abstentions for baseline approval, and total eligible voting power as a stricter comparison. | Refines D-038. Sets simulation arithmetic while preserving production approval review. |
| D-045 | Preserve consensus baselines and use seeded pseudorandomness for simulation, separate from production randomness. | Extends D-033 and D-039. Production secure sampling and safety analysis remain open. |
| D-046 | Establish nine primary scenarios, seven duration checkpoints, independent overlays and staged sensitivity evaluation. | Extends D-039 and replaces its unstructured baseline scenario list. The 156-byte header and 153-byte transfer baseline in D-035 are affirmed. |
| D-047 | Approve a provisional minimum contribution distribution of 0.001 WC, with account-bound pending WC claims at 12 decimal places and exact NC liability accounting at 24 fractional digits. | Refines D-031 and D-042. Pending claims enter the cap, effective supply and global appreciation denominator upon issuance. Whole public atoms settle without creating new liability. Conversion remainder remains unissued. D-024 reward allocations and issuance coefficients are preserved. |
| D-048 | Native application assets default to dynamic supply and offer fixed supply at creation. Each 0.00015 NC launch installment authorizes up to 100,000 whole units, with a 1 billion unit genesis limit per asset. | Transaction fees are separate. The limit applies to genesis. Later dynamic issuance rules and launch payment handling remain open. See the [asset specification](specs/ASSETS.md). |
| D-049 | Record Solana-inspired programmable execution as a proposed direction for application development. | Extends D-035 and D-048. Native asset creation remains available to all creators, and runtime and authorization decisions are pending. See [smart contracts](specs/SMART_CONTRACTS.md). |
| D-050 | Adopt declared read and write access and explicit transfer authority for programmable execution. | Advances D-049. Programs request native transfers and the ledger validates authority. VM and authority encoding remain open. |
| D-051 | Offer optional native creation of two distinct application assets in one operation. | Extends D-048. Each asset follows its own launch allowance and supply policy. Pair registration and transaction details remain open. |

## Phase 1 engineering decisions

| ID | Development decision | Scope |
| --- | --- | --- |
| D-052 | Use checked integer representations and exact U256 intermediates for wide products and reconciliation. Preserve the simulator's separate floor operations in the annual ceiling and preserve fractional redemption credits. | Implements the accounting foundations of D-024, D-040 and D-043. Consensus time, production settlement rules and wire formats remain open. |
| D-053 | Separate money, codec, crypto and state crates. Use strict Ed25519 verification and a versioned BLAKE3 commitment over sorted development genesis records. | Advances D-034 and D-035 for development. Production Merkle proofs, signing domains and namespace layouts remain open. |
