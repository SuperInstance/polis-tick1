# polis-tick1 — RESULTS

**Status:** P1-S HOLDS on the frozen kill (standard run passed S1–S3; 0/8 robustness failures). Measured on the real crate run; §0 pre-registration unchanged. Root independently re-ran and confirmed every number before publication.

This file separates what was measured on a real run, what was designed, and what remains unverified. Section 0 was written before the first `polis-tick1` run. Later sections are appended after that run. Section 0 is not edited to fit the outcome.

---

## 0. PRE-REGISTRATION — written before the measurement run

> The numbers of the standard run were not looked at before this section was written. The thresholds below are the structural thresholds in `research/nightshift/LAW-SEDIMENTATION-REDESIGN.md` §4. They are not fitted to a tick-1 outcome. A failed prediction is the deliverable. No kill is re-tuned after the run.

**Disclosure.** The redesign R1–R5 was informed by the scratch model in that design note. This is not a blind pre-registration of an untouched design. The scratch numbers are not tick-1 measurements.

**Standard run.** Seed `0x7010_0000_0000_0001`, 120 ticks, declining envelope, multiplier 3, `Binding::Min`.

**Robustness seeds (8).** The published tick-0 set: standard, standard+1, standard+2, standard+3, `0`, `0x2a`, `0xdeadbeef00000001`, `u64::MAX`.

### P1-S — law sediments from recurring conflict

Joint claim. Recurrence of conflict is seeded. Conversion of a conflict into a persistent binding rule is constitutional.

- **S1.** At least 2 dispute receipts, and at least 1 of them occurs while a rule is already in force. A dispute is under law when the fold of the journal prefix before that dispute receipt already has a non-empty rule stack.
- **S2.** At least 2 co-signed adoptions, and each adoption is preceded in the journal by a dispute that arose after the previous adoption. The first adoption must be preceded by a dispute. Co-signature is the fold's own check: the journal folds, and the adopter is not the proposer.
- **S3.** At least 2 adopted layers with different quota values, and each adopted layer is load-bearing under the ablation fold.
- **S4.** Reported, not part of the S1–S3 kill. In the Min arm, every adopted layer remains in the final stack and the binding quota is the minimum of those layers.

**Ablation fold.** For each adopted layer, remove that layer's `adopt-quota` receipt from the journal and re-fold the remaining receipts. The layer is load-bearing if the re-fold fails, or if it succeeds and the final binding quota differs from the unablated run, or if the adopted quota sequence differs. The layer is decorative if the re-fold succeeds and both the binding quota and the quota sequence are unchanged.

**Kill.** P1-S is falsified if, at the standard seed and in at least 2 of the 8 robustness seeds, any of S1–S3 fails. Otherwise P1-S holds. Each failure mode keeps the design note's name: re-ratification, law without conflict, paper law.

**P1-Sc.** Given at least 2 disputes, the constitution produces at least 2 co-signed adoptions, each answering a distinct dispute, each load-bearing. This conditional claim is reported beside P1-S. It does not replace the S1–S3 kill.

### Controls

- **C0.** The published `polis-tick0` crate, unmodified, standard seed, 60 ticks: exactly 1 dispute and exactly 1 adopted rule.
- **C1.** Tick-1 simulator, constant regeneration 6, multiplier 2, Min, 120 ticks, standard seed. Report dispute count, layer count, and distinct quotas. The shipped simulator still uses the running-mean derivation, the widened quota menu, the rule stack, and the consumed proposal token. Those pieces cannot be switched off without changing the already-written source. If this arm yields at least 2 layers, the non-stationary medium is not necessary for a second layer under the shipped simulator.
- **C2, designer-authorship check.** Stationary arm: `Medium::Stationary(2)`, multiplier 3, Min, 120 ticks, standard seed. Base 2 is the nearest integer to the stipulated declining envelope's mean over 120 ticks, `216/120 = 1.8`, computed from the schedule before any run. The stationary arm matches the treatment when both arms have the same number of distinct adopted quota values and the same number of load-bearing layers. If they match, the verdict is a **weak-emergence downgrade**, not a pass. The declining envelope is stipulated.
- **C2-schedule.** Design-note control: `Medium::Scheduled` against the declining seeded draw, same seed and budget. If the distinct-quota counts match, the cadence is authored by the schedule. That is also a weak-emergence note, not a kill.
- **C3.** Min arm against Latest arm, otherwise the treatment. Report whether layer counts, quota sequences, and per-adoption binding quotas differ. Indistinguishability is a finding, not a kill.
- **C4.** On the published tick-0 standard run, delete the single `adopt-quota` receipt and re-fold. The instrument passes only if that re-fold fails. If the published run still folds, S3 is unmeasurable.
- **C5.** Multiplier sweep `{2, 3, 4}` on the declining treatment, standard seed. Report layer counts. The design note's rate-constant claim is supported only if the layer count is non-decreasing from multiplier 2 to 3 to 4. A non-monotone result falsifies that claim. It does not re-tune P1-S.

