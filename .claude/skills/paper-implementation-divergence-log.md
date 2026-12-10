---
name: paper-implementation-divergence-log
description: >
  Living record of all known divergences between the canonical distilled
  theory references (`Circle_STARKs.llm.md`, `Stwo_Whitepaper.llm.md`) and
  the production codebase. Agents MUST read this before modifying any
  theoretically-grounded component. Agents MUST update this when finding new
  divergences. Never resolve a divergence silently.
---

# Paper-Implementation Divergence Log

Last analyzed: 2026-03-05

## Canonical Theory Sources

- `.agents/papers/llm/INDEX.llm.md` — notation map and source navigation
- `.agents/papers/llm/Circle_STARKs.llm.md` — circle FFT/FRI/AIR theory anchors
- `.agents/papers/llm/Stwo_Whitepaper.llm.md` — STWO protocol/soundness/parameters

## How to Use This Log

- **Before modifying**: Search this log for the component you are modifying.
  If a divergence exists, understand it before changing anything.
- **After discovering**: Add a new entry immediately. Do not proceed without documenting.
- **Resolution**: Only a human with cryptography expertise can close a divergence
  as RESOLVED-SAFE. Agents may propose resolution, never confirm it.

## Active Divergences

### DIVERGENCE-001: Dimension Gap Handling in FRI

Paper: `.agents/papers/llm/Circle_STARKs.llm.md` —
`prot:IOP:proximity` + quotient decomposition anchors (`e:decomposition:q`,
`lem:quotient:decomposition`) require an explicit dimension-gap treatment:
`g = f - lambda * v_n` from `L_N(F)` to `L'_N(F)`.

Code: `crates/stwo/src/core/fri.rs` and `crates/stwo/src/prover/fri.rs` —
The FRI verifier has a `first_layer` / `inner_layers` / `last_layer` structure.
The circle-to-line fold (first layer) handles the J-split. There is no explicit
lambda scalar transmission in the current protocol flow. The quotient decomposition
in `crates/stwo/src/core/pcs/quotients.rs` handles the dimension gap implicitly
through the DEEP quotient construction.

Type: Intentional deviation
Risk: NEUTRAL (the constraint system ensures polynomials are in L'_N by construction
via the quotient identity; the dimension gap parameter lambda = 0 when constraint
degree is odd, which is the common case)
Status: OPEN
Notes: Verify that even-degree constraint systems correctly handle lambda != 0.

### DIVERGENCE-002: FRI Folding Order

Paper: `.agents/papers/llm/Stwo_Whitepaper.llm.md` —
`prot:cFRI:multi` / `e:cFRI:multi:folding` describe first J-split then
subsequent projection folds.

Code: `crates/stwo/src/core/fri.rs` — First layer performs circle-to-line
fold (`fold_circle`), then inner layers perform line folds. The constant
`CIRCLE_TO_LINE_FOLD_STEP` is used for the first fold. Inner layer queries are
derived by folding the original queries.

Type: Optimization (batched structure)
Risk: NEUTRAL
Status: OPEN
Notes: The mathematical operation is equivalent; the batching structure differs
from the sequential presentation in the paper.

### DIVERGENCE-003: QM31 as 4 Base Field Polynomials

Paper: `.agents/papers/llm/Circle_STARKs.llm.md` —
AIR model keeps trace polynomials in `L'_N(F_p)` while composition/challenges
use extension-field structure.

Code: Throughout `crates/stwo/src/core/pcs/` — QM31 polynomials are decomposed
into 4 base field coordinate polynomials for commitment and FRI. The composition
polynomial is split into 2 * SECURE_EXTENSION_DEGREE = 8 coordinate polynomials
(see `verify()` in `crates/stwo/src/core/verifier.rs`).

Type: Intentional deviation (efficiency)
Risk: NEUTRAL (mathematically equivalent; reduces FRI to base field operations)
Status: OPEN
Notes: This is standard practice. The `from_partial_evals` method in
`crates/stwo/src/core/fields/qm31.rs:51-57` reconstructs the combined value.

### DIVERGENCE-004: Composition Polynomial Split

Paper: `.agents/papers/llm/Stwo_Whitepaper.llm.md` —
composition and cross-domain quotient construction (`prot:STARK:IOPP`,
`e:crossdomain:quotient`) requires split handling by degree/domain.

Code: `crates/stwo/src/core/verifier.rs` — `COMPOSITION_LOG_SPLIT: u32 = 1`
is hardcoded. The split produces `2 * SECURE_EXTENSION_DEGREE` columns.
A TODO in the module notes this should be configurable.

