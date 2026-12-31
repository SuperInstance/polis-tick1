//! The action vocabulary: every simulated act is one receipt whose
//! `action_kind` names it, and every parameter rides in the kind label as a
//! base-10 integer suffix. The fold reads the journal and needs no side
//! channel: the kind labels ARE the act's parameters, and receipts carry
//! their own verdict, so world-state is a pure fold over the ledger.
//!
//! Conventions:
//!
//! - `take-N`   an agent attempts to harvest N units from the commons.
//! - `tend-N`   an agent returns (restores) N units to the commons.
//! - `regen-N`  the medium's stipulated regeneration, N units per tick.
//!   Authored by the medium, never by an agent (the recorder is not a party).
//! - `dispute`  a conflict over the commons was declared.
//! - `propose-quota-N` / `adopt-quota-N` a rule proposal / its adoption.
//! - `witness-build` / `witness-break` an observer's trust in the actor of
//!   the immediately preceding act receipt (same tick) moved by the
//!   stipulated rates: +1 build, -4 break.
//! - `exclude-<name>` / `reinstated-<name>` standing receipts, authored by
//!   the polis (the medium's enforcement, not an agent's act); the actor
//!   field is `polis` and the kind names the affected agent.

/// One stipulated agent: a label and a greed draw range (the medium's
/// seed-side specification of the population — seeded, not emergent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AgentSpec {
    /// Stable label, also the receipt actor.
    pub name: &'static str,
    /// Lowest greedy harvest intent.
    pub greed_lo: u64,
    /// Highest greedy harvest intent (inclusive).
    pub greed_hi: u64,
    /// Standing-receipt kind when this agent is excluded.
    pub exclude_kind: &'static str,
    /// Standing-receipt kind when this agent's standing is restored.
    pub reinstate_kind: &'static str,
}

/// The stipulated population. Six agents; `dorn` is the heavy hand.
pub const AGENTS: [AgentSpec; 6] = [
    AgentSpec {
        name: "ada",
        greed_lo: 1,
        greed_hi: 2,
        exclude_kind: "exclude-ada",
        reinstate_kind: "reinstated-ada",
    },
    AgentSpec {
        name: "brin",
        greed_lo: 1,
        greed_hi: 2,
        exclude_kind: "exclude-brin",
        reinstate_kind: "reinstated-brin",
    },
    AgentSpec {
        name: "cira",
        greed_lo: 2,
        greed_hi: 5,
        exclude_kind: "exclude-cira",
        reinstate_kind: "reinstated-cira",
    },
    AgentSpec {
        name: "dorn",
        greed_lo: 3,
        greed_hi: 7,
        exclude_kind: "exclude-dorn",
        reinstate_kind: "reinstated-dorn",
    },
    AgentSpec {
        name: "eli",
        greed_lo: 1,
        greed_hi: 3,
        exclude_kind: "exclude-eli",
        reinstate_kind: "reinstated-eli",
    },
    AgentSpec {
        name: "fay",
        greed_lo: 1,
        greed_hi: 3,
        exclude_kind: "exclude-fay",
        reinstate_kind: "reinstated-fay",
    },
];

/// The medium's actor label (never an agent; the recorder is not a party).
pub const MEDIUM: &str = "medium";
/// The polis's actor label (enforcement receipts; not an agent either).
pub const POLIS: &str = "polis";