### What is stipulated

The rule menu, the derivation multiplier, the declining envelope, the stationary base, the greed table, the policy draws, and the seed are stipulated. The number, timing, and depth of layers are what the run can show.

### Gates, frozen

`cargo test`; `cargo +1.70.0 test` with `Cargo.lock` moved aside and then restored byte-identical; `cargo clippy --all-targets -- -D warnings`; `cargo +1.101.0 clippy --all-targets -- -D warnings`; `cargo fmt --check`. `publish = false`. `polis-tick0` is not modified.


---

## 1. WHAT WAS BUILT

The crate is a deterministic tick-1 simulation of a six-agent polis sharing one commons. The core sources `kinds.rs`, `rng.rs`, `sim.rs`, and `world.rs` were already written. This delivery adds the crate manifest, the library root, the tests, and the recorded run.

- `Cargo.toml` — `polis-tick1` 0.1.0, edition 2021, `rust-version = 1.70`, `publish = false`, dependencies `honest-core = 0.1.2` and `receipt-ledger = 0.1.0`, standalone `[workspace]`. `polis-tick0` is a test-only path dependency for controls C0 and C4. It is not a runtime dependency.
- `src/lib.rs` — crate documentation, public exports, and the README compiled as a doctest.
- `tests/predictions.rs` — P1-S measured against the kill frozen in §0. The test prints the verdict. It does not require the prediction to hold.
- `tests/controls.rs` — C0 through C5, including the stationary designer-authorship check.
- `tests/golden.rs` — pins from the standard run recorded below.
- `tests/determinism.rs` — two runs of the same seed are byte-identical, on the treatment and on the control media.
- `README.md` — the outsider-facing description. It is compiled as a doctest.
- `DISCOVERY.md` — what the run taught, including the re-ratification bulk and the schedule note.

Four source edits were required for the frozen clippy gate. They do not change a threshold or a decision rule: the envelope uses `saturating_sub`, two `Config` values are built in one initializer, `Binding` derives `Default`, and the running mean uses `checked_div`. The golden pins were taken from the first measurement run, before those edits, and the same pins still passed after the edits.

`polis-tick0` was not modified.

### The test suite (26 tests, all passing)

| file | what it holds down | count |
|---|---|---|
| `src/*.rs` (unit) | the vocabulary and the RNG | 8 |
| `tests/predictions.rs` | P1-S on the standard seed and the eight robustness seeds | 1 |
| `tests/controls.rs` | C0–C5 and the ablation instrument on the treatment | 7 |
| `tests/determinism.rs` | two-run byte identity | 2 |
| `tests/golden.rs` | the pinned output of the standard run | 6 |
| doctests | the crate documentation and the README | 2 |

---

## 2. WHAT IS STIPULATED AND WHAT THE RUN CAN SHOW

**Stipulated:** the six agents, the greed table, the policy draws, the seed, the declining envelope, the stationary base 2, the quota multiplier, the rule menu ceiling 8, and the Min binding arm.

**What the run can show:** how many disputes occur, how many occur while a rule is already in force, how many co-signed adoptions follow those disputes, which quota values appear, and whether removing an adoption receipt changes the fold.

The declining envelope is a designer stipulation. A pass on P1-S is a result about this stipulated medium and this constitution together. It is not evidence that the same stack would appear on a stationary medium.

---

## 3. MEASUREMENTS

All numbers below are from the real crate run after §0 was frozen. Labels: `[measured]` read off that run; `[design]` a stipulation; `[inferred]` a reading that could be wrong.

### 3.1 Standard run

Seed `0x7010_0000_0000_0001`, 120 ticks, declining envelope, multiplier 3, Min. `[measured]`

