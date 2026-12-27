//! Voting - deterministic proportional allocation engine.
//!
//! A port of a Python engine that has since been removed from this
//! repository; its outputs survive as the golden suite in `tests/golden/`,
//! which this crate must reproduce. The algorithm is unchanged: raw
//! ballot scores are normalised to exact fractional weights, aggregated, then
//! converted into discrete slots by an STV quota phase followed by a
//! largest-remainder phase, with lexicographic tie-breaking throughout. The
//! quota is this engine's own formula, not the classical Droop quota — see
//! [`allocation::allocate_slots`] for its exact form.
//!
//! The result is not always proportional. A candidate that reaches the quota
//! takes one slot and then sits out the rest of the count, so 99 voters for A
//! and 1 for B, with 10 slots, give A 1 and B 9. The rule, and its one
//! exception, are under "Quota winners" in [`allocation::allocate_slots`].
//!
//! What the port changes is where the guarantees live. In Python, "scores are
//! non-negative" was a check run after construction, and exactness depended on
//! remembering to write `Fraction(str(score))`. Here a [`models::Score`]
//! cannot hold a negative value and is rational by construction, so those two
//! properties hold for every value in the program rather than at the points
//! someone remembered to assert them.
//!
//! What it does not change: the totals. "Normalised weights sum to one" and
//! "allocated slots sum to `n_slots`" are facts about arithmetic over a whole
//! collection, not about any single value, so they remain runtime assertions -
//! see [`allocation`].
//!
//! ```
//! use voting::models::{Candidate, Score, Voter};
//! use voting::allocation::allocate_slots;
//!
//! let voters = vec![
//!     Voter::with_scores("v1", [("A", Score::from_int(3)), ("B", Score::from_int(1))]),
//!     Voter::with_scores("v2", [("A", Score::from_int(1)), ("B", Score::from_int(3))]),
//! ];
//! let candidates = vec![Candidate::new("A"), Candidate::new("B")];
//!
//! let result = allocate_slots(&voters, &candidates, 2)?;
//! assert_eq!(result.values().sum::<u64>(), 2);
//! # Ok::<(), voting::allocation::AllocationError>(())
//! ```

pub mod allocation;
pub mod models;

pub use allocation::{
    allocate_slots, compute_aggregated_weights, compute_group_weights, normalize_voter,
    order_candidates_by_weight, AllocationError,
};
pub use models::{Candidate, Group, Score, ScoreError, Voter};

/// The README's Rust example, compiled and run as a doc test.
///
/// `cargo test` builds every Rust block in `README.md` against the crate as
/// it stands, so the first code a reader copies cannot drift from the public
/// API. Present only under `cfg(doctest)`: it adds nothing to the built crate
/// or to its rendered documentation.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