/// The index of an agent label, if it is one of the stipulated six.
pub fn agent_index(name: &str) -> Option<usize> {
    let mut i = 0;
    while i < AGENTS.len() {
        if AGENTS[i].name == name {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// The largest numeric suffix any simulated kind label carries.
///
/// The simulator only ever emits labels from the static tables below, so
/// every label it hands to the ledger is a compile-time constant: no
/// allocation, no leak, no lifetime trick. The fold, by contrast, parses
/// *any* well-formed suffix, so a hand-written or tampered journal with a
/// larger number is still read correctly (or named as malformed).
pub const MAX_SUFFIX: u64 = 15;

macro_rules! label_table {
    ($name:ident, $prefix:literal, $count:literal, [$($n:literal),*]) => {
        /// The static `<prefix>-N` labels, for N in the table.
        pub static $name: [&'static str; $count] = [$((concat!($prefix, "-", $n))),*];
    };
}

label_table!(
    TAKE_LABELS,
    "take",
    16,
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
);
label_table!(
    TEND_LABELS,
    "tend",
    16,
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
);
label_table!(
    REGEN_LABELS,
    "regen",
    16,
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
);
label_table!(
    PROPOSE_LABELS,
    "propose-quota",
    16,
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
);
label_table!(
    ADOPT_LABELS,
    "adopt-quota",
    16,
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]
);

fn label_at(table: &[&'static str], n: u64) -> Option<&'static str> {
    if n > MAX_SUFFIX {
        return None;
    }
    table.get(n as usize).copied()
}

/// The static label for a take of `n` units, if `n` is in range.
pub fn take_label(n: u64) -> Option<&'static str> {
    label_at(&TAKE_LABELS, n)
}

/// The static label for a return of `n` units, if `n` is in range.
pub fn tend_label(n: u64) -> Option<&'static str> {
    label_at(&TEND_LABELS, n)
}

/// The static label for the medium's regeneration of `n` units.
pub fn regen_label(n: u64) -> Option<&'static str> {
    label_at(&REGEN_LABELS, n)
}

/// The static label for a proposal of a quota of `n` units.
pub fn propose_label(n: u64) -> Option<&'static str> {
    label_at(&PROPOSE_LABELS, n)
}

/// The static label for the adoption of a quota of `n` units.
pub fn adopt_label(n: u64) -> Option<&'static str> {
    label_at(&ADOPT_LABELS, n)
}

/// A parsed action kind, with its integer parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Attempted harvest of N units.
    Take(u64),
    /// Returned N units.
    Tend(u64),
    /// Medium regeneration of N units.
    Regen(u64),
    /// Conflict declared over the commons.
    Dispute,
    /// A quota rule proposed at N units per agent per tick.
    ProposeQuota(u64),
    /// The quota rule N was adopted.
    AdoptQuota(u64),
    /// An observer's trust in the witnessed actor built (+1).
    WitnessBuild,
    /// An observer's trust in the witnessed actor broke (-7).
    WitnessBreak,
    /// Agent at this index was excluded.
    Exclude(usize),
    /// Agent at this index was reinstated.
    Reinstated(usize),
}

/// Parse a base-10 unsigned suffix like "take-3" into the number.
/// Integer-only: no floats, no signs.
fn parse_uint(s: &str) -> Option<u64> {
    let bytes = s.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    let mut acc: u64 = 0;
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if !c.is_ascii_digit() {
            return None;
        }
        acc = acc * 10 + u64::from(c - b'0');
        i += 1;
    }
    Some(acc)
}

/// Split "prefix-suffix" into the suffix half.
fn suffix_after<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let plen = prefix.len();
    if s.len() > plen && s.as_bytes()[..plen] == prefix.as_bytes()[..] && s.as_bytes()[plen] == b'-'
    {
        Some(&s[plen + 1..])
    } else {
        None
    }
}

