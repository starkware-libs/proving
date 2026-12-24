//! In-circuit verification of a SHA-256 proof: the multiverifier circuit
//! built for the proof's shape, with the three SHA-256 components present.

use circuit_verifier::circuit_claim::column_log_sizes_per_tree;
use circuit_verifier::circuit_components::ComponentId;
use circuit_verifier::circuit_hash::config_words;
use circuit_verifier::multiverifier::{
    CircuitVerifierInput, build_multiverifier_circuit, shared_config,
};
use circuit_verifier::verify::{CircuitConfig, verify_circuit};
use circuits::context::FinalizedContext;
use circuits::stats::Stats;
use expect_test::expect;
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;

use crate::prover::CircuitProver;
use crate::prover::test::{build_blake_g_gate_context, circuit_verify};
use crate::test_utils::{
    assert_rejected_by_shape_check, build_sha256_context, preprocessed_root_from_proof,
    prove_for_circuit_verifier, with_component,
};

/// The number of preprocessed, trace and interaction columns of the proof of `prover`'s
/// circuit.
fn n_columns(prover: &CircuitProver<Blake2sMerkleChannel>) -> [usize; 3] {
    let preprocessed_column_log_sizes =
        prover.preprocessed_circuit().preprocessed_trace.log_sizes();
    let [trace, interaction] =
        column_log_sizes_per_tree(&prover.circuit_config().component_log_sizes);
    [preprocessed_column_log_sizes.len(), trace.len(), interaction.len()]
}

/// Proves `context`'s circuit, then builds the multiverifier circuit for the proof's shape on
/// the proof and asserts it is satisfied. Returns the proof's preprocessed root and column
/// counts and the verifier circuit's `Stats`.
fn prove_and_circuit_verify(mut context: FinalizedContext<QM31>) -> ([u32; 8], [usize; 3], Stats) {
    context.validate_circuit();
    let prover = CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
    let circuit_proof = prover.prove_circuit(context.values()).unwrap();
    let preprocessed_root = preprocessed_root_from_proof(&circuit_proof);
    let n_columns = n_columns(&prover);

    let verifier_context =
        circuit_verify(circuit_proof, prover.preprocessed_circuit(), preprocessed_root);
    verifier_context.validate_circuit();
    (preprocessed_root, n_columns, verifier_context.context.stats)
}

