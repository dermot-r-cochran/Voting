# Voting

A deterministic, invariant-preserving proportional allocation engine, in Rust.

Given voters with graded preferences over a set of candidates, it distributes a
fixed number of discrete slots between them — proportionally, reproducibly, and
without ever creating or destroying a slot along the way.

"Proportionally" has a limit worth knowing before you use it: a candidate that
wins a slot on the quota takes that one slot and then sits out the rest of the
count. [A quota winner takes one slot](#a-quota-winner-takes-one-slot) gives
the rule and two worked examples.

## The algorithm

1. **Normalisation** — each voter's raw scores become fractional weights that
   sum to exactly 1. A voter who scores every candidate zero is rejected rather
   than silently ignored. (`tests/allocation.rs::basic_normalization`,
   `tests/allocation.rs::zero_sum_ballot_is_rejected`)
2. **Aggregation** — normalised weights are summed per candidate, so the grand
   total equals the number of voters.
   (`tests/allocation.rs::conservation_invariant`)
3. **STV quota allocation** — a quota of `floor(voters / slots) + 1` — this
   engine's own formula, deliberately not the classical Droop quota — is
   computed; any candidate reaching it takes a slot, and its surplus is
   redistributed proportionally across each voter's remaining candidates.
   (`tests/allocation.rs::exact_quota_threshold`,
   `tests/allocation.rs::surplus_transfer_conserves_slots`)
4. **Largest remainder** — slots that quota allocation could not fill are
   distributed by the Hamilton method.
   (`tests/allocation.rs::no_slots_created_or_destroyed_by_rounding`)

### A quota winner takes one slot

A candidate that reaches the quota in step 3 takes one slot and leaves the
count. It wins no further slot in step 3 and takes no part in step 4, however
much support it has. Step 4 then shares the remaining slots in proportion, but
only among the candidates that have not won one.

With voters who each support a single candidate:

| Voters for each candidate | Slots | Quota | Result | Proportional shares (largest remainder) |
|---|---|---|---|---|
| A 99, B 1 | 10 | 11 | A 1, B 9 | A 10, B 0 |
| A 60, B 30, C 10 | 3 | 34 | A 1, B 2, C 0 | A 2, B 1, C 0 |

The result is neither one seat each nor proportional shares. In the first
example, one voter in a hundred decides nine slots of ten. In the second, B and
C tie for the last slot, and it goes to B by candidate id.
(`tests/allocation.rs::quota_winner_takes_one_slot_and_sits_out_the_rest`,
`tests/allocation.rs::quota_winner_sits_out_with_three_candidates`)

There is one exception. If every candidate wins a slot in step 3 and slots are
still left, those are shared among all the candidates by the largest-remainder
method, so a winner can then take more.
(`tests/allocation.rs::when_every_candidate_wins_the_leftover_slots_are_shared_by_all`)

This is how the engine works today. On 2026-12-27 the author chose to document it
for now rather than change it. If you need proportional shares, or at most one
seat each, this engine does not promise either.

Ties break lexicographically by candidate id at every stage, so the same input
always produces the same output (`tests/allocation.rs::tie_broken_by_id`).
Position in the input list never influences the result: ordering is by
accumulated weight alone (*open ordering*,
`tests/allocation.rs::open_ordering_within_group`).

Each claim above names the test that proves it, as `file::test`; the same
convention runs through the rest of this README, and `tests/docs.rs` fails if
a named test does not exist.

## The invariants

These are the point of the engine. The first three are asserted at every
phase boundary rather than assumed; the fourth is tested:

- total normalised voter weight equals the number of voters
  (`tests/allocation.rs::conservation_invariant`,
  `tests/properties.rs::normalized_weights_sum_to_exactly_one`)
- total allocated slots equals the number requested
  (`tests/allocation.rs::total_slots_conservation_various_n`,
  `tests/properties.rs::allocation_conserves_slots_and_covers_every_candidate`)
- every surplus transfer conserves total weight exactly, counting surplus
  absorbed where it has no recipient (a voter with no remaining preferences)
  (`tests/allocation.rs::surplus_absorbed_when_only_preference_wins`, which
  reaches its result only if the assert held after each transfer)
- tie-breaking is deterministic, tested by properties 2–4 rather than
  asserted (`tests/properties.rs::allocation_is_deterministic`,
  `tests/properties.rs::candidate_order_never_influences_the_result`,
  `tests/properties.rs::voter_order_never_influences_the_result`)

The asserts are `assert!`, not `debug_assert!`, and `Cargo.toml` keeps
`debug-assertions` enabled in release builds
(`tests/asserts.rs::no_invariant_check_is_a_debug_assert`,
`tests/asserts.rs::every_invariant_check_keeps_its_assert`,
`tests/asserts.rs::the_release_profile_keeps_debug_assertions`). An allocation
that silently violated conservation would be worse than one that stopped.

## Exactness

All arithmetic is exact rational (`BigRational`), never floating point.
Surplus transfer multiplies fractions repeatedly, so denominators grow — a
fixed-width numerator would overflow precisely where the arithmetic is meant to
be exact.

A `Score` cannot hold a negative value, and is rational by construction:

```rust
use voting::{allocate_slots, AllocationError, Candidate, Score, Voter};

fn main() -> Result<(), AllocationError> {
    let voters = vec![
        Voter::with_scores("v1", [("A", Score::from_int(3)), ("B", Score::from_int(1))]),
        Voter::with_scores("v2", [("A", Score::from_int(1)), ("B", Score::from_int(3))]),
    ];
    let candidates = vec![Candidate::new("A"), Candidate::new("B")];

    let result = allocate_slots(&voters, &candidates, 2)?;
    assert_eq!(result.values().sum::<u64>(), 2);
    Ok(())
}
```

`Score::from_decimal_str("0.1")` is exactly one tenth
(`tests/score.rs::decimal_str_parses_integers_and_decimals_exactly`).
`Score::from_f64` routes through the shortest decimal representation, so
ballots held as floats convert the way a reader expects rather than the way
binary doubles do
(`tests/score.rs::from_f64_uses_the_shortest_decimal_not_the_binary_expansion`).
The negative-value rejection is
`tests/score.rs::from_rational_rejects_negatives`.

## Building and testing

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

CI runs all four on every pull request; the last fails on any rustdoc warning,
a broken link between items included. `cargo test` also runs
`tests/docs.rs`, a standard-library doc check that fails if a relative link in
this README or `docs/` does not resolve, a Markdown file carries two
front-matter blocks, a count stated here (the 300 scenarios, the seven
properties) drifts from the tree, or a test cited above does not exist.

To depend on a release from another crate, pin its tag in that crate's `Cargo.toml`:

```toml
[dependencies]
voting = { git = "https://github.com/dermot-r-cochran/Voting", tag = "v0.1.0" }
```

`v0.1.0` is the first release tag, made on 18 November 2026. To pin a commit between releases, use `rev = "<commit SHA>"` in place of `tag`.

## The design note

[`docs/lot-then-vote.md`](./docs/lot-then-vote.md) is a design for a chamber
whose candidates are drawn by lot and then elected as normal; the engine
computes the second step. Nothing in the engine depends on the note.
`examples/tenure.rs` is the note's toy model of incumbency
(`cargo run --example tenure`), and the table the note draws from it is held
to what the model prints (`tests/tenure.rs::the_tenure_table_in_the_note_matches_the_model`).
The note's sizing table is held to the rule stated above it: the cube root,
a third of that, a quarter of that again
(`tests/sizing.rs::the_sizing_table_in_the_note_follows_its_rule`).

## History

This engine was originally written in Python. The Rust port landed in #3, and
the Python implementation was removed in the change that added this README —
the two produced identical allocations across 300 scenarios at the moment of
removal.

That comparison is preserved rather than discarded. `tests/golden/` holds the
scenarios together with the **Python engine's own outputs**, and
`tests/parity.rs::matches_the_python_engine_case_for_case` asserts this
implementation still reproduces them. The behaviour therefore outlived the
implementation, and any future change that alters an allocation fails there
rather than shipping quietly.

## Related

- [virtual-anthropology](https://github.com/dermot-r-cochran/virtual-anthropology) carries a companion of the design note, read against the Archipelago's governance at `the-archipelago/docs/lot-then-vote.md`.
- [star-rangers](https://github.com/dermot-r-cochran/star-rangers) names this crate on its About page as lineage: exact arithmetic, conservation at every phase boundary, a loud stop preferred to a silent error.
- How these and the author's other public repositories relate is kept in one map: [RELATED-REPOSITORIES.md](https://github.com/dermot-r-cochran/star-rangers/blob/main/RELATED-REPOSITORIES.md).

## Licence

GPL-3.0-or-later. See [`LICENSE`](./LICENSE).
