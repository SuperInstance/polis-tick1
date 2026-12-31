//! Controls C0–C5 frozen in `RESULTS.md` §0.

mod common;

use common::{arm, measure, treatment};
use polis_tick1::sim::{Medium, DEFAULT_SEED};
use polis_tick1::Binding;

#[test]
fn c0_published_tick0_has_one_dispute_and_one_rule() {
    let run = polis_tick0::run(polis_tick0::DEFAULT_SEED, polis_tick0::DEFAULT_TICKS);
    let world = run.world().expect("published tick-0 folds");
    println!(
        "C0 tick0: disputes={} rule={:?}",
        world.disputes, world.rule
    );
    assert_eq!(world.disputes, 1, "C0: published tick-0 dispute count");
    assert!(
        world.rule.is_some(),
        "C0: published tick-0 adopted one rule"
    );
}

#[test]
fn c1_constant_medium_is_reported() {
    let run = arm(DEFAULT_SEED, Medium::Constant(6), 2, Binding::Min);
    let m = measure(&run);
    assert!(m.folded, "C1 journal folds");
    println!(
        "C1 constant-6 mult2: disputes={} layers={} distinct={} quotas={:?}",
        m.disputes, m.adoptions, m.distinct_quotas, m.quotas
    );
}

#[test]
fn c2_stationary_against_declining_treatment() {
    let treatment_m = measure(&treatment(DEFAULT_SEED));
    let stationary = measure(&arm(DEFAULT_SEED, Medium::Stationary(2), 3, Binding::Min));
    assert!(treatment_m.folded && stationary.folded);
    let matched = treatment_m.distinct_quotas == stationary.distinct_quotas
        && treatment_m.load_bearing == stationary.load_bearing;
    println!(
        "C2 stationary: distinct={} load_bearing={} quotas={:?} | treatment distinct={} load_bearing={} quotas={:?} | match={matched}",
        stationary.distinct_quotas,
        stationary.load_bearing,
        stationary.quotas,
        treatment_m.distinct_quotas,
        treatment_m.load_bearing,
        treatment_m.quotas
    );
    if matched {
        println!("C2 verdict: WEAK-EMERGENCE DOWNGRADE — stationary matches declining");
    } else {
        println!("C2 verdict: stationary does not match the declining treatment");
    }

    let scheduled = measure(&arm(DEFAULT_SEED, Medium::Scheduled, 3, Binding::Min));
    assert!(scheduled.folded);
    let schedule_match = scheduled.distinct_quotas == treatment_m.distinct_quotas;
    println!(
        "C2-schedule: distinct={} load_bearing={} quotas={:?} match_treatment_distinct={schedule_match}",
        scheduled.distinct_quotas, scheduled.load_bearing, scheduled.quotas
    );
}

#[test]
fn c3_min_against_latest() {
    let min = measure(&arm(DEFAULT_SEED, Medium::Declining, 3, Binding::Min));
    let latest = measure(&arm(DEFAULT_SEED, Medium::Declining, 3, Binding::Latest));
    assert!(min.folded && latest.folded);
    println!(
        "C3 min quotas={:?} latest quotas={:?} identical={}",
        min.quotas,
        latest.quotas,
        min.quotas == latest.quotas
    );
}

#[test]
fn c4_tick0_ablation_of_the_only_adoption_fails_to_fold() {
    let run = polis_tick0::run(polis_tick0::DEFAULT_SEED, polis_tick0::DEFAULT_TICKS);
    let entries = run.entries();
    let adopt_at: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.receipt.action_kind.starts_with("adopt-quota-"))
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        adopt_at.len(),
        1,
        "C4 expects the published run's single adoption"
    );
    let mut ablated = entries.clone();
    ablated.remove(adopt_at[0]);
    let folded = WorldFoldTick0::fold(&ablated);
    println!("C4 tick0 ablation fold: {folded:?}");
    assert!(
        folded.is_err(),
        "C4 instrument failed: the published run still folded without its only law"
    );
}

/// Local alias so the C4 fold uses the tick-0 genesis and the tick-0 auditor.
struct WorldFoldTick0;

impl WorldFoldTick0 {
    fn fold(entries: &[receipt_ledger::Entry]) -> Result<(), String> {
        polis_tick0::world::World::fold(polis_tick0::GENESIS, entries)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[test]
fn c5_multiplier_sweep_is_reported() {
    let mut layers = Vec::new();
    for mult in [2u64, 3, 4] {
        let m = measure(&arm(DEFAULT_SEED, Medium::Declining, mult, Binding::Min));
        assert!(m.folded, "C5 mult {mult} folds");
        println!(
            "C5 mult {mult}: disputes={} layers={} distinct={} quotas={:?}",
            m.disputes, m.adoptions, m.distinct_quotas, m.quotas
        );
        layers.push(m.adoptions);
    }
    let monotone = layers[0] <= layers[1] && layers[1] <= layers[2];
    println!("C5 monotone layer counts: {monotone} ({layers:?})");
}

#[test]
fn ablation_instrument_runs_on_the_treatment() {
    let run = treatment(DEFAULT_SEED);
    let m = measure(&run);
    assert!(m.folded);
    println!(
        "ablation: layers={} load_bearing={}",
        m.adoptions, m.load_bearing
    );
}
