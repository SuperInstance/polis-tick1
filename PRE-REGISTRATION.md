# polis-tick1 — RESULTS

**Status:** pre-registration frozen. The standard run has not been inspected.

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
