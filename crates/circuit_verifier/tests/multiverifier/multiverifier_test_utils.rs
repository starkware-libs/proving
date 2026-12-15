<<<<<<< HEAD
// The shared fixtures live in `circuit_prover::test_utils` so that other crates' tests can use
// them too; this module re-exports them for the multiverifier tests.
pub use circuit_prover::test_utils::*;
||||||| e0035ffc8
use blake2::{Blake2s256, Digest};
use circuit_cairo_verifier::test_utils::privacy_pcs_config;
use circuit_common::finalize::{ComponentSizes, pad_to_targets};
use circuit_common::preprocessed::PreprocessedCircuit;
use circuit_prover::circuit_hash::compute_circuit_hash;
use circuit_verifier::multiverifier::{
    SharedConfig, build_multiverifier_context_from_shared_config, shared_config,
};
use circuit_verifier::statement::{all_circuit_components, circuit_component_log_sizes};
use circuits::context::FinalizedContext;
use circuits::ivalue::NoValue;
use circuits::utils::le_u32s_from_bytes;
use circuits_stark_verifier::order_hash_map::OrderedHashMap;
use stwo::core::fields::qm31::QM31;
use stwo::core::pcs::PcsConfig;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;

// Shared test fixtures: config constants, target padding sizes, and helpers used by the
// multiverifier test modules (`verify_test` and `backward_compatibility_test`).

const PRIVACY_CAIRO_VERIFIER_TRACE_LOG_SIZE: u32 = 21;
pub const LOG_BLOWUP_FACTOR: u32 = 3;
pub const PCS_CONFIG: PcsConfig =
    privacy_pcs_config(PRIVACY_CAIRO_VERIFIER_TRACE_LOG_SIZE, LOG_BLOWUP_FACTOR);
pub const TARGET_PADDING_SIZES: ComponentSizes = ComponentSizes {
    eq: 1 << 17,
    qm31_ops: 1 << 21,
    m31_to_u32: 1 << 18,
    triple_xor: 1 << 17,
    blake_g_gate: 1 << 20,
};
/// The number of preprocessed columns in a trace of a circuit.
pub const CIRCUIT_N_PREPROCESSED_COLUMNS: usize = 45;
/// The Cairo verifier circuit's output digest for the privacy proof fixture
/// (`test_data/multiverifier/proof_cairo.bin`): the eight words of the program's output
/// Blake2s digest, exposed directly (the output memory cells encode this digest).
pub const PRIVACY_CAIRO_VERIFIER_OUTPUT_DIGEST: [u32; 8] =
    [2238863647, 930608170, 3577551515, 250236175, 3905226011, 365840198, 2418738012, 3030158971];

/// The preprocessed root of the privacy Cairo verifier circuit.
pub const PRIVACY_CAIRO_VERIFIER_PREPROCESSED_ROOT: [u32; 8] =
    [3461839265, 1768344184, 1546597907, 1585217408, 427664610, 158966453, 724012200, 2473462434];

/// The preprocessed root of the multiverifier circuit.
pub const MULTIVERIFIER_PREPROCESSED_ROOT: [u32; 8] =
    [980800018, 1125590706, 3025978376, 2848953975, 2402144048, 4244010225, 3197528705, 992140647];
/// A multiverifier proof verifying two identical Cairo verifier proofs.
pub const MULTIVERIFIER_OF_TWO_CAIRO_PROOFS_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../test_data/multiverifier/proof.bin");

/// Out-of-circuit implementation of [`circuits::blake::blake2s_u32s`].
pub fn native_blake_u32s(words: &[u32]) -> [u32; 8] {
    let mut hasher = Blake2s256::new();
    for word in words {
        hasher.update(word.to_le_bytes());
    }
    let hash: [u8; 32] = hasher.finalize().into();
    le_u32s_from_bytes(hash)
}

/// Computes the circuit hash for a given preprocessed root and shared config.
///
/// Returns the hash as a 32-bit word array as it is more convenient at the call sites.
pub fn leaf_circuit_hash(preprocessed_root: Blake2sHash, shared_config: &SharedConfig) -> [u32; 8] {
    let component_log_sizes = circuit_component_log_sizes(
        &all_circuit_components::<QM31>(),
        &shared_config.preprocessed_column_log_sizes,
    );
    let hash = compute_circuit_hash(
        &component_log_sizes,
        shared_config.pcs_config.fri_params.log_blowup_factor,
        preprocessed_root,
    );
    le_u32s_from_bytes(hash.0)
}

