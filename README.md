# polis-tick1 — a small society that can quarrel again

This crate runs a tiny society for 120 turns and records everything that happens. Six members share one pool of water. They take from it, they repair it, they quarrel over it, and they write rules about it. Every action is a **receipt**, and each receipt is chained to the one before it, so anyone can check the record later.

There is no hidden state. How much water is left, who is trusted, who is out, and which rules have been adopted are recomputed from the record every time they are asked for.

## What is different from the first run

The first published run could raise a quarrel only once, and only while no rule existed. After the first rule, a later shortage was invisible as a quarrel. This crate changes that:

- A shortage can be recorded as a quarrel even after a rule is already in force.
- Talks about a new rule open for each unresolved quarrel, not once for the whole run.
- Adopted rules stay on a stack. Under the main rule, the strictest adopted limit is the one that binds.
- A rule is proposed from the record of past regeneration, not from the single bad turn that caused the shortage.
- The pool's regeneration follows a declining schedule. That schedule is chosen by the designer. It is not a discovery.

## What is being asked

The pre-registered question is whether law builds up from repeated conflict:

1. Quarrels happen at least twice, and at least one of them happens while a rule is already in force.
2. At least two rules are co-signed, and each one answers a quarrel that arose after the previous rule.
3. At least two of those rules carry different limits, and each one changes the record when it is removed.

The thresholds were written down before the run. A failure is reported as a failure. The numbers are in `RESULTS.md`.

One control matters more than the others. The declining schedule is stipulated. If a stationary schedule produces the same kind of rule stack, the result is downgraded. It is not counted as a pass.

## How to run it

```text
cargo test
```

That checks the pre-registered question, the controls, the pinned output of a recorded run, and that two runs of the same seed are byte-for-byte identical.

## A short example

```
use polis_tick1::{run, DEFAULT_SEED, DEFAULT_TICKS};

let run = run(DEFAULT_SEED, DEFAULT_TICKS);
let world = run.world().expect("the record folds");
assert_eq!(world, run.world().expect("folding again gives the same world"));
assert!(run.ledger.verify(Some(&run.ledger.anchor())).is_ok());
```

## What this crate does not claim

It does not claim that a real society works this way. It does not claim that a declining schedule is something the members chose. It does not claim that a pattern which appears under a stipulated decline would also appear if the pool stayed steady. The record is there so the claim can be checked.