/// The verifier circuit of a one-block SHA-256 ("abc") proof, against the verifier circuit of
/// the `blake_g_gate` proof (no SHA-256 component) as the baseline. Both use
/// `FriParams::test_params()` (3 queries, blowup 2); the difference in `Stats` is what the
/// SHA-256 components add to the verifier circuit: the decommitment of their columns, and the
/// OODS-point evaluation of their constraints and of their logup claimed sums.
///
/// The SHA-256 proof has `103 + 1314 + 308 = 1725` columns (preprocessed, trace, interaction),
/// 1414 more than the baseline's `45 + 114 + 152 = 311`. Per added column (3 queries), the
/// verifier circuit grows by ≈7.0 `m31_to_u32` (≈2.35 decommitted values per query), ≈0.44
/// Blake2s compressions (one per 16 values), ≈3.5 `triple_xor` and ≈2.9 permutation inputs
/// (sorting), i.e. ≈1/3 of each per column per query. The arithmetic gates (`add + sub + mul +
/// pointwise_mul`) grow by 103009, ≈73 per added column; this is the total delta divided by 1414,
/// not a per-column cost. Most of the delta is the evaluation of the added constraints and logup
/// sums, which depends on the components' constraints rather than on their column count; a smaller
/// part, roughly a dozen gates per added column, is per column: the accumulation of each OODS
/// response (`OodsPointAuxiliary::accumulate`) and, for each query, the column's term of the
/// DEEP-quotient numerator (`compute_fri_input`, in `stark_verifier/src/oods.rs`).
#[test]
fn test_prove_and_circuit_verify_sha256_context() {
    let sha256_context = build_sha256_context(b"abc").finalize(false);
    let (preprocessed_root, sha256_columns, sha256_stats) =
        prove_and_circuit_verify(sha256_context);
    // A plain assertion: `UPDATE_EXPECT=1` (expect-test 1.5.1) cannot rewrite an `expect!` whose
    // literal starts on the line after `expect![`, which is where rustfmt puts a literal this long.
    assert_eq!(
        preprocessed_root,
        [
            2743603994, 2758236934, 3670259494, 3275279601, 3299756310, 455914114, 2717571629,
            915644768
        ]
    );
    expect!["[103, 1314, 308]"].assert_eq(&format!("{sha256_columns:?}"));
    expect![[r#"
        Stats {
            equals: 10693,
            add: 47321,
            sub: 35875,
            mul: 60174,
            inv: 26,
            div: 48,
            pointwise_mul: 26946,
            guess: 28007,
            blake_updates: 1931,
            sha256_compressions: 0,
            permutation_inputs: 4866,
            outputs: 9,
            triple_xor: 15448,
            m31_to_u32: 27447,
            u32_add: 0,
            sha256_schedule: 0,
            sha256_rounds: 0,
        }"#]]
    .assert_eq(&format!("{sha256_stats:#?}"));

    let (_, baseline_columns, baseline_stats) =
        prove_and_circuit_verify(build_blake_g_gate_context().finalize(false));
    expect!["[45, 114, 152]"].assert_eq(&format!("{baseline_columns:?}"));
    expect![[r#"
        Stats {
            equals: 2438,
            add: 20260,
            sub: 18229,
            mul: 22898,
            inv: 23,
            div: 39,
            pointwise_mul: 5920,
            guess: 17135,
            blake_updates: 1308,
            sha256_compressions: 0,
            permutation_inputs: 798,
            outputs: 9,
            triple_xor: 10464,
            m31_to_u32: 17489,
            u32_add: 0,
            sha256_schedule: 0,
            sha256_rounds: 0,
        }"#]]
    .assert_eq(&format!("{baseline_stats:#?}"));
}

/// A SHA-256 proof verified under its prover's config with `u32_add` dropped from the declared
/// component set is rejected by the verifier's check of the proof's shape against the declared
/// one: `Proof::validate_structure`, the first step of the STARK verifier, asserts that the proof
/// has exactly one claimed sum per declared component (and then the declared numbers of OODS
/// values and decommitted columns). The check exists because the verifier circuit's topology is
/// fixed by the declared config: it reads one claimed sum and the columns of each declared
/// component and evaluates the constraints of exactly those components, so a proof of another
/// shape cannot be laid out in it. Dropping a component removes its claimed sum and columns from
/// the declared shape, so this check fires before anything is mixed into the transcript. The
/// circuit hash has already been computed by then (by `CircuitStatement::new`), but it is never
/// mixed into the transcript on this path (see
/// [`test_sha256_proof_is_rejected_under_a_wrong_u32_add_log_size`] for that binding).
///
/// The proof is converted with the prover's component set, as the prover hands it over; only the
/// verifier's declared set is wrong.
#[test]
fn test_sha256_proof_is_rejected_without_u32_add() {
    let (circuit_config, preprocessed_root, proof, public_data) =
        prove_for_circuit_verifier(build_sha256_context(b"abc").finalize(false));
    let wrong_config = with_component(&circuit_config, ComponentId::U32Add, None);
    assert_eq!(wrong_config.proof_config().n_components() + 1, proof.claimed_sums.len());
    assert_rejected_by_shape_check(
        &circuit_config,
        wrong_config,
        preprocessed_root,
        proof,
        public_data,
    );
}

/// A SHA-256 proof verified under its prover's config with `u32_add` declared one log size larger
/// is rejected by the circuit-hash binding. The declared shape is unchanged (the same claimed
/// sums, column counts and FRI config, as the trace log size is the largest component's), so the
/// proof passes the shape check of [`test_sha256_proof_is_rejected_without_u32_add`]. But the
/// circuit hash, `blake2s(config_words || preprocessed_root)`, covers the log size of every present
/// optional component, and the verifier mixes it into the Fiat-Shamir channel before the trace
/// root and draws every challenge after it. The hash exists to bind a proof to the circuit it was
/// proven for: under any other declared config the verifier's transcript diverges from the
/// prover's, so the proof's proof-of-work nonces, claimed sums, OODS values and FRI answers are
/// checked against challenges they were not computed for, and the verifier circuit is
/// unsatisfied (`verify_circuit` returns an error).
///
/// The test checks the divergence at its source: everything mixed before the circuit hash (the
/// channel salt, the FRI config, the preprocessed root) and with or after it (the output digest,
/// the trace root) comes from the same proof in both verifier circuits, yet the first challenge
/// drawn after it, the interaction element `z`, differs.
#[test]
fn test_sha256_proof_is_rejected_under_a_wrong_u32_add_log_size() {
    let (circuit_config, preprocessed_root, proof, public_data) =
        prove_for_circuit_verifier(build_sha256_context(b"abc").finalize(false));
    let u32_add_log_size = circuit_config.component_log_sizes.get(ComponentId::U32Add).unwrap();
    let wrong_config =
        with_component(&circuit_config, ComponentId::U32Add, Some(u32_add_log_size + 1));

    // The same declared shape: the proof passes the shape check under the wrong config.
    assert_eq!(wrong_config.proof_config(), circuit_config.proof_config());
    proof.validate_structure(&wrong_config.proof_config());
    // A different circuit hash preimage.
    let log_blowup_factor = circuit_config.fri_params.log_blowup_factor;
    assert_ne!(
        config_words(log_blowup_factor, &wrong_config.component_log_sizes),
        config_words(log_blowup_factor, &circuit_config.component_log_sizes)
    );

    let build_verifier_circuit = |circuit_config: &CircuitConfig| {
        let input = CircuitVerifierInput {
            proof: proof.clone(),
            preprocessed_root: preprocessed_root.into(),
            output_digest: public_data.output_digest.clone(),
        };
        build_multiverifier_circuit(vec![input], &shared_config(circuit_config.clone()))
    };
    let interaction_z = |verifier_circuit: &FinalizedContext<QM31>| {
        verifier_circuit.get(verifier_circuit.context.debug_info["interaction_z"])
    };
    let honest_verifier_circuit = build_verifier_circuit(&circuit_config);
    honest_verifier_circuit.validate_circuit();
    let wrong_verifier_circuit = build_verifier_circuit(&wrong_config);
    assert!(!wrong_verifier_circuit.is_circuit_valid());
    assert_ne!(interaction_z(&wrong_verifier_circuit), interaction_z(&honest_verifier_circuit));

    assert_eq!(
        verify_circuit(wrong_config, preprocessed_root.into(), proof, public_data).err(),
        Some("Verification failed".to_string())
    );
}
