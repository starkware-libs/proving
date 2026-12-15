use std::fs::File;

use cairo_air::CairoProof;
use cairo_air::utils::binary_deserialize_from_file;
use circuit_common::finalize::pad_context;
use circuit_common::preprocessed::PreprocessedCircuit;
use circuit_prover::prover::{CircuitProver, prepare_circuit_proof_for_circuit_verifier};
use circuit_serialize::serialize::CircuitSerialize;
use circuit_verifier::circuit_proof::CircuitProof;
use circuit_verifier::statement::circuit_verifier_proof_config;
use circuit_verifier::verify::{CircuitConfig, verify_circuit};
use circuits::context::FinalizedContext;
use circuits::hash::HashValue;
use circuits::ivalue::IValue;
use circuits_stark_verifier::proof_info::ProofInfo;
use itertools::Itertools;
use privacy_common::privacy_components;
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;
use stwo::core::pcs::PcsConfig;
use stwo::core::vcs_lifted::blake2_merkle::{Blake2sMerkleChannel, Blake2sMerkleHasher};

use crate::test_utils::{privacy_cairo_verifier_config, verify_cairo_with_component_set};
use crate::utils::{get_proof_file_path, get_test_data_dir};
use crate::verify::build_cairo_verifier_circuit;

/// Verifies with a circuit a proof of execution of another circuit.
fn verify_circuit_proof(
    preprocessed_circuit: &PreprocessedCircuit,
    circuit_proof: CircuitProof<Blake2sMerkleHasher>,
    preprocessed_root: HashValue<QM31>,
) -> FinalizedContext<QM31> {
    let circuit_config = CircuitConfig {
        config: circuit_proof.pcs_config,
        preprocessed_column_log_sizes: preprocessed_circuit.preprocessed_trace.log_sizes(),
    };
    let (proof, public_data) = prepare_circuit_proof_for_circuit_verifier(circuit_proof);
    verify_circuit(circuit_config, preprocessed_root, proof, public_data).unwrap()
}

/// Compares the topology of two contexts.
/// Note that the values are not compared.
fn compare_contexts_topology<Value: IValue, OtherValue: IValue>(
    context_a: &FinalizedContext<Value>,
    context_b: &FinalizedContext<OtherValue>,
) {
    // TODO(Gali): Consider comparing unused and maybe unused vars.
    assert!(context_a.circuit() == context_b.circuit());
    assert!(context_a.stats() == context_b.stats());
    // Sanity check as they are implied by context_a.circuit() == context_b.circuit().
    assert!(context_a.context.guessed_vars == context_b.context.guessed_vars);
    let constants_a = context_a.context.constants().iter().map(|(k, v)| (*k, v.idx)).collect_vec();
    let constants_b = context_b.context.constants().iter().map(|(k, v)| (*k, v.idx)).collect_vec();
    assert!(constants_a == constants_b);
}

#[test]
fn test_verify_privacy() {
    let proof_path = get_proof_file_path("privacy");
    let proof_file = File::open(proof_path).unwrap();
    let cairo_proof = binary_deserialize_from_file(&proof_file).unwrap();

    // Verify the proof.
    let context = verify_cairo_with_component_set(&cairo_proof, privacy_components()).unwrap();

    // Build the verifier circuit via NoValue.
    let log_blowup_factor = 3;
    let const_config =
        privacy_cairo_verifier_config(&privacy_components(), log_blowup_factor, None);
    let novalue_context = build_cairo_verifier_circuit(&const_config);

    // Check that building the verifier circuit via NoValue produces the same topology.
    compare_contexts_topology(&context, &novalue_context);
}

#[test]
fn test_verify_privacy_with_recursion() {
    // Regenerate `test_data/privacy/proof.bin` from the repo root with:
    // programs=crates/compiled_cairo_programs/programs
    // cargo run -r --bin stwo-vm-runner -- \
    //     --program "$programs/privacy_simple_bootloader_compiled.json" \
    //     --program_input ./test_data/privacy/program_input.json --layout all_cairo_stwo \
    //     --output_execution_resources_path /tmp/privacy_execution_resources.json \
    //     --output_prover_input_path /tmp/privacy_prover_input.json
    // cargo run -r --bin prove -- \
    //     --prover_input_path /tmp/privacy_prover_input.json \
    //     --params_json ./test_data/privacy/prover_params.json \
    //     --proof_path ./test_data/privacy/proof.bin --proof-format extended-binary
    let proof_path = get_proof_file_path("privacy");
    let proof_file = File::open(proof_path).unwrap();
    let cairo_proof: CairoProof<Blake2sMerkleHasher> =
        binary_deserialize_from_file(&proof_file).unwrap();

    // Build the preprocessed circuit from the NoValue topology (matching the real proving flow).
    let cairo_proof_log_blowup_factor = 3;
    let const_config =
        privacy_cairo_verifier_config(&privacy_components(), cairo_proof_log_blowup_factor, None);
    assert_eq!(
        const_config.cairo_preprocessed_root,
        cairo_proof.extended_stark_proof.proof.commitments.0[0].into(),
        "The preprocessed root in the config is not the same as the one in the proof"
    );
    let mut novalue_context = build_cairo_verifier_circuit(&const_config);

    let mut context = verify_cairo_with_component_set(&cairo_proof, privacy_components()).unwrap();
    pad_context(&mut context);
    context.validate_circuit();
    let prover =
        CircuitProver::<Blake2sMerkleChannel>::new(&mut novalue_context, FriParams::test_params());
    let circuit_proof = prover.prove_circuit(context.values()).unwrap();

    let preprocessed_root: HashValue<QM31> =
        circuit_proof.stark_proof.proof.commitments.0[0].into();

    // Serialize the recursion proof with the same raw `CircuitSerialize` format that
    // proving-utils' `privacy_recursive_prove` emits, before its version prefix and zstd
    // compression are applied. Assert it matches the committed fixture.
    let circuit_config = CircuitConfig {
        config: circuit_proof.pcs_config,
        preprocessed_column_log_sizes: prover.preprocessed_circuit().preprocessed_trace.log_sizes(),
    };
    let (proof, public_data) = prepare_circuit_proof_for_circuit_verifier(circuit_proof);
    let mut proof_bytes = Vec::new();
    proof.serialize(&mut proof_bytes);

    // Regenerate with `FIX_PROOF=1 cargo test -p circuit-cairo-verifier
    // test_verify_privacy_with_recursion`.
    let fixture_path = get_test_data_dir().join("privacy").join("recursion_proof.bin");
    if std::env::var("FIX_PROOF").is_ok() {
        std::fs::write(&fixture_path, &proof_bytes).unwrap();
    }
    assert!(
        proof_bytes == std::fs::read(&fixture_path).unwrap(),
        "recursion proof fixture mismatch; regenerate with FIX_PROOF=1"
    );

    // Verify the recursion proof with the circuit verifier.
    verify_circuit(circuit_config, preprocessed_root, proof, public_data).unwrap();
}

