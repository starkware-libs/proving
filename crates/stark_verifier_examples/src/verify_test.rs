use circuit_serialize::serialize::CircuitSerialize;
use circuits::context::{Context, TraceContext};
use circuits::ivalue::NoValue;
use circuits::ops::Guess;
<<<<<<< HEAD
use circuits_stark_verifier::fri_proof::compute_all_fold_steps;
use circuits_stark_verifier::proof::{ProofConfig, empty_proof};
||||||| e0035ffc8
use circuits_stark_verifier::fri_proof::compute_all_fold_steps;
use circuits_stark_verifier::proof::{ProofConfig, ProofInfo, empty_proof};
=======
use circuits_stark_verifier::proof::{ProofConfig, ProofInfo, empty_proof};
>>>>>>> origin/sharp-8.0
use circuits_stark_verifier::proof_from_stark_proof::proof_from_stark_proof;
use circuits_stark_verifier::proof_info::ProofInfo;
use circuits_stark_verifier::verify::verify;
use num_traits::{One, Zero};
use rstest::rstest;
use stwo::core::fields::qm31::QM31;
use stwo::core::vcs::blake2_hash::Blake2sHash;

use crate::simple_air::{create_proof, create_proof_with_fri_params};
use crate::simple_statement::{
    PREPROCESSED_COLUMN_LOG_SIZES, SimpleStatement, simple_statement_components,
};

// TODO(dan): Add a WrongFriLastLayerPoly modifier. Note that it requires correcting the nonce in
// the proof-of-work, otherwise the proof will fail at the proof-of-work check before reaching the
// last layer polynomial check.
enum ProofModifier {
    /// Keep the proof unchanged.
    None,
    /// Modify an element of the authentication path for one of the traces.
    WrongTraceAuthPath,
    /// Modify an element of the first layer Merkle authentication path (decommitment).
    WrongFriAuthPath,
    /// Modify the queried coset value at the last inner layer of FRI.
    WrongFriWitness,
    /// Flip a bit in the high word of the FRI proof-of-work nonce.
    WrongFriPowNonce,
}

