//! Shared measurement for the pre-registered tests.
//!
//! These helpers read a journal. They do not change a threshold.
//!
//! Each integration test compiles this module on its own, so a helper
//! used by only one test binary is allowed to look unused in the others.

#![allow(dead_code)]

use polis_tick1::kinds;
use polis_tick1::sim::{run_with_config, Config, Medium, Run};
use polis_tick1::world::{World, DEFAULT_RATES};
use polis_tick1::Binding;
use polis_tick1::GENESIS;
use receipt_ledger::Entry;

/// The eight robustness seeds frozen in `RESULTS.md` §0.
pub const SEEDS: [u64; 8] = [
    polis_tick1::DEFAULT_SEED,
    polis_tick1::DEFAULT_SEED.wrapping_add(1),
    polis_tick1::DEFAULT_SEED.wrapping_add(2),
    polis_tick1::DEFAULT_SEED.wrapping_add(3),
    0,
    0x2a,
    0xdead_beef_0000_0001,
    u64::MAX,
];

/// One measured run.
pub struct Measured {
    pub disputes: u64,
    pub disputes_under_law: u64,
    pub adoptions: usize,
    pub distinct_quotas: usize,
    pub load_bearing: usize,
    pub quotas: Vec<u64>,
    pub s1: bool,
    pub s2: bool,
    pub s3: bool,
    pub s4: bool,
    pub folded: bool,
}

pub fn treatment(seed: u64) -> Run {
    run_with_config(seed, Config::default())
}

pub fn measure(run: &Run) -> Measured {
    let entries = run.entries();
    let folded = run.world();
    let world = match &folded {
        Ok(w) => w.clone(),
        Err(_) => {
            return Measured {
                disputes: 0,
                disputes_under_law: 0,
                adoptions: 0,
                distinct_quotas: 0,
                load_bearing: 0,
                quotas: Vec::new(),
                s1: false,
                s2: false,
                s3: false,
                s4: false,
                folded: false,
            };
        }
    };

    let mut disputes_under_law = 0u64;
    for (i, entry) in entries.iter().enumerate() {
        if entry.receipt.action_kind == "dispute" {
            let prefix = &entries[..i];
            if let Ok(before) = World::fold_with(GENESIS, prefix, &DEFAULT_RATES, run.binding) {
                if !before.rules.is_empty() {
                    disputes_under_law += 1;
                }
            }
        }
    }

    let adoption_idx = adoption_indices(&entries);
    let s2 = s2_holds(&entries, &adoption_idx);
    let quotas: Vec<u64> = world.rules.iter().map(|layer| layer.quota).collect();
    let mut distinct = quotas.clone();
    distinct.sort_unstable();
    distinct.dedup();
    let load_bearing = load_bearing_count(run, &adoption_idx);
    let s1 = world.disputes >= 2 && disputes_under_law >= 1;
    let s3 = distinct.len() >= 2 && load_bearing == quotas.len() && quotas.len() >= 2;
    let s4 = s4_holds(&world, run.binding);

    Measured {
        disputes: world.disputes,
        disputes_under_law,
        adoptions: quotas.len(),
        distinct_quotas: distinct.len(),
        load_bearing,
        quotas,
        s1,
        s2,
        s3,
        s4,
        folded: true,
    }
}

fn adoption_indices(entries: &[Entry]) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            matches!(
                kinds::parse_kind(e.receipt.action_kind),
                Some(kinds::Kind::AdoptQuota(_))
            )
        })
        .map(|(i, _)| i)
        .collect()
}

fn s2_holds(entries: &[Entry], adoption_idx: &[usize]) -> bool {
    if adoption_idx.len() < 2 {
        return false;
    }
    let mut previous_adopt: Option<usize> = None;
    for &adopt_at in adoption_idx {
        let adopt = &entries[adopt_at].receipt;
        let Some(kinds::Kind::AdoptQuota(q)) = kinds::parse_kind(adopt.action_kind) else {
            return false;
        };
        // The co-signed proposal is the nearest earlier propose of the same quota
        // by a different agent.
        let mut proposer = None;
        for entry in entries[..adopt_at].iter().rev() {
            if let Some(kinds::Kind::ProposeQuota(pq)) =
                kinds::parse_kind(entry.receipt.action_kind)
            {
                if pq == q {
                    proposer = Some(entry.receipt.actor);
                    break;
                }
            }
        }
        if proposer != Some(adopt.actor) && proposer.is_some() {
            // co-signed
        } else {
            return false;
        }
        let dispute_after = match previous_adopt {
            None => entries[..adopt_at]
                .iter()
                .any(|e| e.receipt.action_kind == "dispute"),
            Some(prev) => entries[prev + 1..adopt_at]
                .iter()
                .any(|e| e.receipt.action_kind == "dispute"),
        };
        if !dispute_after {
            return false;
        }
        previous_adopt = Some(adopt_at);
    }
    true
}

fn load_bearing_count(run: &Run, adoption_idx: &[usize]) -> usize {
    let entries = run.entries();
    let Ok(full) = run.world() else {
        return 0;
    };
    let full_binding = full.binding_quota(run.binding);
    let full_quotas: Vec<u64> = full.rules.iter().map(|l| l.quota).collect();
    let mut count = 0usize;
    for &drop_at in adoption_idx {
        let mut ablated: Vec<Entry> = Vec::with_capacity(entries.len() - 1);
        for (i, entry) in entries.iter().enumerate() {
            if i != drop_at {
                ablated.push(*entry);
            }
        }
        match World::fold_with(GENESIS, &ablated, &DEFAULT_RATES, run.binding) {
            Err(_) => count += 1,
            Ok(w) => {
                let quotas: Vec<u64> = w.rules.iter().map(|l| l.quota).collect();
                if w.binding_quota(run.binding) != full_binding || quotas != full_quotas {
                    count += 1;
                }
            }
        }
    }
    count
}

fn s4_holds(world: &World, binding: Binding) -> bool {
    if world.rules.is_empty() {
        return false;
    }
    match binding {
        Binding::Min => world.binding_quota(binding) == world.rules.iter().map(|l| l.quota).min(),
        Binding::Latest => world.binding_quota(binding) == world.rules.last().map(|l| l.quota),
    }
}

pub fn arm(seed: u64, medium: Medium, multiplier: u64, binding: Binding) -> Run {
    run_with_config(
        seed,
        Config {
            medium,
            multiplier,
            binding,
            ticks: polis_tick1::DEFAULT_TICKS,
        },
    )
}