#[test]
fn test_privacy_recursion_with_preprocessed_context() {
    // Build the verifier circuit via NoValue and preprocess it.
    let cairo_proof_log_blowup_factor = 3;
    let const_config =
        privacy_cairo_verifier_config(&privacy_components(), cairo_proof_log_blowup_factor, None);
    let mut novalue_context = build_cairo_verifier_circuit(&const_config);
    let prover =
        CircuitProver::<Blake2sMerkleChannel>::new(&mut novalue_context, FriParams::test_params());

    // Verify the privacy proof to get a Context<QM31> with real values.
    let proof_path = get_proof_file_path("privacy");
    let proof_file = File::open(proof_path).unwrap();
    let cairo_proof = binary_deserialize_from_file(&proof_file).unwrap();
    let mut assignment_context =
        verify_cairo_with_component_set(&cairo_proof, privacy_components()).unwrap();

    // Prove via the assignment flow: finalize separately, then prove with pre-computed
    // preprocessed data.
    pad_context(&mut assignment_context);
    let assignment_proof = prover.prove_circuit(assignment_context.values()).unwrap();

    // Prove via the full flow for comparison.
    let mut full_prove_context =
        verify_cairo_with_component_set(&cairo_proof, privacy_components()).unwrap();

    // A prover of its own, because the circuit might be different.
    let full_prover = CircuitProver::<Blake2sMerkleChannel>::new(
        &mut full_prove_context,
        FriParams::test_params(),
    );
    let full_proof = full_prover.prove_circuit(full_prove_context.values()).unwrap();

    // Verify both circuit proofs and compare the resulting verifier contexts.
    // TODO(Gali): Add verify fixed circuit
    let preprocessed_root: HashValue<QM31> =
        assignment_proof.stark_proof.proof.commitments.0[0].into();
    let assignment_verifier_context = verify_circuit_proof(
        prover.preprocessed_circuit(),
        assignment_proof,
        preprocessed_root.clone(),
    );

    let full_verifier_context =
        verify_circuit_proof(full_prover.preprocessed_circuit(), full_proof, preprocessed_root);

    // Compare the verifier contexts.
    compare_contexts_topology(&assignment_verifier_context, &full_verifier_context);
    assert!(assignment_verifier_context.values() == full_verifier_context.values());
}

#[test]
fn test_privacy_proof_info() {
    let cairo_proof_log_blowup_factor = 3;
    let const_config =
        privacy_cairo_verifier_config(&privacy_components(), cairo_proof_log_blowup_factor, None);

    let mut novalue_context = build_cairo_verifier_circuit(&const_config);
    let preprocessed_circuit = PreprocessedCircuit::preprocess_circuit(&mut novalue_context);

    let log_blowup_factor = 2;
    let lifting_log_size = preprocessed_circuit.trace_log_size() + log_blowup_factor;
    let pcs_config = PcsConfig::from_fri_and_lifting_size(
        FriParams {
            pow_bits: 26,
            log_blowup_factor,
            log_last_layer_degree_bound: 0,
            n_queries: 43,
            fold_step: 4,
            fold_pow_bits: 24,
        },
        lifting_log_size,
    );
    let circuit_config = CircuitConfig {
        config: pcs_config,
        preprocessed_column_log_sizes: preprocessed_circuit.preprocessed_trace.log_sizes(),
    };
    let proof_config = circuit_verifier_proof_config(
        &circuit_config.preprocessed_column_log_sizes,
        &circuit_config.config,
    );
    let proof_info = ProofInfo::from_config(&proof_config);
    println!("{proof_info}");
    // Assert the total size in bytes.
<<<<<<< HEAD
    assert_eq!(proof_info.total_bytes(), 263788);
||||||| e0035ffc8
    assert_eq!(proof_info.total_bytes(), 263812);
=======
    assert_eq!(proof_info.total_bytes(), 322756);
>>>>>>> origin/sharp-8.0
}