#[rstest]
#[case::success(ProofModifier::None)]
#[case::wrong_trace_auth_path(ProofModifier::WrongTraceAuthPath)]
#[case::wrong_fri_auth_path(ProofModifier::WrongFriAuthPath)]
#[case::wrong_fri_witness(ProofModifier::WrongFriWitness)]
#[case::wrong_fri_pow_nonce(ProofModifier::WrongFriPowNonce)]
fn test_verify(#[case] proof_modifier: ProofModifier) {
    let (_components, claim, pcs_config, mut proof, interaction_pow_nonce, channel_salt) =
        create_proof();
<<<<<<< HEAD

    let components = simple_statement_components::<NoValue>();
    let config = ProofConfig::new(
        &components.values().map(Box::as_ref).collect::<Vec<_>>(),
        PREPROCESSED_COLUMN_LOG_SIZES.len(),
        &pcs_config,
        8,
    );
    // Create a NoValue version.
    let novalue_circuit = {
        let empty_proof = empty_proof(&config);
        let mut novalue_context = Context::<NoValue>::default();
        let proof_vars = empty_proof.guess(&mut novalue_context);
        let statement = SimpleStatement::default();
        verify(&mut novalue_context, &proof_vars, &config, &statement);
        novalue_context.finalize(false).context.circuit
    };
||||||| e0035ffc8

    let components = simple_statement_components::<NoValue>();
    let config = ProofConfig::new(&components, PREPROCESSED_COLUMN_LOG_SIZES.len(), &pcs_config, 8);
    // Create a NoValue version.
    let novalue_circuit = {
        let empty_proof = empty_proof(&config);
        let mut novalue_context = Context::<NoValue>::default();
        let proof_vars = empty_proof.guess(&mut novalue_context);
        let statement = SimpleStatement::new(&mut novalue_context);
        verify(&mut novalue_context, &proof_vars, &config, &statement);
        novalue_context.finalize(false).context.circuit
    };
=======
    let (config, novalue_circuit) = config_and_circuit(&pcs_config);
>>>>>>> origin/sharp-8.0

    match proof_modifier {
        ProofModifier::None => {}
        ProofModifier::WrongTraceAuthPath => {
            let first_query = proof.aux.unsorted_query_locations[0];
            // `trace_decommitment[1]` refers to the main trace.
            let first_layer_values = &mut proof.aux.trace_decommitment[1].all_node_values[0];
            let value: &mut Blake2sHash = first_layer_values.get_mut(&(first_query ^ 1)).unwrap();
            value.0[0] ^= 1;
        }
        ProofModifier::WrongFriAuthPath => {
            let first_query = proof.aux.unsorted_query_locations[0];
            let first_layer_values = &mut proof.aux.fri.first_layer.decommitment.all_node_values[1];
            let value: &mut Blake2sHash =
                first_layer_values.get_mut(&((first_query >> 1) ^ 1)).unwrap();
            value.0[0] ^= 1;
        }
        ProofModifier::WrongFriWitness => {
            let values = &mut proof.aux.fri.inner_layers.last_mut().unwrap().all_values[0];
            for (_, value) in values.iter_mut() {
                *value += QM31::one();
            }
        }
        ProofModifier::WrongFriPowNonce => {
            proof.proof.fri_proof.proof_of_work ^= 1 << 32;
        }
    }

    // Capture before `proof` is shadowed below; the `Proof<QM31>` has no `.aux` field.
    let first_query = proof.aux.unsorted_query_locations[0];

    // Create a context with values from the proof.
    let mut context = TraceContext::default();
    let proof = proof_from_stark_proof(&proof, &config, claim, interaction_pow_nonce, channel_salt);
    let proof_vars = proof.guess(&mut context);
    let statement = SimpleStatement::default();
    verify(&mut context, &proof_vars, &config, &statement);
    let context = context.finalize(true);

    let result = novalue_circuit.check(context.values());
    match proof_modifier {
        ProofModifier::None => {
            result.unwrap();
        }
        ProofModifier::WrongTraceAuthPath => {
            let err = result.unwrap_err();
            // The error should be when comparing the main trace root (word-by-word).
            let expected_value = context.get(*proof_vars.trace_root.0[0].raw());
            assert!(err.contains(&expected_value.to_string()));
        }
        ProofModifier::WrongFriAuthPath => {
            let err = result.unwrap_err();
            // The error should be when comparing the first layer Merkle root (word-by-word).
            let expected_value =
                context.get(*proof_vars.fri.commit.layer_commitments[0].0[0].raw());
            assert!(err.contains(&expected_value.to_string()));
        }
        ProofModifier::WrongFriWitness => {
            let err = result.unwrap_err();
            // The error should be when validating the query position inside its witness
            // coset. `validate_query_position_in_coset` selects the value at the query's
            // local index (`queried_pos`'s low `last_step` bits) in the last-layer coset.
            let fold_steps = config.fri.fold_steps().unwrap();
            let last_step = *fold_steps.last().unwrap();
            let shift = fold_steps.iter().sum::<u32>() - last_step;
            let queried_pos = first_query >> shift;
            let index_in_coset = queried_pos & ((1 << last_step) - 1);
            let expected_value =
                context.get(proof_vars.fri.witness.0.last().unwrap()[0][index_in_coset]);
            assert!(err.contains(&expected_value.to_string()));
        }
        ProofModifier::WrongFriPowNonce => {
            let err = result.unwrap_err();
            // The error should be a proof-of-work hash bit that is required to be zero.
            assert_eq!(err, format!("{} != {}", QM31::one(), QM31::zero()));
        }
    }

    // Make sure we got the same circuit.
    assert_eq!(context.circuit(), &novalue_circuit);

    novalue_circuit.check_yields();
    println!("Stats: {:?}", context.stats());
}