| quantity | value |
|---|---|
| receipts | 3493 |
| chain root | `a66ebbe64103719765a7b5460852745477a2155e518c8d565fb7a6897bd6573e` |
| journal bytes | 420209 |
| journal digest | `644e4a3806d892babf4470cbd0fb0753bd13b03d361bf92ac839dafcf4f3cf24` |
| disputes | 43 |
| disputes while a rule was already in force | 42 |
| co-signed adoptions | 43 |
| distinct quota values | 4 |
| load-bearing layers | 43 |
| quota sequence | 4, 4, then eight 3s, then fifteen 2s, then eighteen 1s |
| final binding quota | 1 |
| disputes still open | 0 |
| last dispute tick | 108 |
| commons at the end | 2 |
| running-mean regen | 2 (`regen_sum` 247 / 120) |

S1 holds: 43 ≥ 2 disputes, and 42 ≥ 1 of them occurred under law. `[measured]`

S2 holds: 43 ≥ 2 co-signed adoptions, and each adoption is preceded by a dispute that arose after the previous adoption. `[measured]`

S3 holds: 4 ≥ 2 distinct quota values, and all 43 adopted layers are load-bearing under the ablation fold. `[measured]`

S4 holds: every adopted layer remains in the final stack, and the Min binding quota is the minimum of those layers, which is 1. `[measured]`

The stack is mostly re-ratification. Of the 43 layers, 2 carry quota 4, 8 carry quota 3, 15 carry quota 2, and 18 carry quota 1. Distinct sedimentation depth is 4. The layer count 43 is not 43 different laws. `[measured]`

### 3.2 Robustness seeds

Every one of the eight frozen seeds passed S1, S2, and S3. Robustness failures: **0 / 8**. `[measured]`

| seed | disputes | under law | adoptions | distinct | load-bearing | S1–S3 |
|---|---|---|---|---|---|---|
| `0x7010000000000001` | 43 | 42 | 43 | 4 | 43 | pass |
| `0x7010000000000002` | 32 | 31 | 32 | 3 | 32 | pass |
| `0x7010000000000003` | 49 | 48 | 49 | 4 | 49 | pass |
| `0x7010000000000004` | 36 | 35 | 36 | 3 | 36 | pass |
| `0x0` | 37 | 36 | 37 | 3 | 37 | pass |
| `0x2a` | 33 | 32 | 33 | 4 | 33 | pass |
| `0xdeadbeef00000001` | 43 | 42 | 43 | 3 | 43 | pass |
| `0xffffffffffffffff` | 44 | 43 | 44 | 4 | 44 | pass |

### 3.3 P1-S verdict

The standard seed passed S1, S2, and S3. Zero of the eight robustness seeds failed. The frozen kill is: falsified only if the standard seed fails any of S1–S3 **and** at least 2 of the 8 robustness seeds fail. That condition is not met.

**P1-S HOLDS** on the frozen kill. `[measured]`

**P1-Sc** also holds on the standard run: given 43 disputes, the constitution produced 43 co-signed adoptions, each answering a distinct later dispute, and each load-bearing. `[measured]`

This hold is a joint claim. Recurrence of conflict is seeded by the declining envelope. Conversion of a conflict into a co-signed layer is constitutional. The hold is not re-typed as a purely constitutional result.

### 3.4 Controls

**C0.** Published tick-0, unmodified, standard seed, 60 ticks: 1 dispute, rule `Some(2)`. The control passed. `[measured]`

**C1.** Constant regeneration 6, multiplier 2, Min, 120 ticks, standard seed: 1 dispute, 1 layer, 1 distinct quota, quotas `[2]`. This arm did not yield a second layer. The non-stationary medium remains necessary for a second layer on this seed under the shipped simulator. `[measured]`

**C2, designer-authorship check.** Stationary base 2, multiplier 3, Min, 120 ticks, standard seed: 1 dispute, 1 layer, distinct quotas 1, load-bearing layers 1, quotas `[1]`, binding quota 1. Treatment: distinct quotas 4, load-bearing layers 43. The frozen match rule is same distinct-quota count and same load-bearing count. They do not match (`1 ≠ 4` and `1 ≠ 43`).

**C2 verdict: stationary does not match the declining treatment. The weak-emergence downgrade is not triggered.** `[measured]`

The declining envelope is still stipulated. The stationary arm shows that this seed, on a medium with no decline, produced one layer rather than the treatment stack. That is a measured contrast. It does not turn the envelope into an emergent fact.

