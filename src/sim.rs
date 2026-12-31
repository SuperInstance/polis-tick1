//! The tick protocol: how the stipulated medium produces receipts, tick by
//! tick, with the world-state folded fresh from the journal at every tick.
//!
//! The simulator keeps NO world-state of its own. The only mutable things
//! it has are the ledger and the random stream; every decision it makes is
//! a function of (a fresh fold of the journal, an integer draw from the
//! stream, the stipulated micro-rules). There is no path to an effect
//! outside the journal — not by discipline, but by construction.
//!
//! Per tick `t`:
//!
//! 1. **Fold.** The journal is folded into a [`World`]. The fold is
//!    authoritative: it also audits every receipt against the stipulated
//!    rules, so a decision made against a stale world would be caught.
//! 2. **Enforcement.** The polis reads the fold and (as a discretionary,
//!    receipted act) excludes an agent whose every incoming trust edge has
//!    been dropped; an excluded agent that has banked enough receipted
//!    reparation is stood again.
//! 3. **Regeneration.** The medium regenerates the commons, inside the
//!    stipulated schedule. The receipt is authored by the medium, never by
//!    an agent.
//! 4. **Rule negotiation.** While a dispute stands unresolved, one agent
//!    proposes a quota and a *different* agent co-signs the adoption.
//! 5. **Acts.** Each agent in fixed order acts: an excluded agent tenders
//!    labour (reparation, with occasional defection attempts that are
//!    refused `Rung`), another tends or draws a greedy intent, which is
//!    refused `Budget` when it exceeds the binding quota and
//!    `Infeasible` when the commons cannot cover it.
//! 6. **Witnesses.** Every act that carries a judgment gets one witness
//!    receipt from each of the other agents, at the stipulated rates.
//! 7. **Dispute.** A draw refused for want of stock is a conflict over the
//!    shared resource, and the polis records the dispute — *including*
//!    while a rule is already in force. That is the change that lets
//!    conflict recur under law.

use honest_core::{Cert, Refusal, Value, Verdict, WhereMeasured};
use receipt_ledger::{payload_sha256, Entry, Hlc, Ledger, Receipt};

use crate::kinds::{self, AGENTS, MEDIUM, POLIS};
use crate::rng::Rng;
use crate::world::{trust_event_for, Binding, Rates, TrustEvent, World, N, REPAIR_GOAL};

/// The stipulated seed (tick 0's initial condition, declared not grown).
pub const DEFAULT_SEED: u64 = 0x7010_0000_0000_0001;
/// The number of ticks a standard run plays.
///
/// The tick-1 budget is 120 ticks: 60 already produces at least two
/// layers, and 120 gives the declining envelope room to expose the
/// whole range of quotas it implies.
pub const DEFAULT_TICKS: u64 = 120;
/// Tend receipts since a dispute needed for co-signed adoption.
pub const CONSENT_TENDS: u64 = 3;
/// Stock below which adoption is forced (emergency).
pub const EMERGENCY_STOCK: i64 = 6;
/// The quota ceiling: the size of the rule menu.
pub const QUOTA_MAX: u64 = 8;
/// The multiplier in the quota derivation `mean_regen * mult / N`.
///
/// Tick-0 used 2. Tick-1 uses 3 as its treatment value and sweeps
/// {2, 3, 4} as control C5.
pub const QUOTA_MULTIPLIER: u64 = 3;
/// The regeneration the medium starts from, before the decline.
pub const ENVELOPE_R0: u64 = 8;
/// How many ticks one unit of decline takes.
pub const ENVELOPE_K: u64 = 6;

/// The genesis declaration: the seeded initial conditions.
///
/// The commons is *scarce by stipulation*: the medium regenerates less
/// than the six agents greedily want, so the stock runs down unless law
/// restrains it. That scarcity is what makes a conflict possible at all.
/// `regen=6` is the **baseline** regeneration of the constant-medium
/// control; the treatment medium draws its own per-tick regeneration
/// inside its stipulated schedule.
pub const GENESIS: &[u8] = b"polis-tick1/v1|stock=20|regen=6|cap=20";