pub fn multiverifier_preprocessed_column_log_sizes() -> OrderedHashMap<PreProcessedColumnId, u32> {
    [
        ("bitwise_xor_4_0", 8),
        ("bitwise_xor_4_1", 8),
        ("bitwise_xor_4_2", 8),
        ("bitwise_xor_7_0", 14),
        ("bitwise_xor_7_1", 14),
        ("bitwise_xor_7_2", 14),
        ("seq_16", 16),
        ("bitwise_xor_8_0", 16),
        ("bitwise_xor_8_1", 16),
        ("bitwise_xor_8_2", 16),
        ("eq_in0_address", 17),
        ("eq_in1_address", 17),
        ("triple_xor_input_addr_0", 17),
        ("triple_xor_input_addr_1", 17),
        ("triple_xor_input_addr_2", 17),
        ("triple_xor_output_addr", 17),
        ("triple_xor_multiplicity", 17),
        ("m31_to_u32_input_addr", 18),
        ("m31_to_u32_output_addr", 18),
        ("m31_to_u32_multiplicity", 18),
        ("bitwise_xor_9_0", 18),
        ("bitwise_xor_9_1", 18),
        ("bitwise_xor_9_2", 18),
        ("blake_g_gate_input_addr_a", 20),
        ("blake_g_gate_input_addr_b", 20),
        ("blake_g_gate_input_addr_c", 20),
        ("blake_g_gate_input_addr_d", 20),
        ("blake_g_gate_input_addr_f0", 20),
        ("blake_g_gate_input_addr_f1", 20),
        ("blake_g_gate_output_addr_a", 20),
        ("blake_g_gate_output_addr_b", 20),
        ("blake_g_gate_output_addr_c", 20),
        ("blake_g_gate_output_addr_d", 20),
        ("blake_g_gate_multiplicity", 20),
        ("bitwise_xor_10_0", 20),
        ("bitwise_xor_10_1", 20),
        ("bitwise_xor_10_2", 20),
        ("qm_31_ops_add_flag", 21),
        ("qm_31_ops_sub_flag", 21),
        ("qm_31_ops_mul_flag", 21),
        ("qm_31_ops_pointwise_mul_flag", 21),
        ("qm_31_ops_in_0_address", 21),
        ("qm_31_ops_in_1_address", 21),
        ("qm_31_ops_out_address", 21),
        ("qm_31_ops_mults", 21),
    ]
    .into_iter()
    .map(|(id, log_size)| (PreProcessedColumnId { id: id.to_string() }, log_size))
    .collect()
}

/// Builds the multiverifier circuit topology that verifies two proofs of `preprocessed_leaf`.
fn build_multiverifier_context(
    preprocessed_leaf: &PreprocessedCircuit,
    pcs_config: PcsConfig,
) -> FinalizedContext<NoValue> {
    assert_eq!(
        pcs_config.trace_lifting_log_size,
        preprocessed_leaf.trace_log_size() + pcs_config.fri_params.log_blowup_factor,
        "`pcs_config` must be the config of the proofs of the verified circuit"
    );
    let shared_config = shared_config(preprocessed_leaf.preprocessed_trace.log_sizes(), pcs_config);
    build_multiverifier_context_from_shared_config(&shared_config)
}

