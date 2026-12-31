//! Golden pins from a real run.
//!
//! These are the numbers the standard run actually produced, pinned so that
//! any change to the simulation's behaviour shows up as a test failure
//! rather than as a quiet drift in the reported results.
//!
//! The pins are of *derived* facts — the ledger's chain root, the digest
//! of the exported journal image, the folded world-state, the histogram of
//! action kinds — not of the source. They are not expected to survive a
//! legitimate change to the design; when the design changes on purpose,
//! the pins are re-derived from a real run and the change is recorded in
//! `RESULTS.md`.

use polis_tick1::kinds::{self, AGENTS};
use polis_tick1::sim::{run, Run, DEFAULT_SEED, DEFAULT_TICKS};
use polis_tick1::world::trust_asymmetry;
use polis_tick1::Binding;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::new();
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn standard() -> Run {
    run(DEFAULT_SEED, DEFAULT_TICKS)
}

/// The chain root: the one value a third party needs to anchor the whole
/// journal.
#[test]
fn the_chain_root_is_pinned() {
    let r = standard();
    assert_eq!(r.ledger.len(), 3493, "receipt count changed");
    assert_eq!(
        hex(&r.ledger.root()),
        "a66ebbe64103719765a7b5460852745477a2155e518c8d565fb7a6897bd6573e",
        "the chain root moved"
    );
}

/// The exported journal image, digested.
#[test]
fn the_journal_image_is_pinned() {
    let r = standard();
    let bytes = r.ledger.to_bytes();
    assert_eq!(bytes.len(), 420209, "journal image length changed");
    assert_eq!(
        hex(&receipt_ledger::Sha256::digest_parts(&[&bytes])),
        "644e4a3806d892babf4470cbd0fb0753bd13b03d361bf92ac839dafcf4f3cf24",
        "the journal image digest moved"
    );
}

/// The folded world-state at the end of the run.
#[test]
fn the_final_world_state_is_pinned() {
    let w = standard().world().expect("the standard run folds");
    assert_eq!(w.commons, 2, "the commons ended somewhere else");
    assert_eq!(w.disputes, 43, "the number of disputes changed");
    assert_eq!(w.disputes_open, 0, "an unresolved dispute remained");
    assert_eq!(w.last_dispute_tick, Some(108), "the last dispute moved");
    assert_eq!(
        w.binding_quota(Binding::Min),
        Some(1),
        "the binding quota changed"
    );
    assert_eq!(w.rules.len(), 43, "the rule stack length changed");
    assert_eq!(
        w.rules
            .iter()
            .map(|layer| (layer.tick, layer.quota))
            .collect::<Vec<_>>(),
        vec![
            (4, 4),
            (9, 4),
            (23, 3),
            (24, 3),
            (25, 3),
            (26, 3),
            (28, 3),
            (29, 3),
            (31, 3),
            (32, 3),
            (37, 2),
            (38, 2),
            (39, 2),
            (41, 2),
            (43, 2),
            (44, 2),
            (45, 2),
            (49, 2),
            (50, 2),
            (51, 2),
            (52, 2),
            (53, 2),
            (54, 2),
            (55, 2),
            (56, 2),
            (57, 1),
            (58, 1),
            (59, 1),
            (65, 1),
            (66, 1),
            (69, 1),
            (73, 1),
            (81, 1),
            (97, 1),
            (98, 1),
            (100, 1),
            (101, 1),
            (102, 1),
            (103, 1),
            (105, 1),
            (106, 1),
            (107, 1),
            (109, 1),
        ],
        "the adopted layer stack changed"
    );
    assert_eq!(w.total_taken_units, 256, "total taken units changed");
    assert_eq!(w.accepted_takes, 153, "accepted take count changed");
    assert_eq!(w.total_refusals, 214, "refusal count changed");
    assert_eq!(w.refusals_under_rule, 99, "refusals under the rule changed");
    assert_eq!(
        w.infeasible_refusals, 76,
        "infeasible refusal count changed"
    );
    assert_eq!(w.floor_hits, 300, "trust floor hits changed");
    assert_eq!(w.cap_hits, 0, "trust cap hits changed");
    assert_eq!(w.regen_sum, 247, "regen sum changed");
    assert_eq!(w.regen_count, 120, "regen count changed");
    assert_eq!(w.mean_regen(), 2, "running-mean regen changed");
    assert_eq!(
        w.trust_in_array(),
        [10, 40, 5, 15, 5, 10],
        "directed trust changed"
    );
    assert_eq!(w.excluded, [true, true, true, false, true, true]);
    assert_eq!(
        w.trust,
        [
            [12, 8, 1, 3, 1, 2],
            [2, 12, 1, 3, 1, 2],
            [2, 8, 12, 3, 1, 2],
            [2, 8, 1, 12, 1, 2],
            [2, 8, 1, 3, 12, 2],
            [2, 8, 1, 3, 1, 12],
        ],
        "the trust matrix changed"
    );
}