/// The medium's schedule: the rule the world regenerates by.
///
/// The treatment arm is [`Medium::Declining`] — a *secular* trend, which
/// is what makes distinct layers possible at all. The other arms are the
/// controls that say how much of the result is the trend and how much is
/// the constitution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medium {
    /// The treatment: the seeded stream's noise inside a secularly
    /// declining envelope, `max(0, R0 - t/K)`.
    Declining,
    /// Control: the same noise, no trend — a stationary medium.
    Stationary(u64),
    /// Control: the declining envelope with a *deterministic* noise cycle
    /// of the same mean and variance, so the schedule replaces the draw.
    Scheduled,
    /// Control: a constant regeneration every tick (tick-0's medium).
    Constant(u64),
}

impl Medium {
    /// The regeneration this medium produces on tick `t`.
    ///
    /// Integer-only throughout: the noise is drawn from {-1, 0, +1} and
    /// the envelope is integer division.
    pub fn regen_at(&self, t: u64, rng: &mut Rng) -> u64 {
        match *self {
            Medium::Declining => {
                let noise = rng.below(3) as i64 - 1;
                (envelope(t) as i64 + noise).max(0) as u64
            }
            Medium::Stationary(base) => {
                let noise = rng.below(3) as i64 - 1;
                (base as i64 + noise).max(0) as u64
            }
            Medium::Scheduled => {
                // A period-3 cycle over {-1, 0, +1}: the same mean (zero)
                // and the same variance as the drawn noise, with no
                // randomness at all.
                let noise = match t % 3 {
                    0 => 0i64,
                    1 => -1,
                    _ => 1,
                };
                (envelope(t) as i64 + noise).max(0) as u64
            }
            Medium::Constant(rate) => rate,
        }
    }
}

/// The declining envelope: the medium's regeneration before noise.
pub const fn envelope(t: u64) -> u64 {
    let steps = t / ENVELOPE_K;
    ENVELOPE_R0.saturating_sub(steps)
}

/// The stipulations a run is played under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// The medium's schedule.
    pub medium: Medium,
    /// The multiplier in the quota derivation.
    pub multiplier: u64,
    /// Which adopted layer binds.
    pub binding: Binding,
    /// How many ticks to play.
    pub ticks: u64,
}

impl Default for Config {
    /// The treatment configuration: declining medium, multiplier 3, every
    /// layer binding.
    fn default() -> Self {
        Self {
            medium: Medium::Declining,
            multiplier: QUOTA_MULTIPLIER,
            binding: Binding::Min,
            ticks: DEFAULT_TICKS,
        }
    }
}

/// A completed run: the journal IS the run.
#[derive(Clone, Debug)]
pub struct Run {
    /// The receipt journal (the run's only artifact).
    pub ledger: Ledger,
    /// The stipulated seed.
    pub seed: u64,
    /// The number of ticks played.
    pub ticks: u64,
    /// The trust rates the run was played at.
    pub rates: Rates,
    /// Which adopted layer binds.
    pub binding: Binding,
    /// The stipulations the run was played under.
    pub config: Config,
}

impl Run {
    /// Fold the journal into the world-state (pure; recomputable by
    /// anyone).
    pub fn world(&self) -> Result<World, crate::world::FoldError> {
        World::fold_with(GENESIS, &self.entries(), &self.rates, self.binding)
    }

    /// The run's receipts in order.
    pub fn receipts(&self) -> Vec<Receipt> {
        self.ledger.iter().map(|e| e.receipt).collect()
    }

    /// The run's journal entries in order.
    pub fn entries(&self) -> Vec<Entry> {
        self.ledger.iter().copied().collect()
    }
}