/// Builds a `NoValue` multiverifier and preprocesses it. The multiverifier is built by feeding it
/// two identical proofs of a circuit.
pub fn get_preprocessed_multiverifier_from_circuit(
    preprocessed_leaf_circuit: &PreprocessedCircuit,
    pcs_config: PcsConfig,
    target_padding: Option<ComponentSizes>,
) -> (PreprocessedCircuit, FinalizedContext<NoValue>) {
    let mut multiverifier_context =
        build_multiverifier_context(preprocessed_leaf_circuit, pcs_config);
    if let Some(target_padding) = target_padding {
        pad_to_targets(&mut multiverifier_context, &target_padding);
    }
    let preprocessed_multiverifier_circuit =
        PreprocessedCircuit::preprocess_circuit(&mut multiverifier_context);
    (preprocessed_multiverifier_circuit, multiverifier_context)
}
=======
use blake2::{Blake2s256, Digest};
use circuit_cairo_verifier::test_utils::privacy_pcs_config;
use circuit_common::finalize::{ComponentSizes, pad_to_targets};
use circuit_common::preprocessed::PreprocessedCircuit;
use circuit_prover::circuit_hash::compute_circuit_hash;
use circuit_verifier::multiverifier::{
    SharedConfig, build_multiverifier_context_from_shared_config, shared_config,
};
use circuit_verifier::statement::{all_circuit_components, circuit_component_log_sizes};
use circuits::context::FinalizedContext;
use circuits::ivalue::NoValue;
use circuits::utils::le_u32s_from_bytes;
use circuits_stark_verifier::order_hash_map::OrderedHashMap;
use stwo::core::fields::qm31::QM31;
use stwo::core::pcs::PcsConfig;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;

// Shared test fixtures: config constants, target padding sizes, and helpers used by the
// multiverifier test modules (`verify_test` and `backward_compatibility_test`).

const PRIVACY_CAIRO_VERIFIER_TRACE_LOG_SIZE: u32 = 21;
pub const LOG_BLOWUP_FACTOR: u32 = 3;
pub const PCS_CONFIG: PcsConfig =
    privacy_pcs_config(PRIVACY_CAIRO_VERIFIER_TRACE_LOG_SIZE, LOG_BLOWUP_FACTOR);
pub const TARGET_PADDING_SIZES: ComponentSizes = ComponentSizes {
    eq: 1 << 18,
    qm31_ops: 1 << 21,
    m31_to_u32: 1 << 18,
    triple_xor: 1 << 17,
    blake_g_gate: 1 << 21,
};
/// The number of preprocessed columns in a trace of a circuit.
pub const CIRCUIT_N_PREPROCESSED_COLUMNS: usize = 45;
/// The Cairo verifier circuit's output digest for the privacy proof fixture
/// (`test_data/multiverifier/proof_cairo.bin`): the eight words of the program's output
/// Blake2s digest, exposed directly (the output memory cells encode this digest).
pub const PRIVACY_CAIRO_VERIFIER_OUTPUT_DIGEST: [u32; 8] =
    [2238863647, 930608170, 3577551515, 250236175, 3905226011, 365840198, 2418738012, 3030158971];

/// The preprocessed root of the privacy Cairo verifier circuit.
pub const PRIVACY_CAIRO_VERIFIER_PREPROCESSED_ROOT: [u32; 8] =
    [3662199650, 1284820853, 2714052801, 3575693192, 1296687943, 2369838124, 1226656505, 71793914];

/// The preprocessed root of the multiverifier circuit.
pub const MULTIVERIFIER_PREPROCESSED_ROOT: [u32; 8] =
    [3861221926, 4170751744, 1492938158, 2014038052, 199113970, 214484648, 2053491592, 547761579];
/// A multiverifier proof verifying two identical Cairo verifier proofs.
pub const MULTIVERIFIER_OF_TWO_CAIRO_PROOFS_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../test_data/multiverifier/proof.bin");

/// Out-of-circuit implementation of [`circuits::blake::blake2s_u32s`].
pub fn native_blake_u32s(words: &[u32]) -> [u32; 8] {
    let mut hasher = Blake2s256::new();
    for word in words {
        hasher.update(word.to_le_bytes());
    }
    let hash: [u8; 32] = hasher.finalize().into();
    le_u32s_from_bytes(hash)
}

/// Computes the circuit hash for a given preprocessed root and shared config.
///
/// Returns the hash as a 32-bit word array as it is more convenient at the call sites.
pub fn leaf_circuit_hash(preprocessed_root: Blake2sHash, shared_config: &SharedConfig) -> [u32; 8] {
    let component_log_sizes = circuit_component_log_sizes(
        &all_circuit_components::<QM31>(),
        &shared_config.preprocessed_column_log_sizes,
    );
    let hash = compute_circuit_hash(
        &component_log_sizes,
        shared_config.pcs_config.fri_params.log_blowup_factor,
        preprocessed_root,
    );
    le_u32s_from_bytes(hash.0)
}

