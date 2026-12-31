//! Pre-registered P1-S, measured on the standard run and the eight seeds.
//!
//! The thresholds are the ones frozen in `RESULTS.md` §0. This test reports
//! the verdict. It does not rewrite a threshold if the prediction fails.

mod common;

use common::{measure, treatment, SEEDS};
use polis_tick1::sim::{DEFAULT_SEED, DEFAULT_TICKS};

#[test]
fn p1s_standard_run_is_measured_against_the_frozen_kill() {
    let run = treatment(DEFAULT_SEED);
    assert_eq!(run.ticks, DEFAULT_TICKS);
    let m = measure(&run);
    assert!(m.folded, "the standard journal must fold");
    println!(
        "P1-S standard: disputes={} under_law={} adoptions={} distinct={} load_bearing={} quotas={:?} S1={} S2={} S3={} S4={}",
        m.disputes,
        m.disputes_under_law,
        m.adoptions,
        m.distinct_quotas,
        m.load_bearing,
        m.quotas,
        m.s1,
        m.s2,
        m.s3,
        m.s4
    );

    let mut robust_fail = 0usize;
    for seed in SEEDS {
        let rm = measure(&treatment(seed));
        let pass = rm.folded && rm.s1 && rm.s2 && rm.s3;
        if !pass {
            robust_fail += 1;
        }
        println!(
            "P1-S seed {seed:#x}: disputes={} under_law={} adoptions={} distinct={} load_bearing={} quotas={:?} pass={pass}",
            rm.disputes, rm.disputes_under_law, rm.adoptions, rm.distinct_quotas, rm.load_bearing, rm.quotas
        );
    }

    let standard_fail = !(m.s1 && m.s2 && m.s3);
    let falsified = standard_fail && robust_fail >= 2;
    println!(
        "P1-S verdict: {} (standard_fail={standard_fail}, robustness_failures={robust_fail}/8)",
        if falsified { "FALSIFIED" } else { "HOLDS" }
    );
    // The kill is recorded, not re-tuned. A falsified prediction is still a
    // completed measurement, so this test does not demand that P1-S hold.
    assert!(robust_fail <= 8);
}