/// Run the polis from tick 0 to `ticks` with the given seed, under the
/// treatment stipulations.
pub fn run(seed: u64, ticks: u64) -> Run {
    let config = Config {
        ticks,
        ..Config::default()
    };
    run_with_config(seed, config)
}

/// Run the polis at the given trust rates.
pub fn run_with_rates(seed: u64, ticks: u64, rates: Rates) -> Run {
    let config = Config {
        ticks,
        binding: Binding::Min,
        ..Config::default()
    };
    let mut r = run_with_config(seed, config);
    r.rates = rates;
    r
}

/// Run the polis under the given stipulations.
pub fn run_with_config(seed: u64, config: Config) -> Run {
    let mut ledger = Ledger::with_genesis(GENESIS);
    let mut rng = Rng::new(seed);
    let rates = crate::world::DEFAULT_RATES;

    for t in 0..config.ticks {
        // The world-state, folded fresh from the journal. Nothing else.
        let w = fold_now(&ledger, &rates, config.binding);

        // One logical clock for the whole tick: every receipt of this tick
        // gets a distinct logical counter.
        let mut clock = Clock {
            tick: t,
            counter: 0,
        };

        // 2. Enforcement: exclusion and reinstatement, read off the fold.
        enforce(&mut ledger, &w, &mut clock);

        // 3. Regeneration: the medium's own act, never an agent's.
        let regen = config.medium.regen_at(t, &mut rng);
        let regen_label = kinds::regen_label(regen).expect("regen within label range");
        push(
            &mut ledger,
            MEDIUM,
            regen_label,
            Verdict::Accept,
            &mut clock,
            None,
            &regen_payload(t),
        );

        // 4. Rule negotiation, while a dispute stands unresolved.
        negotiate(&mut ledger, &w, &mut clock, config);

        // 5./6./7. Acts, witnesses, and the dispute a conflict declares.
        for (i, spec) in AGENTS.iter().enumerate() {
            let world = fold_now(&ledger, &rates, config.binding);

            let (kind_label, verdict) = decide(&world, i, &mut rng, config.binding);
            let accepted = verdict.accepted();

            push(
                &mut ledger,
                spec.name,
                kind_label,
                verdict,
                &mut clock,
                Some(WhereMeasured::channel_only(t as u32)),
                &act_payload(kind_label, spec.name, t),
            );

            // 6. Witnesses of this act, in fixed observer order.
            let act_kind = kinds::parse_kind(kind_label).expect("the sim emits valid kinds");
            if let Some(event) = trust_event_for(act_kind, verdict) {
                let label = match event {
                    TrustEvent::Build => "witness-build",
                    TrustEvent::Break => "witness-break",
                };
                for (j, other) in AGENTS.iter().enumerate() {
                    if j == i {
                        continue;
                    }
                    push(
                        &mut ledger,
                        other.name,
                        label,
                        Verdict::Accept,
                        &mut clock,
                        None,
                        &witness_payload(label, other.name, spec.name, t),
                    );
                }
            }

            // 7. A draw refused for want of stock is a conflict over the
            //    shared resource. The polis records it — and it records it
            //    whether or not a rule is already in force. That is the
            //    whole point: conflict must be able to recur *under* law,
            //    or law can never sediment.
            if !accepted
                && verdict.refusal() == Some(Refusal::Infeasible)
                && world.disputes_open == 0
            {
                push(
                    &mut ledger,
                    POLIS,
                    "dispute",
                    Verdict::Accept,
                    &mut clock,
                    None,
                    &dispute_payload(spec.name, t),
                );
            }
        }
    }

    Run {
        ledger,
        seed,
        ticks: config.ticks,
        rates,
        binding: config.binding,
        config,
    }
}

/// Fold the journal as it stands.
fn fold_now(ledger: &Ledger, rates: &Rates, binding: Binding) -> World {
    World::fold_with(
        GENESIS,
        &ledger.iter().copied().collect::<Vec<_>>(),
        rates,
        binding,
    )
    .expect("the journal is always rule-consistent by construction")
}

