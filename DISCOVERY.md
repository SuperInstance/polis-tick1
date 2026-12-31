# DISCOVERY — what the tick-1 run taught

This file records what was expected, what the run did, and what was left unchanged. The numbers live in `RESULTS.md`. Section 0 of that file was frozen before the first run and was not edited afterward.

---

## 1. What was expected

The redesign note said a declining medium plus a rule stack should let conflict recur under law, and that distinct quota values need the medium to trend. The pre-registered kill was structural: at least two disputes with at least one under law, at least two co-signed adoptions each answering a later dispute, and at least two distinct load-bearing layers.

The declining envelope was known in advance to be a stipulation. The stationary control existed so that a stack produced equally well without the decline would be downgraded rather than counted as a pass.

---

## 2. What the run did

The standard run met S1, S2, and S3. It recorded 43 disputes, 42 of them while a rule was already in force, and 43 co-signed adoptions. All eight robustness seeds passed. Under the frozen kill, P1-S holds.

The stack is not 43 different laws. The adopted quotas are 4, then 3, then 2, then 1, and most layers re-ratify a quota already in force: 2 layers of 4, 8 of 3, 15 of 2, and 18 of 1. Distinct depth is 4. Every one of those 43 layers was load-bearing under the ablation fold: removing any one adoption receipt changed the fold, the binding quota, or the quota sequence.

The stationary control did not reproduce the treatment. Base 2, the nearest integer to the envelope mean 1.8, produced 1 dispute and 1 layer of quota 1. Distinct counts were 1 against 4, and load-bearing counts were 1 against 43. The frozen downgrade rule requires those two counts to match. They did not. The hold is not downgraded by that rule.

The schedule control is the weaker note. The deterministic declining schedule, with no seeded noise, produced 4 distinct quota values, the same distinct count as the treatment. It produced 27 layers, not 43. The distinct-quota cadence is reachable from the schedule alone. The depth is not the same.

The constant-regeneration arm stayed at 1 dispute and 1 layer of quota 2. On this seed, removing the decline removed the second layer.

Min and Latest produced the same quota sequence on the treatment, and the same binding quota after every adoption, because the sequence never rises. Accumulation and latest-binding were not distinguishable on this run.

The published tick-0 crate still shows 1 dispute and 1 rule. Deleting that run's only adoption receipt makes the fold fail. The ablation instrument works on the published journal.

The multiplier sweep produced 20, 43, and 75 layers for multipliers 2, 3, and 4. The counts rose with the multiplier on this seed.

---

## 3. What was not changed

No kill was re-tuned. The standard-run thresholds stayed the ones written before the run. A failure would have been reported as a failure. The hold is reported with the re-ratification count beside it, so the layer count is not mistaken for distinct laws.

The declining envelope was not rewritten after the stationary control. The stationary control did not match, so there was no downgrade to apply, and there was also no reason to treat the envelope as discovered.

`polis-tick0` was not modified. The crate was not published.

Four clippy-equivalent source edits were made so the frozen warning gate could pass. They did not change the golden pins.

---

## 4. What remains open

Whether a later layer can ever raise the quota, and therefore whether Min and Latest can diverge, is not answered by this run. The treatment sequence only tightened.

Whether the same distinct-quota count appears on other schedule seeds was not swept. C2-schedule was measured on the standard seed only, as frozen.

The bulk of the stack is re-ratification. A later test could ask whether re-ratification should count as sedimentation. That question was not the frozen kill, and it was not added after the numbers were seen.