Type: Intentional deviation (simplified)
Risk: PERFORMANCE (limits flexibility for higher-degree constraints)
Status: OPEN
Notes: The TODO acknowledges this limitation. For production stwo-cairo usage,
the current split may be sufficient.

### DIVERGENCE-005: Pairwise LogUp Column Grouping

Paper: `.agents/papers/llm/Stwo_Whitepaper.llm.md` —
logUp construction in `prot:STARK:IOPP` and related constraint equations;
implementation applies pairwise grouping optimization.

Code: `crates/constraint-framework/src/logup.rs` and
`crates/constraint-framework/src/prover/logup.rs` — LogUp implementation
groups fractions pairwise. The `Batching` type in `lib.rs:47` controls
which entries are batched together.

Type: Optimization (matches paper)
Risk: NEUTRAL
Status: RESOLVED-SAFE
Notes: Implementation matches the optimization described in the whitepaper.

### DIVERGENCE-006: Non-Transposed Merkle Tree

Paper: `.agents/papers/llm/Stwo_Whitepaper.llm.md` —
cross-domain Merkle commitments (`s:cross:domain:merkle`, `alg:merkle`).

Code: `crates/stwo/src/core/vcs_lifted/` — Uses a "lifted" Merkle tree
variant where multiple polynomials of different sizes are committed in a
single tree by lifting smaller polynomials to the largest domain size.
The `trace_lifting_log_size` and `preprocessed_lifting_log_size` parameters in
`PcsConfig` control this — the preprocessed tree (tree 0) may be lifted to a
height of its own.

Type: Intentional deviation (efficiency)
Risk: NEUTRAL (reduces number of Merkle trees and proof size)
Status: OPEN
Notes: The `vcs_lifted` module is a newer addition alongside the original `vcs`.
The Cairo verifier (`stwo_cairo_verifier/crates/verifier_core`) does not support a
preprocessed tree lifted to a height of its own, matching the
circuit prover.

### DIVERGENCE-007: Security Parameter Defaults

Paper: `.agents/papers/llm/Stwo_Whitepaper.llm.md` —
parameter/soundness targets (Section "6. Parameter Rules", `s:example:params`)
including 100-bit security regimes with ~26 grinding bits.

Code: `PcsConfig::default()` in `crates/stwo/src/core/pcs/mod.rs` — Default uses
`pow_bits: 10`, `log_blowup_factor: 1`, `n_queries: 3`. This yields
`security_bits() = 10 + 1*3 = 13` bits — far below production requirements.

Type: Intentional deviation (test defaults)
Risk: SOUNDNESS (if used in production without override)
Status: OPEN
Notes: The default config is clearly for testing. Production deployments
(e.g., stwo-cairo) must set appropriate parameters. Document this prominently.

### DIVERGENCE-008: Proof of Work Grinding Bit Limit

Paper: `.agents/papers/llm/Stwo_Whitepaper.llm.md` —
parameter guidance in Section "6. Parameter Rules" / `s:example:params`.

Code: `crates/stwo/src/prover/backend/simd/grind.rs` — TODO comment:
"support more than 32 bits." Current implementation limited to 32 PoW bits.

Type: Implementation limitation
Risk: NEUTRAL (26 < 32, so current limit is sufficient for target security)
Status: OPEN
Notes: The 32-bit limit is adequate for the 26-bit target but leaves no room
for future security parameter increases.

### DIVERGENCE-009: Poseidon2 Constants and Round Order