#[rstest]
#[case::fold_step_1(1)]
#[case::fold_step_2(2)]
#[case::fold_step_3(3)]
#[case::fold_step_5(5)]
fn test_proof_info(#[case] fold_step: u32) {
    let (_components, claim, pcs_config, proof, interaction_pow_nonce, channel_salt) =
        create_proof_with_fri_params(fold_step, 0);

<<<<<<< HEAD
    let components = simple_statement_components::<NoValue>();
    let config = ProofConfig::new(
        &components.values().map(Box::as_ref).collect::<Vec<_>>(),
        PREPROCESSED_COLUMN_LOG_SIZES.len(),
        &pcs_config,
        8,
    );
||||||| e0035ffc8
    let components = simple_statement_components::<NoValue>();
    let config = ProofConfig::new(&components, PREPROCESSED_COLUMN_LOG_SIZES.len(), &pcs_config, 8);
=======
    let (config, _) = config_and_circuit(&pcs_config);
>>>>>>> origin/sharp-8.0
    let info = ProofInfo::from_config(&config);
    let circuit_proof =
        proof_from_stark_proof(&proof, &config, claim, interaction_pow_nonce, channel_salt);
    let mut serialized = vec![];
    circuit_proof.serialize(&mut serialized);
    assert_eq!(serialized.len(), info.total_bytes());
    println!("fold_step={fold_step}:\n{info}");
}
<<<<<<< HEAD

/// End-to-end verification across FRI last layer degree bounds.
#[rstest]
#[case::last_layer_0(0)]
#[case::last_layer_1(1)]
#[case::last_layer_2(2)]
#[case::last_layer_3(3)]
fn test_verify_last_layer_degree_bound(#[case] log_last_layer_degree_bound: u32) {
    let (_components, claim, pcs_config, proof, interaction_pow_nonce, channel_salt) =
        create_proof_with_fri_params(1, log_last_layer_degree_bound);

    let components = simple_statement_components::<NoValue>();
    let config = ProofConfig::new(
        &components.values().map(Box::as_ref).collect::<Vec<_>>(),
        PREPROCESSED_COLUMN_LOG_SIZES.len(),
        &pcs_config,
        8,
    );
    let novalue_circuit = {
        let empty_proof = empty_proof(&config);
        let mut novalue_context = Context::<NoValue>::default();
        let proof_vars = empty_proof.guess(&mut novalue_context);
        let statement = SimpleStatement::default();
        verify(&mut novalue_context, &proof_vars, &config, &statement);
        novalue_context.finalize(false).context.circuit
    };

    let mut context = TraceContext::default();
    let proof = proof_from_stark_proof(&proof, &config, claim, interaction_pow_nonce, channel_salt);
    let proof_vars = proof.guess(&mut context);
    let statement = SimpleStatement::default();
    verify(&mut context, &proof_vars, &config, &statement);
    let context = context.finalize(true);

    novalue_circuit.check(context.values()).unwrap();
    assert_eq!(context.circuit(), &novalue_circuit);
    novalue_circuit.check_yields();
}
||||||| e0035ffc8
=======

