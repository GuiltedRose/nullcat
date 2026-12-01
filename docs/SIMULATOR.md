# NullCat research simulator

The independent Rust crate in `simulator/` implements a deterministic economic research model for whitepaper v0.5.1. The same configuration, worker dispatcher, economic engine and result schema serve the native desktop and headless interfaces. The engine has no windowing dependency. Production chain behavior, economic suitability and protocol security remain unverified.

## Build and validate on Linux

Use Rust 1.88 or newer and Cargo with access to the dependency registry on first resolution. The desktop needs an X11 or Wayland session and OpenGL support. Install your distribution's compiler, pkg-config, and development packages for OpenGL/EGL, X11, XKB and Wayland as applicable. The headless build skips desktop dependencies.

From the repository root:

```sh
cd simulator
cargo fmt --all -- --check
cargo check --all-targets
cargo test
cargo clippy --all-targets
cargo build --release
./target/release/nullcat-sim gui --width 1440 --height 1000
```

For a headless host, from `simulator/`:

```sh
cargo build --release --no-default-features
./target/release/nullcat-sim defaults --out research.json
./target/release/nullcat-sim validate --config research.json
./target/release/nullcat-sim run --days 30 --seeds 42 --workers 4 --out smoke-report
```

The smoke command covers all nine scenarios and creates nine day-30 checkpoint rows. A failed run is preserved in its report and causes a nonzero CLI exit. The full research command covers up to 63 checkpoints per seed and is intentionally separate:

```sh
./target/release/nullcat-sim run --config research.json --days 365000 --seeds 42,1337,2026 --workers 4 --out full-report
./target/release/nullcat-sim run --scenarios L1,L2 --days 365 --seeds 42 --out bootstrap-report
./target/release/nullcat-sim export --results bootstrap-report/results.json --out bootstrap-rerender --scale 3
```

An initial resolved `Cargo.lock` can be generated with `cargo generate-lockfile`. Retain it with research artifacts if dependency-level reproducibility is required. The implementation handoff did not execute builds, tests or simulations.

## Desktop workspace and exports

Run the desktop binary with `gui`. Edit parameters in the global JSON editor, apply or save the validated config, then choose **Run all scenarios**. Pause, resume and cancel take effect at daily boundaries. The run captures a copy of its parameters. Use the seed filter for comparable overlays and the checkpoint selector to compare the same horizon across scenarios. A saved report can be opened as the current report or loaded as a dotted comparison overlay. Log plots omit nonpositive observations and show their count on hover. The console export and desktop export generate the same report format.

**Export dashboard** produces two independently readable PNGs with consistent scenario colors, configuration identifier, horizon and modeling limitations. Scaling 1–4 controls export dimensions. The same directory contains `results.json`, `config.json`, `checkpoints.csv`, `time-series.csv`, `summary.md` and `diagnostics.log`. Monetary integers are decimal strings in JSON and exact decimal integers in CSV. Amounts in chart toolkits are display-only floating-point values. The CSV contains the exact economic inputs for reported points and does not reconstruct omitted days. Checkpoints and diagnostics are retained independently of chart sampling.

## Configuration

Generate the full editable schema with `defaults`. Fields omitted from the root or parameter groups use the program defaults. Unknown fields, invalid ranges and duplicate scenario IDs or seeds are rejected.

| Group | Purpose |
| --- | --- |
| `days`, `seeds`, `scenarios`, `workers` | Horizon up to 365,000 days, deterministic seeds, selected cases and independent-job concurrency |
| `initial_users`, `population_ceiling`, `annual_growth_ppm`, `whale_bps`, `cohorts` | Adoption profile and hypothetical genesis ownership |
| `economics` | Issuance ceilings, smoothing, burn parameters, normalization targets, reward shares and WC cap |
| `behavior` | Staking adjustments, score, redemption and exit frequency, validator availability, governance votes, onboarding and storage |
| `network` | Analytical block capacity, payload mix, fixed fee, demand, bursts, FIFO and expiry |
| `consensus` | Dynamic MVB, committee and sampling parameters, unbonding and experimental penalty occurrence |
| `transitions` | Ascending scenario switches with a 1-based `day`, destination `to`, and optional current phase `from` |
| `stresses` | Disjoint inclusive windows with `from_day` and `through_day`, plus optional replacement `behavior` or `network` groups |

Rate fields use billionths except `*_bps` and `*_ppm`. Amounts named `*_atoms` use NC atomic units. Set `whale_bps` near zero for broadly distributed holdings, 2500 for the starting configuration, or higher for concentrated ownership. Set `initial_users` low for small initial populations. Switch dates are selected by the operator. For example:

