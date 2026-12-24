---
paths:
  - "crates/circuits/**"
  - "crates/circuit_common/**"
  - "crates/circuit_prover/**"
  - "crates/circuit_verifier/**"
  - "crates/cairo_verifier/**"
  - "crates/stark_verifier/**"
  - "crates/stark_verifier_examples/**"
  - "crates/circuit_serialize/**"
  - "crates/circuit_cairo_serialize/**"
  - "crates/unpacker/**"
---

# Guide: stwo-circuits (Circuit DSL & Circuit-Based Prover/Verifier)

A circuit DSL for defining arithmetic constraints via gates, a STARK prover for those
circuits, and a standalone STARK verifier. Built on the `stwo` core; depends on
**stwo-cairo** for Cairo AIR definitions and trace handling.

References: [Circle STARKs paper](https://eprint.iacr.org/2024/278),
[Cairo paper](https://eprint.iacr.org/2021/1063). For math, see the `stwo-core-guide` rule
and load the math skills in `_index.md`.

## Layout

```
crates/
  circuits/                  Circuit DSL — gates, variables, context
    src/context.rs           Circuit building context with variable management
    src/ops.rs               Arithmetic ops (add, sub, mul, div, guess)
    src/ivalue.rs            Field element abstractions (QM31, M31)
    src/blake.rs             Blake2s hashing within circuits
    src/sha256.rs            SHA-256: native reference (sha256_compress_u32, sha256_bytes, SHA256_K)
                             and the builders u32_add, sha256_schedule, sha256_rounds,
                             sha256_compress, sha256_u32s
    src/circuit.rs           Gate structs (incl. U32Add, Sha256Schedule, Sha256Rounds), Circuit
    src/simd.rs              SIMD vectorization utilities
                             (the eval!() macro: DSL for arithmetic expressions)
  circuit_common/            Shared types, preprocessing, circuit parameters
    src/finalize.rs          Circuit finalization and validation; ComponentSizes (0 rows = an
                             absent SHA-256 component), pad_context / pad_to_targets
    src/preprocessed.rs      Preprocessed columns (addresses, multiplicities, SHA-256 K limbs)
  circuit_prover/            [SOUNDNESS-CRITICAL] STARK proof generation  (pkg: circuit-prover)
    src/prover.rs            prove_circuit() — main proving entry point
    src/circuit_air/components/   [AIR-GENERATED] 14 circuit components + subroutines/
    src/witness/             Trace and interaction-trace generation (hand-written)
      components/            Per-component witness generators (incl. u32_add, sha256_schedule,
                             sha256_rounds)
      trace.rs               write_trace(): spawns a SHA-256 generator only when its id is in
                             the declared ComponentLogSizes
  circuit_verifier/          [SOUNDNESS-CRITICAL] Circuit constraint definitions and multi-proof verification
    src/components/          [AIR-GENERATED] constraint evaluators (Eq, QM31Ops, Blake*, XOR*, RangeCheck*,
                             U32Add, Sha256Schedule, Sha256Rounds)
    src/circuit_components.rs  ComponentId (14 ids, canonical order; is_optional, fixed_log_size,
                             evaluator) / N_COMPONENTS
    src/component_log_sizes.rs  ComponentLogSizes: the declared, present components and log sizes
    src/verify.rs            CircuitConfig { fri_params, component_log_sizes } (pcs_config(),
                             proof_config(), ...), verify_circuit()
    src/statement.rs         [SOUNDNESS-CRITICAL] CircuitStatement over the declared component set
    src/circuit_hash.rs      [SOUNDNESS-CRITICAL] config_words(): mandatory sizes, then mask + optional
                             sizes
    src/multiverifier.rs     Multi-proof verification circuit builder
    src/zk_blinding.rs       add_zk_blinding() — random rows that blind the witness components for ZK
  cairo_verifier/            [SOUNDNESS-CRITICAL] Cairo constraint definitions  (pkg: circuit-cairo-verifier)
    src/components/          [AIR-GENERATED] 50+ opcode/builtin evaluators + subroutines/
    src/all_components.rs    [AIR-GENERATED] Component registry
    src/verify.rs            Cairo AIR verification entry point
  stark_verifier/            [SOUNDNESS-CRITICAL] STARK proof verification  (pkg: circuits-stark-verifier)
    src/fri.rs               [SOUNDNESS-CRITICAL] FRI protocol verification
    src/oods.rs              [SOUNDNESS-CRITICAL] Out-of-domain sampling
    src/merkle.rs            [SECURITY-CRITICAL]  Blake2s Merkle authentication
    src/proof_info.rs        ProofInfo — proof-size breakdown (see Metrics); `test-utils` feature
  stark_verifier_examples/   Example verifiers and test utilities
  circuit_serialize/         Proof serialization/deserialization
  circuit_cairo_serialize/   Cairo-side serialization (11 components; panics on a present optional one)
  unpacker/                  Proof unpacking utilities
```

## Stack

| Layer | Technology | Notes |
|-------|-----------|-------|
| Language / Edition | Rust nightly, edition 2024 | let-chains; pinned per-crate in this monorepo |
| Hash function | Blake2s | Blake circuit components + Merkle commitments |
| Test runner | cargo test | `circuit-prover` and `stwo` built at opt-level 3 in the test profile |

## Key Architectural Decisions

1. **Gate-based circuit DSL** — a builder centered on `Context<Value>`, `Var`, and the
   `Gate` trait. A `Context` holds the gate list plus optional concrete `QM31` values. With
   `Value = NoValue` you build topology only; with `Value = QM31` you also compute witness
   values. `eval!(ctx, ((a) * (b)) - (c))` gives concise inline arithmetic.
2. **Gate trait** — each gate implements `check()`, `uses()`, `yields()`. Built-in gates:
   Add/Sub/Mul, PointwiseMul (per-limb QM31 mul), Eq (equality, yields nothing), Blake
   (Blake2s hash gate), Permutation (multiset equality), Output (marks a public output).
3. **Yield/use invariant & `guess()`** — soundness of the lookup argument requires every
   variable be yielded **exactly once**. `guess()` introduces an unconstrained
   prover-provided variable; `finalize_guessed_vars()` adds a trivial `x + 0 = x` gate for
   each so the single-yield invariant holds. `check_yields()` and `check_vars_used()` verify
   these invariants.
4. **Circuit components** — Eq, QM31Ops, Blake (Gate/Round/RoundSigma/G/Output), XOR
   (TripleXor32, VerifyBitwiseXor at 4/7/8/9/12 bits), RangeCheck15/16 — each with
   constraint evaluation and logup interaction. The verifier's `ComponentId`
   (`circuit_verifier/src/circuit_components.rs`) has fourteen ids, in this order: `eq`,
   `qm_31_ops`, `triple_xor`, `m_31_to_u_32`, `blake_g_gate`, `verify_bitwise_xor_8`,
   `verify_bitwise_xor_12`, `verify_bitwise_xor_4`, `verify_bitwise_xor_7`,
   `verify_bitwise_xor_9`, `range_check_16`, `u_32_add`, `sha_256_schedule`,
   `sha_256_rounds`. The last three are the SHA-256 gates (decision 10).
5. **AIR code generation** — component evaluators/subroutines in `circuit_prover/src/circuit_air/`
   and `cairo_verifier/src/` are generated by **stwo-air-infra**; manual edits are lost.
6. **Stable Rust** — all crates except `circuit-prover` and
   `circuits-stark-verifier-examples` must compile on stable (CI-enforced).
7. **Optimized test profile** — `circuit-prover` and `stwo` compile at opt-level 3 even in
   test builds to keep Blake tests fast.
8. **Finalization/preprocessing** — `Context::finalize()` constrains every constant via
   arithmetic gates derived from `u` (`finalize_constants`); the public outputs are the
   `DIGEST_N_WORDS` reserved digest words plus `u`. `circuit_common` then bridges DSL and
   prover: `pad_context()` pads each present component to a power of two (min `N_LANES=16`;
   an absent optional component stays at 0 rows, see decision 9);
   `add_zk_blinding()` (in `circuit_verifier::zk_blinding`, next to the AIR whose columns it
   blinds) injects randomness for ZK; `PreprocessedCircuit::preprocess_circuit()` builds the
   fixed preprocessed trace.
9. **Optional components ("present only when used")** — only the three SHA-256 components
   (`u32_add`, `sha256_schedule`, `sha256_rounds`) may be absent; the other eleven are always
   present. A SHA-256 component with 0 gates is *absent*:
   - `circuit_common`: its `ComponentSizes` field is 0; `padded_sizes` / `pad_context` /
     `pad_to_targets` leave it at 0 rows (no zero-wire padding); `layout_from_component_sizes`
     emits none of its preprocessed columns (the eleven others' blocks are emitted
     unconditionally); `Display` prints `absent`.
   - Presence is **declared**, not inferred: a circuit's `CircuitConfig { fri_params,
     component_log_sizes }` carries a `ComponentLogSizes` (`Vec<(ComponentId, u32)>` in
     canonical order) holding exactly its present components.
     `ComponentLogSizes::from_padded_sizes(&ComponentSizes)` puts every mandatory id in it (the
     tables with their `fixed_log_size`) and an optional id iff its padded size is non-zero;
     `contains(id)` / `get(id)` read it. The three SHA-256 ids are the only ones with
     `is_optional() == true`; `fixed_log_size()` is `Some` for the six lookup tables only (the five
     xor tables and `range_check_16`) and `None` for every circuit-sized component, mandatory or
     optional. The preprocessed layout is
     derived from the declared sizes (`CircuitConfig::preprocessed_column_log_sizes`), and
     `CircuitStatement::new` checks each present component's generated `log_size` against its
     declared size.
   - Present-only claim: an absent component has no trace, interaction or constraint
     contribution; its claimed sum is neither mixed into the channel nor put in the proof.
     `CircuitInteractionClaim::claimed_sums`, `column_log_sizes_per_tree`,
     `CircuitConfig::proof_config` and the prover's `CircuitComponents` all run over the
     declared ids, in `ComponentId` order. The prover (`prover.rs`, `witness/trace.rs`) uses
     `CircuitProver::circuit_config()`; `prepare_circuit_proof_for_circuit_verifier` takes the
     circuit's `CircuitConfig` and `prepare_circuit_proof_for_cairo_verifier` its
     `ComponentLogSizes`.
   - Circuit hash (`circuit_hash.rs::config_words(log_blowup, &component_log_sizes)`, which
     `compute_circuit_hash` uses on both sides): `log_blowup`, the mandatory log sizes, then —
     only when some optional component is present — a mask byte (bit i for the i-th optional id:
     `u32_add` 1, `sha256_schedule` 2, `sha256_rounds` 4) and the present optional log sizes,
     zero-padded to whole u32 words. Without an optional component the config is the 12 bytes of
     `log_blowup_factor` and the eleven mandatory log sizes, with no mask and no padding.
   - ZK blinding: an absent component must get no blinding rows (they would make it
     present). The SHA-256 blinding (#794) adds `u32_add_zk_blinding`,
     `sha256_schedule_zk_blinding` and `sha256_rounds_zk_blinding` to `add_zk_blinding`, each
     called only when that component is present, with canonical random u32 inputs (the SHA-256
     AIRs range-check or bit-decompose every input limb).
   - `circuit_registry`'s `LogSizes` has the three fields as `Option<u32>`, serialized only
     when present (`skip_serializing_if = "Option::is_none"`, `default`), so existing registry
     JSON is unchanged.
10. **SHA-256 gates** — three `TraceType::Gate` components in the `blake_g_gate` mould:
    every input and output word is a u32 wire read by its preprocessed address. DSL entry
    points in `circuits/src/sha256.rs`: `sha256_u32s(ctx, words, n_bytes)` (pads, chains from
    `SHA256_IV`, returns the digest), `sha256_compress(ctx, state, block)` (6 schedule + 16
    rounds + 8 add gates per block), and the per-gate builders `sha256_schedule` (8 words of
    `W` from a 16-word window), `sha256_rounds` (4 rounds, `K` selected by `group`) and
    `u32_add`; `pack_be_u32s` in `circuits/src/utils.rs` packs big-endian words. The layers:
    - DSL gates and builders: `circuits/src/{circuit,sha256,stats}.rs` (`Stats` counts
      `sha256_compressions` and one counter per gate kind).
    - Sizes, padding, preprocessed columns: `circuit_common/src/{finalize,preprocessed}.rs`
      (`pad_sha256_components` in `finalize.rs` pads the three components with zero-input gates
      via `pad_with`, reached through `pad_context`/`pad_to_targets`; the rounds block of
      `preprocessed.rs` also holds the `sha256_rounds_k_{lo,hi}_*` round-constant limb columns
      derived from `group`).
    - AIR definitions: `crates/airs/src/circuit/sha256/{bits,u32_add,schedule,rounds,consts}.rs`
      (stwo-air-infra; `bits.rs` holds the shared bit-level helpers), registered in
      `airs/src/circuit/circuit_registry.rs`, ext tables in `airs/src/circuit/ext_tables.rs`.
    - Generated evaluators `[AIR-GENERATED]`: `u_32_add.rs`, `sha_256_schedule.rs`,
      `sha_256_rounds.rs` in `circuit_verifier/src/components/` and
      `circuit_prover/src/circuit_air/components/`. The circuit emitter
      (`air_code_gen/src/circuit/component.rs`) puts `#[allow(clippy::large_unopt_stack_frames)]`
      on every generated `accumulate_constraints`, i.e. the verifier-side evaluators under
      `circuit_verifier/src/components/` and `cairo_verifier/src/components/`: the SHA evaluators
      exceed clippy's stack threshold in unoptimized builds.
    - Witness generators (hand-written): `circuit_prover/src/witness/components/
      {u32_add,sha256_schedule,sha256_rounds}.rs`, scheduled in `witness/trace.rs` only when
      the component is present; the rounds generator reads `K` from the preprocessed columns.
11. **The Cairo circuit verifier does not know the SHA components** — the generator's Cairo
    job skips them via `get_components_without_cairo_circuit_verifier()` in
    `crates/air_code_gen/src/supported_components.rs` (`u_32_add`, `sha_256_schedule`,
    `sha_256_rounds`): no `.cairo` file, no `pub mod` line, no Cairo sample evaluation.
    `stwo_cairo_verifier/crates/circuit_air` knows the eleven mandatory components only, and
    `circuit_cairo_serialize` keeps `CAIRO_N_COMPONENTS = N_MANDATORY_COMPONENTS` (11), panicking
    if an optional component is present; a proof without optional components has the claim and
    hash it expects. Adding a component to
    the circuit AIR that the Cairo verifier should not know: append it to that list.

## Metrics

The two primary metrics are **prover time** and **proof size**. Performance regressions are
blocking (Priority Contract).

**Prover time** — wall-clock of `prove_circuit()` (`circuit_prover/src/prover.rs`):
witness generation (`write_trace()`, heavily rayon/SIMD parallel, N_LANES=16) →
interaction trace (`write_interaction_trace()`) → STARK proving (`prove_ex()` from stwo).
No built-in timing; wrap with `std::time::Instant` or profile externally. Because
`circuit-prover`/`stwo` are opt-level 3 in tests, test-time measurements approximate release.

**Proof size** — measured in `u32` elements (×4 for bytes). `ProofInfo::from_config(&config)`
in `stark_verifier/src/proof_info.rs` (behind the `test-utils` feature; enable it from
`[dev-dependencies]`) computes a full breakdown without an actual proof:

| Component | Scaling |
|-----------|---------|
| `fixed` (salt, 3 roots, nonces) | constant (34 u32s) |
| `claim` | O(n_components) |
| `oods` | O(n_columns) |
| `fri_commitments` | O(log(trace_size)) |
| `fri_last_layer` | O(2^log_n_last_layer_coefs) |
| `eval_samples` | O(n_columns · n_queries) |
| `eval_auth` | O(n_queries · log(eval_domain)) |
| `fri_auth` | O(n_queries · Σ layer_depths) |
| `fri_witness` | O(n_queries · Σ 2^step) |

Per-query components dominate. Reducing `n_queries` shrinks the proof but lowers security;
increasing `fold_step` reduces FRI auth path size at the cost of larger FRI witnesses.

## SHA-256 soundness arguments and cost pins

The soundness argument of each SHA-256 component is in the doc comments of its AIR source
(`crates/airs/src/circuit/sha256/`, whose files item 10 above lists); the per-component column
counts and the proof sizes are pinned by `circuit_prover/src/sha256_cost_test.rs` (#793), and the
in-circuit verification of a SHA-256 proof is pinned by `sha256_circuit_verify_test.rs` (#795).

## Merge/Rebase conflicts in proof fixtures

Proof/fixture files (`test_data/**/*.bin`, serialized proof JSON like `cairo1_proof.json`)
are generated artifacts — a merged version is meaningless. Resolve conflicts by taking the
old (base) version rather than hand-merging; then ask the user whether to regenerate, and
only if yes regenerate (e.g. `FIX_PROOF=1`) and let regression tests confirm.
