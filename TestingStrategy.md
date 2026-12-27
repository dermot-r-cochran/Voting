# Testing Strategy

How this crate is tested and why each layer exists. The one-line version: the
invariants are the product, so they are enforced three ways — asserted at
runtime, pinned at 300 fixed points, and searched for counterexamples at
random.

## The governing principle

An allocation engine that silently violated conservation would be worse than
one that stopped. So the invariants declared in `src/allocation.rs`'s module
docs — total normalised weight = number of voters, total allocated slots =
`n_slots`, surplus conservation counting surplus absorbed where it has no
recipient, and deterministic tie-breaking — are treated as the specification,
and every layer below checks them from a different angle. (A voter with no
remaining preferences has their surplus absorbed, so the voters' own weight
can shrink in phase 1; phase 1 keeps the absorbed total and asserts that voter
weight plus absorbed equals the number of voters after every transfer.
Tie-breaking is tested by properties 2–4 below rather than asserted.)

## Layer 0 — runtime asserts that cannot be compiled away

The invariant checks in `allocation.rs` are `assert!`, not `debug_assert!`,
so no build profile can compile them out, and `Cargo.toml` keeps
`debug-assertions = true` in release as a second lock on this crate's own
builds, where a `debug_assert!` that got in would still run. Tests verify
behaviour at development time; these verify it on every real run.

Corrected 2026-11-23: this section used to credit the `Cargo.toml` setting
with stopping a downstream build profile from optimising the checks out. It
cannot. Cargo reads profiles from the root manifest of a build and ignores a
dependency's: a release build of a crate depending on `v0.1.0`, its own
release profile left at the default, compiles this one with no
`-C debug-assertions=on`. For anyone who depends on the crate, the `assert!`
is the whole guarantee.

Added the same day: `tests/asserts.rs` holds this layer to its word. It fails
if the code under `src/` uses a `debug_assert`, if any of the five checks in
`allocation.rs` no longer has a plain `assert!` (each is named by the opening
words of its panic message), or if the release profile loses the setting. It
reads the source because nothing else can see the difference: `cargo test`
builds with debug assertions on, so a check downgraded to `debug_assert!`, or
deleted, would pass every other test here.

## Layer 1 — unit and integration tests (`tests/allocation.rs`, `tests/score.rs`)

- `tests/allocation.rs`: hand-built scenarios for each algorithm phase —
  normalisation, aggregation, quota election, surplus transfer, largest
  remainder, group weights, open ordering — plus every rejection path
  (`NonPositiveSlots`, `EmptyVoters`, `EmptyCandidates`, `ZeroSumBallot`,
  `DuplicateCandidate`).
- `tests/score.rs`: the crate's only parsing surface, tested directly, because
  a parsing bug silently mis-weights a ballot rather than failing anywhere
  visible. Covers `from_decimal_str` exactness (`"0.1"` → exactly 1/10),
  lopsided forms (`"1."`, `".5"`), the rejection table, negative zero,
  `from_f64`'s shortest-decimal contract including extreme magnitudes
  (`1e300`, `1e-30`), and the error `Display` strings. The private
  exponent-expansion fallback in `src/models.rs` is unit-tested inline there
  (it is unreachable through the public API — `Display` for `f64` never emits
  exponent notation for a finite value — and a canary test fails loudly if a
  future std changes that).
- `tests/tenure.rs`: the table in `docs/lot-then-vote.md` against the toy
  model in `examples/tenure.rs`, which it includes as a module. The note
  says to read the ordering and not the digits, so the ordering of the three
  renewal rules is the strict claim and each worded cell ("about a sixth")
  is held to within a quarter of the fraction it names. Added 2026-10-26: the
  example is a binary and the doc check reads prose, so until then nothing
  failed when the model and the table parted.