```json
{
  "days": 730,
  "scenarios": ["L1"],
  "transitions": [
    {"day": 90, "from": "L1", "to": "L2"},
    {"day": 180, "from": "L2", "to": "L3"},
    {"day": 365, "from": "L3", "to": "M2"}
  ]
}
```

For rapid adoption use L1→H2, for contraction use M2→L1, and for recovery use H2→M2. Extended L2 needs no transition. A transition switches offered workload immediately and starts population interpolation from the current population. It preserves economic and queued state, including observation and annual budget records. A temporary stress can set zero validator availability or fewer archive copies. A supplied stress group is a full replacement, with any omitted fields in that group taking program defaults. Start from the generated config when preserving base modifications. Stresses cannot change the fee.

## Arithmetic and settlement

- Balances use `u64` NC atoms (10⁻⁵ NC) and WC atoms (10⁻³ WC). The NC-per-WC index uses 12 fractional places. Pending WC earnings use 12 fractional WC digits and appreciate at the same index as public WC. One public WC atom equals 10⁹ claim units. The claim-unit and index product is exact at 10⁻²⁴ NC. Each NC atom equals 10¹⁹ internal units.
- Aggregates and the index use checked `u128`. Multiply/divide uses a guarded 256-bit path when a product overflows `u128`; a product of two `u128` inputs fits exactly in `U256`. Conversions check the destination width. Rate smoothing floors at billionth resolution. Square roots use integer arithmetic. All payouts and entry burns round down at their declared representation. The accounting budget rounds down before allocation, and any remainder of the annual allowance is distributed one internal unit at a time to the first days of the year. Unused allowances never roll over.
- Days are 24-hour simulation periods. At the day boundary capture year-start effective supply when applicable, release matured positions, onboard by transfers, then apply staking changes, slashing, WC redemptions, fees and transfers in stable cohort order. Compute the shared reward envelope from the prior day's saved smoothed utilization and trailing pressure. Apply appreciation to remaining pre-award WC, compute the cap at that state, and settle category rewards. Verify reconciliation and budgets against the day-start value before committing the staged state. Update the parameters from up to 30 completed days, using actual effective issuance, burns and the authorized **pre-utilization** allowances as the pressure window denominator. The unbounded-by-pressure smoothed utilization carries forward, and the pressure clamp is reapplied to each envelope.
- Fractional redemption credits are base-account liabilities separate from WC. Fractions accumulate until they can mint whole NC atoms. Credits never appreciate and wallet association is immaterial. At genesis outstanding NC equals exactly 50 million, with no WC or credits.
- Block-sized workload is analytical. Fee burn is charged only on simulated finalization and paid by the synthetic liquid NC sponsor, the first genesis account. The sponsor's balance bounds affordability. The baseline 0.001 NC fee is experimental. FIFO batches record aggregate days, expiry and flow conservation. The payload model uses a configurable mean record size, framing reserve and liveness sample. No fees increase with congestion.

## Participant and network model limitations

- The first genesis account is explicit. Other accounts are homogeneous cohorts whose individual balance, WC cap, credit and burn are evaluated per member, then multiplied by multiplicity. Onboarding gifts are existing NC from the first account. If funded groups reach the configured limit, additional members enter an unfunded cohort. Falling activity keeps prior wealth and liabilities in the ledger. The participant view tracks requested active population and funded counts, not a full user-session lifecycle.
- Adoption is linear at day 30 and day 365. Later populations hold steady by default, or adjust by a signed growth rate up to the configured ceiling. Developer and storage work use synthetic target counts bounded by active population, with score and reward estimates shared within cohorts. The simulator does not model independent per-person behavior within a cohort. Shared stochastic redemption and withdrawal can produce correlated activity. The baseline adjustment sizes and probabilities are in the generated JSON. Cohort members are not independent security identities.
- Staking approaches target percentages with side effects from burns and balance limits. Passively locked funds can be moved into validator bonds without another burn. Available balance and minimum bond constrain selection. The day-weighted passive score uses entry and exit balances, excluding principal reclassified into bonds. The MVB adapts to estimated eligible active validators. Validator penalties are synthetic events and locked collateral can remain slashable during exit. The model has no production evidence verifier or admission grace period.
- ChaCha8 consumes a stable stream per scenario and seed. Weighted committee draws sample with replacement, including repeated seats. A configurable number of committees sampled per day approximates epoch availability and rewards. Committee threshold probability uses the configured adversarial stake share and is conditional. The simulator omits production committee handover and proposer or message scheduling. Monetary daily settlement remains a research clock even when modeled BFT finalization is stalled. Empty committees finalize no network workload.
- Governance evaluates synthetic votes on reported stake snapshots with the baseline and stricter denominators. Approval, turnout and opposing-chamber behavior are estimates. The model has no proposal execution, governance collateral locking lifecycle or production upgrade authority.
- Storage scoring uses synthetic useful bytes, availability, verification confidence and replica need. Fewer than three other copies flags insufficient archival replication. History and snapshots are size estimates and the model does not delete history, prove replication or benchmark storage and sync.
- Samples retain checkpoints, the first and last successful days, and effective-supply extrema within chart intervals and overall extrema for each plotted metric. Diagnostics preserve flagged condition changes separately. Whole-process peak RSS is Linux-only and includes concurrent workers. Linux worker CPU time and wall time are separate from estimated vector memory and theoretical production loads. Use external profiling for allocations and bandwidth.
- The initial invariant suite is not a security or economics certification. Economic warning thresholds are experimental. Exact chain time, proofs, randomness, secure checkpointing, private repository authorization, actual fees, governance enforcement and real ownership distributions remain production design work.

