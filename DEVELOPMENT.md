# NullCat development

Phase 1 builds production-independent foundations from the approved architecture. Development genesis uses hypothetical allocations. Production consensus, contract execution, exchanges and mainnet deployment are outside this phase.

## Rust workspace

| Crate | Responsibility | Dependencies |
| --- | --- | --- |
| `nullcat-money` | NC and WC units, exact claims, liabilities, redemption and accounting checks | ethnum |
| `nullcat-codec` | Fixed-width little-endian encoding and bounded slice decoding | Standard library |
| `nullcat-crypto` | BLAKE3-256, scoped commitments and strict Ed25519 verification | blake3, ed25519-dalek |
| `nullcat-state` | Committed state view and immutable development genesis | money, codec, crypto |
| Future ledger | Signed transaction validation and atomic state transitions | money, codec, crypto, state |
| Future node and consensus | Finality, networking, storage and synchronization | ledger and approved consensus and network specs |

The independent simulator stays outside the workspace. The core copies the documented simulator arithmetic with a checkpoint regression vector and no shared runtime dependency. The workspace uses stable Rust, declares Rust 1.88 as its minimum, and uses BSD-3-Clause.

## Milestones

| Milestone | Dependencies | Acceptance criteria |
| --- | --- | --- |
| 1. Core foundations | Approved asset units, genesis amount and accounting identities | Formatting, compilation, Clippy and tests pass. Golden encoding and crypto vectors match. Genesis rejects invalid allocations and commits identical allocations deterministically. Issuance and split-redemption properties reconcile exactly. |
| 2. Development ledger | Phase 1, approved signing domains, canonical transaction and state formats | A signed NC transfer and fee burn commit atomically. Unauthorized, replayed, malformed and overdrawn transfers leave balances and commitment unchanged. State proofs reject altered records and roots. |
| 3. Monetary settlement | Development ledger, approved finalized cutoffs, reward inputs and rounding rules | Exact replay matches approved simulator-equivalent fixtures. Annual and daily budgets cannot be exceeded or refilled by burns. WC redemption and pending claims retain exact value. Restart and repeated settlement cannot mint twice. |
| 4. Node integration | Ledger and settlement, approved finality, proofs and resource budgets | Independent nodes converge on authenticated state. Recovery and synchronization enforce evidence and resource bounds. Validate on Linux x86-64 and ARM64 before deployment review. |

## Engineering decisions

- Use separate `u64` NC and WC balance types and checked `u128` accounting. A pair of `u128` factors fits exactly in a `U256` intermediate. A checked `u128` fast path avoids wide division when possible. Reject zero divisors and quotients too large for the destination.
- Keep the 12-place simulator WC index at the accounting boundary. A WC atom is 10⁹ claim units, and one claim unit multiplied by the scaled index gives 10⁻²⁴ NC units. Redemption floors the minted NC to atoms and preserves the exact remainder. Reject zero redemptions, insufficient WC and malformed credits. Period reconciliation checks both the net supply identity and gross issuance against an externally validated envelope.
- Evaluate the approved annual ceiling with the simulator's separate floors for the 1% base and 4% genesis uplift. The implementation exposes only the curve. Consensus time and period authorization require a separate specification.
- Fixed-size little-endian fields avoid ambiguous integer widths. Decoding detects truncation, and complete records must call `finish` to reject trailing bytes. No production transaction or signature frame is assigned.
- Use strict Ed25519 verification and BLAKE3 from maintained Rust libraries. The development commitment hashes a versioned domain, little-endian development network ID and initial WC index, then account IDs and NC amounts in lexicographic account order. A streaming commitment avoids serializing the full state into another buffer. The commitment type is development-only. Production sparse Merkle layout and proof formats await approval.
- Require unique, positive genesis allocations totaling exactly 50 million NC, with zero WC and no redemption credits. Account IDs are opaque development identifiers. Allocations grant no special authority.

## Outstanding decisions

- Approve production signing and replay domains, address derivation, transaction framing and fee validation.
- Specify Merkle namespaces, root ordering, empty roots, proofs, storage and atomic persistence.
- Ratify production index representation, settlement cutoffs, annual and daily remainder handling, and reward ordering and quantization.
- Finalize later consensus, networking, contract and launch decisions in the [register](docs/OPEN_QUESTIONS.md).

## Verification

Run at the repository root with stable Rust and rustfmt and Clippy installed. Fetch locked dependencies once before using the offline commands.

```sh
cargo fetch --locked
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked --offline
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
```
