use circuit_cairo_verifier::test_utils::privacy_pcs_config;
use circuit_common::finalize::{ComponentSizes, pad_to_targets};
use circuit_common::preprocessed::PreprocessedCircuit;
use circuit_verifier::multiverifier::{
    SharedConfig, build_multiverifier_context_from_shared_config, shared_config,
};
pub use circuit_verifier::test_utils::native_blake_u32s;
use circuit_verifier::verify::CircuitConfig;
use circuits::context::FinalizedContext;
use circuits::ivalue::NoValue;
use circuits::utils::le_u32s_from_bytes;
use circuits_stark_verifier::order_hash_map::OrderedHashMap;
use stwo::core::pcs::PcsConfig;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleHasher;
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;

use crate::circuit_hash::compute_circuit_hash;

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
    ..ComponentSizes::ZERO
};
/// The number of preprocessed columns in a trace of a circuit.
pub const CIRCUIT_N_PREPROCESSED_COLUMNS: usize = 45;
/// The Cairo verifier circuit's output digest for the privacy proof fixture
/// (`test_data/multiverifier/proof_cairo.bin`): the eight words of the program's output
/// Blake2s digest, exposed directly (the output memory cells encode this digest).
pub const PRIVACY_CAIRO_VERIFIER_OUTPUT_DIGEST: [u32; 8] =
    [1796110251, 2202539595, 3549752946, 398333394, 4279560139, 1361659321, 2615954794, 4128287243];

/// The preprocessed root of the privacy Cairo verifier circuit.
pub const PRIVACY_CAIRO_VERIFIER_PREPROCESSED_ROOT: [u32; 8] =
    [2190274180, 1748319774, 3953850885, 2108691479, 961378014, 4160828598, 1718817306, 1200422519];

/// The preprocessed root of the multiverifier circuit.
pub const MULTIVERIFIER_PREPROCESSED_ROOT: [u32; 8] =
    [551995798, 2983122185, 990291044, 3593979168, 3154904559, 3310089839, 642914490, 2833526239];
/// A multiverifier proof verifying two identical Cairo verifier proofs.
pub const MULTIVERIFIER_OF_TWO_CAIRO_PROOFS_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../test_data/multiverifier/proof.bin");

/// Computes the circuit hash for a given preprocessed root and shared config.
///
/// Returns the hash as a 32-bit word array as it is more convenient at the call sites.
pub fn leaf_circuit_hash(preprocessed_root: Blake2sHash, shared_config: &SharedConfig) -> [u32; 8] {
    let circuit_config = shared_config.circuit_config();
    let hash = compute_circuit_hash::<Blake2sMerkleHasher>(
        &circuit_config.component_log_sizes,
        circuit_config.fri_params.log_blowup_factor,
        preprocessed_root,
    );
    le_u32s_from_bytes(hash.0)
}

/// The config of the circuits the multiverifier test fixtures verify: [`PCS_CONFIG`]'s FRI params
/// over circuits padded to [`TARGET_PADDING_SIZES`].
pub fn multiverifier_circuit_config() -> CircuitConfig {
    CircuitConfig::padded_to(PCS_CONFIG.fri_params, &TARGET_PADDING_SIZES)
}

/// The preprocessed layout of [`multiverifier_circuit_config`], spelled out.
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
    let shared_config = shared_config(CircuitConfig::padded_to(
        pcs_config.fri_params,
        &preprocessed_leaf.component_sizes,
    ));
    let circuit_config = shared_config.circuit_config();
    assert_eq!(circuit_config.pcs_config(), pcs_config);
    assert_eq!(
        circuit_config.preprocessed_column_log_sizes(),
        preprocessed_leaf.preprocessed_trace.log_sizes()
    );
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The derived config of the multiverifier fixtures is the one they were produced with.
    #[test]
    fn test_multiverifier_circuit_config() {
        let circuit_config = multiverifier_circuit_config();
        assert_eq!(circuit_config.pcs_config(), PCS_CONFIG);
        assert_eq!(
            circuit_config.preprocessed_column_log_sizes(),
            multiverifier_preprocessed_column_log_sizes()
        );
        assert_eq!(
            circuit_config.preprocessed_column_log_sizes().len(),
            CIRCUIT_N_PREPROCESSED_COLUMNS
        );
    }
}