## v0.2.0 findings from the saved 30-day run

The original seed-42 results and configuration remain under `simulator/smoke-report/`. A separate copy of the configuration is `simulator/baseline-v0.1.0.json`.

| Observation | Evidence and interpretation |
| --- | --- |
| Four eligible validators in L1 and five elsewhere | L1 requested four. The others began with five funded genesis participants, granted newcomers at most 1 NC, and had no general service-income model. Reconstructing the H3 day-30 MVB from the saved daily observations gives about 140.81 NC. This is consistent with a funding shortfall under the synthetic assumptions. The historical report lacks per-account balances and cannot prove the exact shortfall for every newcomer. |
| H3 day-30 developer compensation was zero | About 1,737.28 NC was available for contributions at an index of 1.656349253211 NC/WC. That amounts to about 1,048,864 WC atoms for 10 million modeled equal-score developers, which is below one atom per developer even with explicit accounts. The old code also diluted partially eligible cohort awards across all members, a separate defect. |
| WC appreciation reached 0.736–1.656 NC/WC | Appreciation divides a fixed category budget by outstanding WC. H3 ended day 30 with 15,333.444 WC and no new awards that day. Its approximately 868.64 NC appreciation budget corresponds to a roughly 0.05665 NC/WC index increase on that stock. The old exports lack complete cap, redemption and per-account histories to partition the whole month into causal contributions. |
| H3 lost 7.00% of effective supply over 30 days | Gross effective issuance was 100,927.61 NC and permanent burns were 3,600,453.74 NC. Finalized counts and the fixed fee account for 364,577.90 NC of burns. The other 3,235,875.84 NC are entry burns under the old zero-slashing configuration. The old report cannot split passive entry from validator bonding. |
| H3 finalized 58.95 tx/s on day 30 | Its one sampled committee succeeded, workload was well above capacity, and block capacity was unchanged at 171.3 tx/s. The available liquid balance of the single fee sponsor limited service to 5,093,435 transactions. This is a modeled funding bottleneck, not measured network capacity. |
| L1 reported approximately 28% passive and 624% validator yield | These annualized daily payout rates amplify a small contemporaneous principal denominator. They give no realized annual return. The new daily denominator uses eligible principal and the realized measure is cumulative payout divided by mean eligible principal over elapsed time, with no compounding. |

### Corrections and experimental choices