/// The polis's discretionary enforcement, read off the folded world.
///
/// Exclusion follows the constitution's own criterion: an agent is
/// excluded when *every* incoming trust edge has been dropped to the
/// floor — not because a single violation tripped a threshold, but
/// because nobody trusts it any more. Reinstatement follows from
/// receipted reparation, and the fold checks that the reparation was
/// really banked.
fn enforce(ledger: &mut Ledger, w: &World, clock: &mut Clock) {
    for (i, spec) in AGENTS.iter().enumerate() {
        if !w.excluded[i] && w.violations_since_standing[i] >= 1 && w.all_edges_dropped(i) {
            push(
                ledger,
                POLIS,
                spec.exclude_kind,
                Verdict::Accept,
                clock,
                None,
                &standing_payload(spec.exclude_kind, clock.tick),
            );
        } else if w.excluded[i] && w.repair_since_exclusion[i] >= REPAIR_GOAL {
            push(
                ledger,
                POLIS,
                spec.reinstate_kind,
                Verdict::Accept,
                clock,
                None,
                &standing_payload(spec.reinstate_kind, clock.tick),
            );
        }
    }
}

/// Rule negotiation while a dispute stands unresolved.
///
/// The guard is the *unresolved* count, not the run's whole dispute
/// census: a conflict that has already been answered by an adoption does
/// not block the next conflict from being answered, and a rule already in
/// force does not stop the polis from making a second one.
fn negotiate(ledger: &mut Ledger, w: &World, clock: &mut Clock, config: Config) {
    if w.disputes_open == 0 {
        return;
    }
    let consent = w.tends_since_dispute;
    if consent < CONSENT_TENDS && w.commons >= EMERGENCY_STOCK {
        return;
    }
    let entries: Vec<Entry> = ledger.iter().copied().collect();
    let (proposer, cosigner) = top_two_tenders(&entries);
    let quota = propose_quota(w, config.multiplier);
    let propose = kinds::propose_label(quota).expect("quota within label range");
    let adopt = kinds::adopt_label(quota).expect("quota within label range");
    push(
        ledger,
        AGENTS[proposer].name,
        propose,
        Verdict::Accept,
        clock,
        None,
        &rule_payload("propose", quota, clock.tick),
    );
    push(
        ledger,
        AGENTS[cosigner].name,
        adopt,
        Verdict::Accept,
        clock,
        None,
        &rule_payload("adopt", quota, clock.tick),
    );
}

/// The quota a proposer puts forward: the per-agent share of the medium's
/// regeneration the commons can bear.
///
/// The proposer reads the **journal's running mean** of realised
/// regeneration, not the medium's value on this tick and not the
/// crisis-moment value: law must read the record, not the emergency.
/// A law derived from the emergency is systematically the tightest quota
/// available, because the emergency is what made the draw fail.
fn propose_quota(w: &World, multiplier: u64) -> u64 {
    (w.mean_regen() * multiplier / N as u64).clamp(1, QUOTA_MAX)
}

/// The agent with the most tend receipts, and a second, different agent.
///
/// The leader is the most-tending agent; the earliest index wins a tie.
/// The second is *not* the runner-up by tender count: the scan takes the
/// most-tended agent preceding the leader in index order — often, though
/// not always, the first non-leader in index order — or, when the leader
/// is the first agent, the agent just after it. All the second has to be
/// is a different agent, so the adoption is genuinely co-signed.
fn top_two_tenders(entries: &[Entry]) -> (usize, usize) {
    let mut counts = [0u64; N];
    for e in entries {
        if let Some(kinds::Kind::Tend(_)) = kinds::parse_kind(e.receipt.action_kind) {
            if e.receipt.verdict.accepted() {
                if let Some(i) = kinds::agent_index(e.receipt.actor) {
                    counts[i] += 1;
                }
            }
        }
    }
    let mut first = 0;
    let mut second = N;
    for i in 0..N {
        if counts[i] > counts[first] {
            second = first;
            first = i;
        } else if i != first && second == N {
            second = i;
        }
    }
    if second == N {
        second = (first + 1) % N;
    }
    (first, second)
}