- `tests/sizing.rs`: the sizing table in `docs/lot-then-vote.md` against the
  rule stated above it. The table is read out of the note, and each row is
  recomputed from its own population in exact integers: the lower house is
  the whole number nearest the cube root (checked by cubing, never by a
  floating-point root), the upper house the nearest to a third of the lower,
  the cabinet the nearest to a quarter of the upper. Nearest is how
  every row of the table already rounds. Ireland's real figures, which the
  note sets beside its row, are not checked: they are facts no tree can
  check. Added 2026-11-10: the arithmetic was right, and until then nothing
  would have failed had a row been added or edited with a slip in it.

## Layer 2 — the golden parity suite (`tests/parity.rs`)

`tests/golden/expected.txt` is the Python engine's own output on all 300
scenarios, captured 2026-07-30 immediately before that engine was deleted. It
is **behaviour-as-specification**: the agreement survives the implementation,
and any change that alters an allocation fails here rather than silently
shipping.

The consequence cuts both ways and is the suite's whole point: **a change that
intentionally alters allocations must regenerate `expected.txt` as a
deliberate, reviewed decision** — never patch individual expected lines to
make a red test green.

One standing example: the quota is `floor(n_voters / n_slots) + 1`, which is
*not* the classical Droop quota (`floor(votes / (seats + 1)) + 1`) — the
divisor differs, so phase 1 elects less eagerly. **Ruled by the author on
2026-08-24: this is deliberately the engine's own formula** — it does not
need to follow Droop exactly — so the question is settled, not open. The
golden suite pins the behaviour; the comment at the computation site in
`allocation.rs` records the ruling.

## Layer 3 — property-based tests (`tests/properties.rs`, proptest)

The golden suite pins fixed points; proptest searches the space between them
(1–6 candidates, 1–10 voters, 1–12 slots, tenth-step decimal scores, every
ballot kept non-zero-sum by construction). Seven properties, ~256 random
cases each per run:

1. allocation sums to exactly `n_slots`, every candidate present in the result
2. determinism — same input, same output
3. candidate-list order never influences the result
4. voter-list order never influences the result
5. ballot scale-freeness — multiplying scores by a positive constant changes
   nothing, because normalisation divides it out
6. `normalize_voter` weights sum to exactly 1
7. group labels never influence the result — `Group` is a label only
   (`src/models.rs`), so giving the candidates any groups, or none, leaves
   the allocation unchanged (added 2026-10-30; until then the label-only
   claim was documented but not tested)

On a proptest failure, the shrunken counterexample it prints is the bug
report; add it to `tests/allocation.rs` as a named regression case before
fixing.

## Layer 4 — the doc check (`tests/docs.rs`)

Added 2026-10-10 under the README-proof convention: every capability the
README claims names the test that proves it, as `tests/<file>.rs::<name>`,
and `tests/docs.rs` (standard library only, no new dependency) fails if a
cited test does not exist, a relative link in `README.md`, `CLAUDE.md`, this
file or `docs/` does not resolve, a Markdown file carries more than one
front-matter block, or a count stated in the prose ("300 scenarios", "seven
properties") no longer matches `tests/golden/cases.txt` or
`tests/properties.rs`. It runs under `cargo test`, so CI needs no extra step.

Added 2026-11-13: the README's Rust example is itself a doc test.
`src/lib.rs` includes `README.md` under `cfg(doctest)`, so `cargo test`
compiles and runs every Rust block in it against the crate as it stands. The
doc check above reads prose and skips fenced code, so until then the first
code a reader copies was the one thing in the README nothing proved; as first
written it used `?` outside a function and did not compile when pasted.

## CI (`.github/workflows/ci.yml`)

`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`
(unit + doc + parity + properties + the doc check) and
`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` on every PR and push to
`main`. The last was added 2026-12-27: a broken link in the rendered docs was
only a warning, and nothing in CI built them. There is no lockfile by design; the floor-pinned dependencies resolve
fresh.

## Extending

- New algorithm behaviour → a hand-built case in `tests/allocation.rs` *and*
  ask whether an existing property should now be stronger.
- New input surface → direct tests beside `tests/score.rs`'s pattern: the
  happy path, the rejection table, and the boundary values.
- Intentional behaviour change → regenerate the golden expectations in the
  same PR, with the reasoning in the commit message.
