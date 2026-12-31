//! # polis-tick1
//!
//! A deterministic simulation of a small society that can quarrel more than
//! once. Six members share one pool. Every act is a receipt on a hash chain,
//! and the state of the world is a fold over that chain.
//!
//! Tick 0 could declare only one dispute, and only before any rule existed.
//! This crate lets a later shortage count as a conflict even after a rule is
//! already in force, and it keeps every adopted rule on a stack.
//!
//! The pre-registered test, the controls, and the outcome of a real run are
//! in `RESULTS.md`. A failed prediction stays in that file. It is not
//! rewritten to pass.
//!
//! ## Weak emergence
//!
//! The declining regeneration schedule is stipulated by the designer. If a
//! stationary schedule produces the same layer counts, the sedimentation
//! result is downgraded. It is not treated as a pass.
//!
//! ## Example
//!
//! ```
//! use polis_tick1::{run, DEFAULT_SEED, DEFAULT_TICKS};
//!
//! let r = run(DEFAULT_SEED, DEFAULT_TICKS);
//! let w = r.world().expect("the journal is rule-consistent by construction");
//! let again = r.world().expect("fold is pure");
//! assert_eq!(w, again);
//!
//! let twin = run(DEFAULT_SEED, DEFAULT_TICKS);
//! assert_eq!(r.ledger.to_bytes(), twin.ledger.to_bytes());
//!
//! let anchor = r.ledger.anchor();
//! assert!(r.ledger.verify(Some(&anchor)).is_ok());
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod kinds;
pub mod rng;
pub mod sim;
pub mod world;

pub use kinds::{AgentSpec, Kind, AGENTS, MEDIUM, POLIS};
pub use rng::Rng;
pub use sim::{run, run_with_config, Config, Medium, Run, DEFAULT_SEED, DEFAULT_TICKS, GENESIS};
pub use world::{Binding, FoldError, Layer, World};

/// The README is a doctest, so the outsider-facing prose cannot rot.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