/// End-to-end verification with FRI commit-phase grinding.
#[rstest]
#[case::every_round_fold_step_1(1, 6)]
#[case::every_round_fold_step_2(2, 6)]
#[case::every_round_fold_step_3(3, 6)]
#[case::every_round_fold_step_4(4, 6)]
#[case::skipped_rounds_fold_step_1(1, 3)]
#[case::skipped_rounds_fold_step_2(2, 3)]
#[case::skipped_rounds_fold_step_3(3, 3)]
fn test_verify_fold_grinding(#[case] fold_step: u32, #[case] fold_pow_bits: u32) {
    let (_components, claim, pcs_config, proof, interaction_pow_nonce, channel_salt) =
        create_proof_with_fri_params(fold_step, fold_pow_bits);
    let (config, novalue_circuit) = config_and_circuit(&pcs_config);
    let n_rounds = config.fri.fold_steps().unwrap().len();
    let n_grinding = config.fri.n_fold_pow_nonces();
    assert_eq!(proof.proof.fri_proof.fold_proofs_of_work.len(), n_grinding);
    // The 3-bit cases are meant to skip rounds; check they really do.
    assert_eq!(fold_pow_bits == 3, n_grinding < n_rounds);

    let mut context = TraceContext::default();
    let proof = proof_from_stark_proof(&proof, &config, claim, interaction_pow_nonce, channel_salt);
    let proof_vars = proof.guess(&mut context);
    let statement = SimpleStatement::new(&mut context);
    verify(&mut context, &proof_vars, &config, &statement);
    let context = context.finalize(true);

    novalue_circuit.check(context.values()).unwrap();
    assert_eq!(context.circuit(), &novalue_circuit);
    novalue_circuit.check_yields();
}

/// A corrupted folding nonce must be rejected by the in-circuit verifier.
#[test]
fn test_verify_fold_grinding_wrong_nonce() {
    let (_components, claim, pcs_config, mut proof, interaction_pow_nonce, channel_salt) =
        create_proof_with_fri_params(1, 6);
    proof.proof.0.fri_proof.fold_proofs_of_work[0] ^= 1 << 32;

    let (config, novalue_circuit) = config_and_circuit(&pcs_config);
    let mut context = TraceContext::default();
    let proof = proof_from_stark_proof(&proof, &config, claim, interaction_pow_nonce, channel_salt);
    let proof_vars = proof.guess(&mut context);
    let statement = SimpleStatement::new(&mut context);
    verify(&mut context, &proof_vars, &config, &statement);
    let context = context.finalize(true);

    let err = novalue_circuit.check(context.values()).unwrap_err();
    // The error should be a proof-of-work hash bit that is required to be zero.
    assert_eq!(err, format!("{} != {}", QM31::one(), QM31::zero()));
}

/// The serialized size of a proof with commit-phase grinding matches [`ProofInfo`], which counts
/// one nonce per grinding round.
#[rstest]
#[case::every_round(6)]
#[case::some_rounds(3)]
#[case::no_rounds(0)]
fn test_proof_info_fold_grinding(#[case] fold_pow_bits: u32) {
    let (_components, claim, pcs_config, proof, interaction_pow_nonce, channel_salt) =
        create_proof_with_fri_params(1, fold_pow_bits);
    let (config, _) = config_and_circuit(&pcs_config);
    let info = ProofInfo::from_config(&config);
    let circuit_proof =
        proof_from_stark_proof(&proof, &config, claim, interaction_pow_nonce, channel_salt);
    let mut serialized = vec![];
    circuit_proof.serialize(&mut serialized);
    assert_eq!(serialized.len(), info.total_bytes());
}

/// The [`ProofConfig`] for `pcs_config` and its `NoValue` verifier circuit.
fn config_and_circuit(
    pcs_config: &stwo::core::pcs::PcsConfig,
) -> (ProofConfig, circuits::circuit::Circuit) {
    let components = simple_statement_components::<NoValue>();
    let config = ProofConfig::new(&components, PREPROCESSED_COLUMN_LOG_SIZES.len(), pcs_config, 8);
    let novalue_circuit = {
        let empty_proof = empty_proof(&config);
        let mut novalue_context = Context::<NoValue>::default();
        let proof_vars = empty_proof.guess(&mut novalue_context);
        let statement = SimpleStatement::new(&mut novalue_context);
        verify(&mut novalue_context, &proof_vars, &config, &statement);
        novalue_context.finalize(false).context.circuit
    };
    (config, novalue_circuit)
}
>>>>>>> origin/sharp-8.0