- Eligibility checks use spendable NC plus continuously locked stake that can move to a bond. Unbonding balances do not fund new activation. Only new liquid deposits incur the progressive burn. A full cohort can represent many validators. Splits preserve per-member stake and timing state at role-assignment boundaries. Eligibility and active participation are reported separately, with funding shortfalls, incomplete bond accumulation, and weighted collateral percentiles. The theoretical validator capacity pools available post-burn collateral and remains an upper bound.
- WC assignment splits a partially eligible boundary cohort instead of spreading its award across ineligible members. Index appreciation applies to all outstanding WC. Cap and rounding diagnostics identify clipped awards and sub-atomic awards independently. `eligible_wallet_bps` controls the experimental wallet coverage and defaults to 100%. The simulated identities remain homogeneous within each subcohort.
- `service_payment_atoms` permits recurring transfers from available treasury-like genesis funds to newcomer cohorts. The default is zero to isolate comparison with the original experiment. This is a synthetic mobility path with no new issuance and no production service or authorization semantics. The net effect of reward concentration still needs validation. Newcomer eligibility timing is the first simulation day observed for currently fundable newcomers, so the median is a calendar-day statistic rather than time since joining.
- The burn split reconciles to total destruction. An entry with zero starting principal is classified as a fresh entry, including re-entry after a complete exit. Recurring entry and cumulative burn fields preserve the distinction from later position adjustments. Thirty-day growth windows reset every 30 simulated days. Year-to-date measurements retain the 365-day monetary year.
- Default sampling is 24 committees per simulated day. The saved configuration explicitly requests one sample for the historical comparison. Both use the same sampling, liveness and reward equations. Upgrading the sample count changes RNG consumption and may affect subsequent synthetic actions even with the same seed.
- FIFO verifies lifecycle and fee-affordability invariants on every modeled day. Service capacity and sponsor affordability are separate counters. Latencies are analytical FIFO batch-age estimates plus half a block interval. Median and p95 are absent if nothing finalized. Daily-batch resolution cannot reveal real intra-day latency or fairness. Certificate reserve and framing overhead are independently configurable. The 156-byte header and 153-byte payload assumptions remain. Archive copies are assumptions and stay separate from the five-copy target.
- Plots have data-range, zero-inclusive, signed and positive-only log views, plus an explicit effective-supply lower bound. PNGs use automatic ranges. Checkpoint Markdown and raw data report individual seed results. The Markdown variability table summarizes complete scenarios without suppressing failed-run diagnostics. Historical v0.1.0 result files can be loaded, but v0.2.0-only metrics are unavailable in them and deserialize to defaults.
- Production consensus time, privacy, archival proofs, economic acceptance criteria and actual network performance remain unverified.

## v0.2.0 operator validation

From the repository root, run the following. Choose unused output directory names to preserve earlier artifacts. The 30-day replay measures corrected code with original inputs and cannot recreate the old cohort or bond defects. The one-year baseline preserves the same monetary inputs and changes the horizon, seeds and committee sample count.

```sh
cd simulator
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
cargo clippy --locked --all-targets
cargo build --locked --release

./target/release/nullcat-sim run --config baseline-v0.1.0.json --out replay-v0.2.0
python3 - <<'PY'
import json
from pathlib import Path

config = json.loads(Path("baseline-v0.1.0.json").read_text())
config["consensus"]["sampled_epochs"] = 24
Path("baseline-year-v0.2.0.json").write_text(json.dumps(config, indent=2) + "\n")
PY
./target/release/nullcat-sim run --config baseline-year-v0.2.0.json --days 365 --seeds 42,1337,2026 --out year-v0.2.0
./target/release/nullcat-sim gui
```

The implementation handoff did not run the replay, one-year sweep, tests or builds. The figures above come only from the saved v0.1.0 artifacts.

## Minimum contribution distribution

Simulator v0.2.1 accrues account-bound WC claims at 12 decimal places. Public distribution begins with one WC atom (0.001 WC) and settles as many whole atoms as possible. The economic charge occurs at claim issuance. Transfer into public WC is liability-neutral. Pending claims count toward the cap and global appreciation. Decimal JSON and CSV monetary fields now use 24-digit NC accounting, with `accounting_digits` in report JSON. Legacy 15-digit reports are rescaled in memory for comparison. Historical files remain intact.

## v0.3.0 comparative monetary study

This study is experimental. Whitepaper v0.5.1 continues to govern the original architecture, and none of the alternatives here are production policy.

### Run from the dashboard

From the repository root:

```sh
cd simulator
cargo fmt --all -- --check
cargo check --locked --all-targets
cargo test --locked
cargo clippy --locked --all-targets
cargo build --locked --release
./target/release/nullcat-sim gui
```

1. In **Config file**, load `baseline-year-v0.2.1.json` to use the saved behavior, genesis assumptions and monetary inputs. Use a fresh study directory, for example `monetary-primary-v0.3.0`.
2. In **Monetary mathematics comparison**, click **Run A–E**. The preset runs 135 jobs on the CPU, using all nine scenarios, seeds 42, 1337 and 2026, 24 committee samples per day and a continuous 1,825-day horizon. It clears phase changes and temporary stresses for comparable baselines. The configured worker count still applies.
3. Select day 30 or an annual endpoint through day 1,825 and choose a measure. The matrix shows all nine scenarios and five configurations. Cells show means and seed ranges. Hover for individual results. Failed seeds remain flagged even if they reached the selected checkpoint.
4. Click **Export comparison**. This generates `monetary-comparison.png`, `accessibility-network.png`, `comparison.json`, `comparison-checkpoints.csv`, `comparison.md` and `comparison-diagnostics.log`. Exact amounts and complete configs are in JSON and CSV. A study can be reopened from its directory. The exporter rejects an existing `comparison.json`.
5. Use a separate directory for **Run separate sensitivities**. This runs the linear burn variants, 10%, 25% and 50% fee target cases with positive and zero floors, alternative funding and wealth profiles, and state-preserving adoption transitions. Sensitivity PNGs show the first five variants for readability. The table, JSON and Markdown contain all reported variants.

