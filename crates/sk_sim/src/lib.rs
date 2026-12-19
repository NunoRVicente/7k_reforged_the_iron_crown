//! Deterministic Seven Kingdoms simulation: a faithful port of the 7kaa 2.15.7 rules and AI.
//!
//! Rules for this crate are in the repository's `CLAUDE.md`. In short: no Bevy, no I/O, no time, no threads,
//! no randomness except [`rng::SimRng`], no hash-map iteration, no `std` transcendental functions.

#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

pub mod recno;
pub mod rng;