pub fn multiverifier_preprocessed_column_log_sizes() -> OrderedHashMap<PreProcessedColumnId, u32> {
    [
        ("bitwise_xor_4_0", 8),
        ("bitwise_xor_4_1", 8),
        ("bitwise_xor_4_2", 8),
        ("bitwise_xor_7_0", 14),
        ("bitwise_xor_7_1", 14),
        ("bitwise_xor_7_2", 14),
        ("seq_16", 16),
        ("bitwise_xor_8_0", 16),
        ("bitwise_xor_8_1", 16),
        ("bitwise_xor_8_2", 16),
        ("triple_xor_input_addr_0", 17),
        ("triple_xor_input_addr_1", 17),
        ("triple_xor_input_addr_2", 17),
        ("triple_xor_output_addr", 17),
        ("triple_xor_multiplicity", 17),
        ("eq_in0_address", 18),
        ("eq_in1_address", 18),
        ("m31_to_u32_input_addr", 18),
        ("m31_to_u32_output_addr", 18),
        ("m31_to_u32_multiplicity", 18),
        ("bitwise_xor_9_0", 18),
        ("bitwise_xor_9_1", 18),
        ("bitwise_xor_9_2", 18),
        ("bitwise_xor_10_0", 20),
        ("bitwise_xor_10_1", 20),
        ("bitwise_xor_10_2", 20),
        ("qm_31_ops_add_flag", 21),
        ("qm_31_ops_sub_flag", 21),
        ("qm_31_ops_mul_flag", 21),
        ("qm_31_ops_pointwise_mul_flag", 21),
        ("qm_31_ops_in_0_address", 21),
        ("qm_31_ops_in_1_address", 21),
        ("qm_31_ops_out_address", 21),
        ("qm_31_ops_mults", 21),
        ("blake_g_gate_input_addr_a", 21),
        ("blake_g_gate_input_addr_b", 21),
        ("blake_g_gate_input_addr_c", 21),
        ("blake_g_gate_input_addr_d", 21),
        ("blake_g_gate_input_addr_f0", 21),
        ("blake_g_gate_input_addr_f1", 21),
        ("blake_g_gate_output_addr_a", 21),
        ("blake_g_gate_output_addr_b", 21),
        ("blake_g_gate_output_addr_c", 21),
        ("blake_g_gate_output_addr_d", 21),
        ("blake_g_gate_multiplicity", 21),
    ]
    .into_iter()
    .map(|(id, log_size)| (PreProcessedColumnId { id: id.to_string() }, log_size))
    .collect()
}

/// Builds the multiverifier circuit topology that verifies two proofs of `preprocessed_leaf`.
fn build_multiverifier_context(
    preprocessed_leaf: &PreprocessedCircuit,
    pcs_config: PcsConfig,
) -> FinalizedContext<NoValue> {
    assert_eq!(
        pcs_config.trace_lifting_log_size,
        preprocessed_leaf.trace_log_size() + pcs_config.fri_params.log_blowup_factor,
        "`pcs_config` must be the config of the proofs of the verified circuit"
    );
    let shared_config = shared_config(preprocessed_leaf.preprocessed_trace.log_sizes(), pcs_config);
    build_multiverifier_context_from_shared_config(&shared_config)
}

/// Builds a `NoValue` multiverifier and preprocesses it. The multiverifier is built by feeding it
/// two identical proofs of a circuit.
pub fn get_preprocessed_multiverifier_from_circuit(
    preprocessed_leaf_circuit: &PreprocessedCircuit,
    pcs_config: PcsConfig,
    target_padding: Option<ComponentSizes>,
) -> (PreprocessedCircuit, FinalizedContext<NoValue>) {
    let mut multiverifier_context =
        build_multiverifier_context(preprocessed_leaf_circuit, pcs_config);
    if let Some(target_padding) = target_padding {
        pad_to_targets(&mut multiverifier_context, &target_padding);
    }
    let preprocessed_multiverifier_circuit =
        PreprocessedCircuit::preprocess_circuit(&mut multiverifier_context);
    (preprocessed_multiverifier_circuit, multiverifier_context)
}
>>>>>>> origin/sharp-8.0