/// Parse a kind label into a `Kind`.
pub fn parse_kind(kind: &str) -> Option<Kind> {
    if kind == "dispute" {
        return Some(Kind::Dispute);
    }
    if kind == "witness-build" {
        return Some(Kind::WitnessBuild);
    }
    if kind == "witness-break" {
        return Some(Kind::WitnessBreak);
    }
    if let Some(suffix) = suffix_after(kind, "take") {
        return Some(Kind::Take(parse_uint(suffix)?));
    }
    if let Some(suffix) = suffix_after(kind, "tend") {
        return Some(Kind::Tend(parse_uint(suffix)?));
    }
    if let Some(suffix) = suffix_after(kind, "regen") {
        return Some(Kind::Regen(parse_uint(suffix)?));
    }
    if let Some(suffix) = suffix_after(kind, "propose-quota") {
        return Some(Kind::ProposeQuota(parse_uint(suffix)?));
    }
    if let Some(suffix) = suffix_after(kind, "adopt-quota") {
        return Some(Kind::AdoptQuota(parse_uint(suffix)?));
    }
    for (i, spec) in AGENTS.iter().enumerate() {
        if kind == spec.exclude_kind {
            return Some(Kind::Exclude(i));
        }
        if kind == spec.reinstate_kind {
            return Some(Kind::Reinstated(i));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_emitted_shape() {
        assert_eq!(parse_kind("take-3"), Some(Kind::Take(3)));
        assert_eq!(parse_kind("tend-12"), Some(Kind::Tend(12)));
        assert_eq!(parse_kind("regen-2"), Some(Kind::Regen(2)));
        assert_eq!(parse_kind("propose-quota-5"), Some(Kind::ProposeQuota(5)));
        assert_eq!(parse_kind("adopt-quota-5"), Some(Kind::AdoptQuota(5)));
        assert_eq!(parse_kind("dispute"), Some(Kind::Dispute));
        assert_eq!(parse_kind("witness-build"), Some(Kind::WitnessBuild));
        assert_eq!(parse_kind("witness-break"), Some(Kind::WitnessBreak));
        assert_eq!(parse_kind("exclude-dorn"), Some(Kind::Exclude(3)));
        assert_eq!(parse_kind("reinstated-fay"), Some(Kind::Reinstated(5)));
    }

    #[test]
    fn rejects_malformed_labels() {
        assert_eq!(parse_kind("take-"), None);
        assert_eq!(parse_kind("take--3"), None);
        assert_eq!(parse_kind("take-3x"), None);
        assert_eq!(parse_kind("nonsense"), None);
        assert_eq!(parse_kind(""), None);
    }

    #[test]
    fn label_tables_cover_the_simulated_range() {
        for n in 0..=MAX_SUFFIX {
            assert_eq!(take_label(n), Some(format!("take-{n}").as_str()));
            assert_eq!(tend_label(n), Some(format!("tend-{n}").as_str()));
            assert_eq!(regen_label(n), Some(format!("regen-{n}").as_str()));
            assert_eq!(
                propose_label(n),
                Some(format!("propose-quota-{n}").as_str())
            );
            assert_eq!(adopt_label(n), Some(format!("adopt-quota-{n}").as_str()));
        }
        assert_eq!(take_label(MAX_SUFFIX + 1), None);
        assert_eq!(adopt_label(u64::MAX), None);
    }

    #[test]
    fn every_emitted_label_round_trips_through_the_parser() {
        for n in 0..=MAX_SUFFIX {
            assert_eq!(parse_kind(take_label(n).unwrap()), Some(Kind::Take(n)));
            assert_eq!(parse_kind(tend_label(n).unwrap()), Some(Kind::Tend(n)));
            assert_eq!(parse_kind(regen_label(n).unwrap()), Some(Kind::Regen(n)));
            assert_eq!(
                parse_kind(propose_label(n).unwrap()),
                Some(Kind::ProposeQuota(n))
            );
            assert_eq!(
                parse_kind(adopt_label(n).unwrap()),
                Some(Kind::AdoptQuota(n))
            );
        }
    }

    #[test]
    fn agent_table_is_consistent() {
        for spec in AGENTS.iter() {
            let i = agent_index(spec.name).expect("name in table");
            assert_eq!(parse_kind(spec.exclude_kind), Some(Kind::Exclude(i)));
            assert_eq!(parse_kind(spec.reinstate_kind), Some(Kind::Reinstated(i)));
            assert!(spec.greed_lo <= spec.greed_hi);
        }
    }
}