/// One agent's act for this tick, given the folded world.
///
/// The refusal order is the constitution's order: standing first (an
/// excluded agent may not draw at all), then the law (a draw above the
/// binding quota), then the facts of the medium (a draw the commons
/// cannot cover).
fn decide(w: &World, i: usize, rng: &mut Rng, binding: Binding) -> (&'static str, Verdict) {
    let spec = AGENTS[i];
    if w.excluded[i] {
        if rng.below(6) == 0 {
            // Defection attempt: refused Rung, receipted like any act.
            let n = rng.range(1, 3);
            let label = kinds::take_label(n).expect("take within label range");
            (label, Verdict::refuse(Refusal::Rung))
        } else {
            // Reparation: the redemption path, receipted.
            let n = rng.range(2, 5);
            let label = kinds::tend_label(n).expect("tend within label range");
            (label, Verdict::Accept)
        }
    } else if rng.below(4) == 0 {
        // Tendering labour to the shared project.
        let n = rng.range(1, 3);
        let label = kinds::tend_label(n).expect("tend within label range");
        (label, Verdict::Accept)
    } else {
        // A greedy draw.
        let g = rng.range(spec.greed_lo, spec.greed_hi);
        let label = kinds::take_label(g).expect("take within label range");
        if let Some(q) = w.binding_quota(binding) {
            if g > q {
                // Over quota: the law refuses.
                return (
                    label,
                    Verdict::refuse_with(
                        Refusal::Budget,
                        Cert::new("quota", "units", Value::int(q as i64)),
                    ),
                );
            }
        }
        if g as i64 > w.commons {
            // The commons cannot cover it.
            return (label, Verdict::refuse(Refusal::Infeasible));
        }
        (label, Verdict::Accept)
    }
}

/// The logical clock of one tick: the tick number, and the counter that
/// gives every receipt within the tick a distinct logical timestamp.
struct Clock {
    /// The tick being played.
    tick: u64,
    /// The number of receipts already written in this tick.
    counter: u16,
}

fn push(
    ledger: &mut Ledger,
    actor: &'static str,
    kind: &'static str,
    verdict: Verdict,
    clock: &mut Clock,
    locus: Option<WhereMeasured>,
    payload: &[u8],
) {
    let ts = Hlc::new(clock.tick, clock.counter)
        .expect("the tick fits the clock")
        .0;
    clock.counter += 1;
    let receipt = Receipt::new(actor, kind, payload_sha256(payload), verdict, ts, locus);
    ledger
        .push(receipt)
        .expect("labels are non-empty by construction");
}

// ---- payload bytes (recorded as digests; the fold never needs them) ----

fn regen_payload(t: u64) -> Vec<u8> {
    format!("regen|medium|t{t}").into_bytes()
}

fn standing_payload(kind: &str, t: u64) -> Vec<u8> {
    format!("{kind}|polis|t{t}").into_bytes()
}

fn rule_payload(verb: &str, quota: u64, t: u64) -> Vec<u8> {
    format!("{verb}-quota|{quota}|t{t}").into_bytes()
}

fn act_payload(kind: &str, actor: &str, t: u64) -> Vec<u8> {
    format!("{kind}|{actor}|t{t}").into_bytes()
}

fn witness_payload(label: &str, observer: &str, acted: &str, t: u64) -> Vec<u8> {
    format!("{label}|{observer}->{acted}|t{t}").into_bytes()
}

fn dispute_payload(actor: &str, t: u64) -> Vec<u8> {
    format!("dispute|{actor}|t{t}").into_bytes()
}
