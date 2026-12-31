//! Two runs of the same seed are byte-identical.

use polis_tick1::sim::{run, run_with_config, Config, Medium, DEFAULT_SEED, DEFAULT_TICKS};
use polis_tick1::Binding;

#[test]
fn two_runs_of_the_same_seed_are_byte_identical() {
    let a = run(DEFAULT_SEED, DEFAULT_TICKS);
    let b = run(DEFAULT_SEED, DEFAULT_TICKS);
    assert_eq!(a.ledger.to_bytes(), b.ledger.to_bytes());
    assert_eq!(a.ledger.root(), b.ledger.root());
    assert_eq!(a.world().unwrap(), b.world().unwrap());
}

#[test]
fn determinism_holds_on_the_control_arms() {
    for medium in [
        Medium::Declining,
        Medium::Stationary(2),
        Medium::Scheduled,
        Medium::Constant(6),
    ] {
        let config = Config {
            medium,
            multiplier: 3,
            binding: Binding::Min,
            ticks: DEFAULT_TICKS,
        };
        let a = run_with_config(DEFAULT_SEED, config);
        let b = run_with_config(DEFAULT_SEED, config);
        assert_eq!(a.ledger.to_bytes(), b.ledger.to_bytes());
    }
}