### Equations and assumptions

| Policy | Fee | Holdings penalty exponent | Staking reward adjustment |
| --- | --- | ---: | --- |
| A | Fixed 0.001 NC with the saved base config | 0.50 | Off |
| B | Adaptive, 25% issuance reference, one-atom floor | 0.50 | Off |
| C | Fixed | 0.75 | Off |
| D | Fixed | 0.50 | On |
| E | Adaptive, 25% issuance reference, one-atom floor | 0.75 | On |

- At the close of day \(d\), sum actual effective issuance and finalized positive-fee transactions over the same completed window of up to 30 days. Divide the target fraction of summed issuance by that count, cap at the configured baseline, then apply fixed 5% smoothing. The fee for day \(d+1\) rounds down to an NC atom. The minimum variant applies a one-atom floor when the configured baseline is positive. The zero variant bills zero if the smoothed fee is sub-atomic. If the reference transaction count is zero, the target returns to the baseline. Nonzero count and zero issuance set the target to zero. Zero-fee finalizations still use bounded FIFO admission and do not enter the fee-paying reference count. A long zero-fee period can therefore drive the target back toward the baseline and cause oscillation. The target does not impose a hard burn cap during a surge.
- The original square-root model keeps its original rounding. The 0.75 model uses integer square roots and a 15-place intermediate scale before rounding to the simulator's billionth-rate scale. Linear uses the normalized holdings share. The concentration coefficient remains 0.30. No experiment changes the network burn baseline, MVB, WC cap and appreciation formulas, reward percentages or issuance ceiling coefficients.
- Adjusted validator and passive budgets scale with pre-award eligible bonded NC and time-weighted passive principal. The targets are respectively 10% and 20% of the pre-award outstanding NC snapshot. The validator reward score remains committee-seat based and the passive weight remains principal-time based. Both are in addition to global utilization. Unused allocation stays unissued. Observed active bonded principal is a model eligibility measure. It does not prove every eligible validator voted.
- Funding variants preserve the original sponsor-based control and move existing NC from the explicit genesis holder. Onboarding, ordinary transfers, modeled service receipts and collateral purchases are separately counted. The optional collateral-purchase rate is 1 NC per newcomer below the minimum bond per day at most, bounded by the seller's liquid balance. Service income targets 0.1 NC per newcomer per day at most. External consideration and market prices are outside the model. Developer redemption and storage rewards retain their existing paths.
- Each case uses the same seed inputs. Changes to economic state can alter decisions and subsequent RNG consumption, so paired seeds support reproducibility without guaranteeing identical later random draws. A realized-return reporting correction accounts for the factor of two in the principal-time counters. It changes the reported return and has no effect on allocations.

### Evidence available before the study

The saved `year-v0.2.1` run completed 27 jobs. Across its three seeds, day-365 net growth was +0.784% to +0.789% in L1, +0.197% to +0.229% in L2, +0.027% to +0.074% in L3, −3.525% to −3.495% in M2 and −11.624% to −11.444% in H3. H3 finished with five eligible validators, 31.38–32.74 finalized transactions per second and roughly 1,697–1,705 NC-equivalent in checkpoint-day developer compensation. Those results precede the comparative policies.

The implementation handoff did not execute builds, automated tests or the 135-job matrix. The one-year reference is historical. Actual fee overshoot, early reward suppression, sustained contraction, five-year trade-offs and sensitivity to newcomer funding require the new exports.

## Distributed fee payers

The recovered O08 millennium control completed all 54 runs. In 42 runs the single sponsor exhausted its spendable NC and finalized zero transactions at year 1,000 despite available committee capacity.

The opt-in distributed-payer model sums the transactions each synthetic participant can afford from liquid NC. It rotates the starting cohort daily and charges only for finalized transactions. A partial charge splits the boundary cohort, preserving its balances, claims and pending withdrawals. Validator scores are apportioned by cohort size at a split. This is an experimental approximation, and repeated splits can increase runtime. The O08 control and its historical results remain available.

On 2026-11-30, both targeted headless regressions passed. They cover per-member affordability, exclusion of bonded NC from fee funding, fee burns on finalized transactions, and daily monetary reconciliation in a 30-day H3 test fixture. The standalone one-year comparison and distributed-payer millennium matrix remain unrun. The local, Git-ignored simulator guide at `simulator/MILLENNIUM.md` gives the exact comparison and resume commands.