Paper: Poseidon2 paper (https://eprint.iacr.org/2023/323.pdf) Section 5.

Code: `crates/examples/src/poseidon/mod.rs` — Three critical TODOs:
- "Use poseidon's real constants" — placeholder constants in use
- Coefficients unverified against Section 5.3
- Round matrix may be applied in wrong order relative to paper

Type: Bug candidate
Risk: SOUNDNESS (for any system using this Poseidon2 implementation)
Status: OPEN — ESCALATION REQUIRED
Notes: This is in the examples crate, not the core prover. However, any
downstream user of this code (e.g., for a Poseidon2 hash proof) would
inherit these issues. The placeholder constants make this unsuitable for
production use.

### DIVERGENCE-010: LogUp Validation Missing in Blake Example

Code: `crates/examples/src/blake/round/constraints.rs` — TODO: "validate logup"
Code: `crates/examples/src/blake/scheduler/mod.rs` — TODO: "validate logup"

Type: Implementation gap
Risk: SOUNDNESS (for Blake example only — constraints may be under-specified)
Status: OPEN
Notes: Example code only, but users may copy patterns from examples.

### DIVERGENCE-011: Proof of Work Before the OODS Point Draw

Paper: `.agents/papers/llm/Circle_STARKs.llm.md` (`prot:IOP:proximity`, DEEP/OODS
sampling) and `.agents/papers/llm/Stwo_Whitepaper.llm.md` Section "6. Parameter
Rules" (`s:example:params`) describe a single grinding step, in the FRI query
phase. Neither describes a grind before the OODS (DEEP) point is drawn.

Code: `crates/stwo/src/core/proof_of_work.rs` — `OODS_POW_BITS = 16`, ground in
`prove_ex` and checked in `verify_ex` (`crates/stwo/src/prover/mod.rs`,
`crates/stwo/src/core/verifier.rs`), mirrored in
`stwo_cairo_verifier/crates/verifier_core/src/verifier.cairo` and in the
in-circuit verifier (`crates/stark_verifier/src/verify.rs`). The nonce travels
in `CommitmentSchemeProof::oods_proof_of_work`, declared last so the serialized
layout stays append-only.

Type: Intentional deviation (defense in depth)
Risk: NEUTRAL for completeness (an honest prover always finds a nonce);
strictly raises the cost of re-rolling the OODS challenge to search for a
favorable point.
Status: OPEN
Notes: The grind is *not* counted in `FriParams::security_bits()`, so claimed
security is unchanged and the accounting stays conservative. Prover and all
three verifiers mix the nonce at the same transcript position (immediately after
the composition commitment, before the point is drawn), so the transcript stays
byte-identical across implementations; a mismatch in that position or in
`OODS_POW_BITS` between any two of them would desync Fiat-Shamir. The 16-bit
difficulty is a global constant, independent of `FriParams::pow_bits`, and is
therefore not mixed into the channel.

### DIVERGENCE-012: Proof of Work Before Each FRI Folding Challenge

Paper: `.agents/papers/llm/Circle_STARKs.llm.md` (`prot:IOP:proximity`, the FRI
commit phase) draws each folding challenge directly after the corresponding layer
commitment; `.agents/papers/llm/Stwo_Whitepaper.llm.md` Section "6. Parameter
Rules" (`s:example:params`) describes grinding only in the FRI query phase.
Neither describes grinding in the commit phase.

Code: `FriParams::fold_pow_bits` and `FriParams::fold_rounds_pow_bits` (wrapped by
`FriConfig::fold_rounds_pow_bits`) in `crates/stwo/src/core/fri.rs`; ground in
`FriProver::commit_inner_layers` (`crates/stwo/src/prover/fri.rs`) and checked in
`FriVerifier::commit`, mirrored in `crates/stark_verifier/src/fri.rs` (`fri_commit`,
given the per-round bits by `verify`) and
`stwo_cairo_verifier/crates/verifier_core/src/fri.cairo` (`commit`). The nonces
travel in `FriProof::fold_proofs_of_work`, declared last so the serialized layout
stays append-only.

Type: Intentional deviation (defense in depth)
Risk: NEUTRAL for completeness (an honest prover always finds a nonce);
strictly raises the cost of re-rolling any folding challenge by perturbing the
layer committed before it.
Status: OPEN
Notes: Round 0 grinds `fold_pow_bits` bits, and each later round grinds its
predecessor's bits minus the predecessor's fold step, floored at 0. A round's
commit-phase error is proportional to the size of the domain it folds, so every
round keeps at least the first round's (conjectured) security (rounds floored at 0
have more); rounds whose bits reach 0 are skipped entirely (no nonce, nothing
mixed). Like DIVERGENCE-011 it is *not* counted in `FriParams::security_bits()`,
which bounds the query phase. The prover grinds, and all three verifiers verify,
the round's PoW and mix its nonce after mixing the round's layer commitment and
before drawing its folding alpha. They derive the per-round bits through the same
rule: in Rust, all from `FriParams::fold_rounds_pow_bits`; in Cairo, by an inline
port in `commit` that decrements the bits by each round's fold step, exercised
against stwo-generated grinding proofs in `fri_test.cairo`. `fold_pow_bits` is
mixed into the channel only when nonzero, so `fold_pow_bits = 0` leaves the
transcript byte-identical to configs that predate the parameter. Bounded by
`FriParams::MAX_FOLD_POW_BITS = 30` (the in-circuit PoW check handles at most 30
bits).

## Resolved Divergences

### DIVERGENCE-005 (see above)
Resolved: Pairwise LogUp grouping matches STWO distilled protocol guidance.