/// The histogram of action kinds — the shape of the run.
#[test]
fn the_action_histogram_is_pinned() {
    let r = standard();
    let mut counts = std::collections::BTreeMap::new();
    for e in r.ledger.iter() {
        *counts
            .entry(e.receipt.action_kind.to_string())
            .or_insert(0u64) += 1;
    }
    let expected: Vec<(&str, u64)> = vec![
        ("adopt-quota-1", 18),
        ("adopt-quota-2", 15),
        ("adopt-quota-3", 8),
        ("adopt-quota-4", 2),
        ("dispute", 43),
        ("exclude-ada", 4),
        ("exclude-brin", 2),
        ("exclude-cira", 9),
        ("exclude-dorn", 9),
        ("exclude-eli", 6),
        ("exclude-fay", 7),
        ("propose-quota-1", 18),
        ("propose-quota-2", 15),
        ("propose-quota-3", 8),
        ("propose-quota-4", 2),
        ("regen-0", 50),
        ("regen-1", 28),
        ("regen-2", 5),
        ("regen-3", 6),
        ("regen-4", 6),
        ("regen-5", 9),
        ("regen-6", 3),
        ("regen-7", 3),
        ("regen-8", 7),
        ("regen-9", 3),
        ("reinstated-ada", 3),
        ("reinstated-brin", 1),
        ("reinstated-cira", 8),
        ("reinstated-dorn", 9),
        ("reinstated-eli", 5),
        ("reinstated-fay", 6),
        ("take-1", 138),
        ("take-2", 123),
        ("take-3", 69),
        ("take-4", 16),
        ("take-5", 11),
        ("take-6", 4),
        ("take-7", 6),
        ("tend-1", 31),
        ("tend-2", 84),
        ("tend-3", 103),
        ("tend-4", 70),
        ("tend-5", 65),
        ("witness-break", 690),
        ("witness-build", 1765),
    ];
    let actual: Vec<(String, u64)> = counts.into_iter().collect::<Vec<(String, u64)>>();
    let actual_pairs: Vec<(&str, u64)> = actual.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    assert_eq!(actual_pairs, expected, "the action histogram changed");
}

/// The measured trust dynamics.
#[test]
fn the_trust_dynamics_are_pinned() {
    let w = standard().world().expect("the standard run folds");
    let a = trust_asymmetry(&w);
    assert_eq!(a.build_steps, 1765, "build steps changed");
    assert_eq!(a.break_steps, 635, "break steps changed");
    assert_eq!(a.up_units, 1765, "up units changed");
    assert_eq!(a.down_units, 2040, "down units changed");
    assert_eq!(a.recoveries, 195, "recoveries changed");
    assert_eq!(a.rebuild_steps, 1040, "rebuild steps changed");
    assert_eq!(a.unrecovered, 20, "unrecovered breaks changed");
}

/// The golden pins must not drift from the kind vocabulary.
#[test]
fn the_pins_cover_every_emitted_kind() {
    let r = standard();
    let mut seen = std::collections::BTreeSet::new();
    for e in r.ledger.iter() {
        seen.insert(e.receipt.action_kind.to_string());
    }
    for kind in &seen {
        assert!(
            kinds::parse_kind(kind).is_some(),
            "the run emitted a kind the vocabulary cannot parse: {kind}"
        );
    }
    let mut excluded = std::collections::BTreeSet::new();
    let mut reinstated = std::collections::BTreeSet::new();
    for e in r.ledger.iter() {
        for spec in AGENTS.iter() {
            if e.receipt.action_kind == spec.exclude_kind {
                excluded.insert(spec.name);
            }
            if e.receipt.action_kind == spec.reinstate_kind {
                reinstated.insert(spec.name);
            }
        }
    }
    assert!(!excluded.is_empty(), "no exclusions in the pinned run");
    assert!(
        !reinstated.is_empty(),
        "no reinstatements in the pinned run"
    );
}