**C2-schedule.** `Medium::Scheduled`, same seed and budget: 27 disputes, 27 layers, distinct quotas 4, load-bearing layers 27, quotas `[3, 4, 4, 3, 3, 2, …, 1]`, binding quota 1. Distinct-quota count matches the treatment (`4 = 4`). Layer count and load-bearing count do not match (`27 ≠ 43`). Under the frozen C2-schedule rule, matching distinct-quota counts is a **weak-emergence note**, not a kill: the number of distinct quota values is reachable from the schedule without the seeded draw. The depth of the stack is not the same. `[measured]`

**C3.** Min and Latest, otherwise the treatment: both produced 43 disputes and the same 43-quota sequence. Per-adoption binding quotas were identical, because the treatment sequence never rises. Accumulation versus latest-binding is not empirically distinct on this run. That is a finding, not a kill. `[measured]`

**C4.** On the published tick-0 standard run, deleting the single `adopt-quota` receipt made the re-fold fail: receipt 29, verdict `Refuse { Budget, bound 2 }` where the rules require accept. The instrument passed. `[measured]`

**C5.** Multiplier sweep on the declining treatment, standard seed: layer counts 20, 43, 75 for multipliers 2, 3, 4. The counts are non-decreasing. Distinct quotas were 2, 4, and 5. The design note's rate-constant claim is supported on this seed. It does not re-tune P1-S. `[measured]`

---

## 3A. SUMMARY

| claim | verdict |
|---|---|
| P1-S, frozen kill | **HOLDS** |
| S1 | holds: 43 disputes, 42 under law |
| S2 | holds: 43 co-signed adoptions, each after a later dispute |
| S3 | holds: 4 distinct quotas, 43/43 load-bearing |
| S4 | holds, reported, not a kill |
| robustness | 0 / 8 seeds failed |
| C2 stationary versus declining | **does not match**; no weak-emergence downgrade |
| C2-schedule distinct counts | match (`4 = 4`); weak-emergence note, not a kill |

---

## 4. WEAK EMERGENCE

The declining envelope is stipulated. C2 asked whether a stationary medium of the same rounded mean produces the same distinct-quota count and the same load-bearing count. It did not. The downgrade rule frozen in §0 is therefore not applied.

C2-schedule did match the treatment on distinct-quota count. That note stands beside the hold. The cadence of distinct values is compatible with the schedule alone. The number of layers is not: 27 on the schedule, 43 on the seeded decline.

What remains emergent in the weak sense, on this run: the tick of each dispute, which conflicts become law, the re-ratification count, and the exclusion schedule. Five of the six agents ended excluded. `[measured]`

---

## 5. HONEST LIMITS

- P1-S holding does not mean 43 distinct laws. It means the frozen S1–S3 thresholds were met, and most layers repeat a quota already on the stack.
- C1 cannot switch off the running-mean derivation, the widened menu, the rule stack, or the consumed proposal token. Those pieces are in the already-written source.
- The scratch model that informed R1–R5 is not this crate. Its layer counts are not these measurements.
- One standard seed and eight robustness seeds are not a sweep of the medium.
- Min and Latest were indistinguishable on the treatment sequence. That does not show they would stay indistinguishable if a later layer could raise the quota.
- The crate was not published.

---

## 6. RESEEDED BEHAVIOUR

The eight seeds in §3.2 are the published tick-0 robustness set, frozen in §0. All eight passed. Distinct quota counts ranged from 3 to 4. Adoption counts ranged from 32 to 49. No seed in that set produced a single-layer run.

---

## 7. TOOLCHAIN GATES

Run on the delivered tree. `publish = false`. Nothing was published.

| gate | result |
|---|---|
| `cargo test` | 26 passed, 0 failed |
| `cargo +1.70.0 test` | 26 passed, 0 failed |
| `Cargo.lock` moved aside, then restored | sha256 `ec9dc7560d19798d456f8d81986a761215b17bbf52b22bc7fc76e25d4c982f4d` before and after |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo +1.101.0 clippy --all-targets -- -D warnings` | clean |
| `cargo fmt --check` | clean |

Section 0 remains the pre-registration text. Its sha256, recorded before the first run, is `4656db7276cdec0b239cbc5e127cba8051ba2f753983129ae8964a4387b5384e` for the file as it stood then. Later sections were appended. Section 0 was not edited.
