//! A circuit without SHA-256 gates has the proof of the eleven-component AIR, and a circuit with
//! SHA-256 gates has exactly the three SHA-256 components present on top of those.

use circuit_common::finalize::compute_padded_sizes;
use circuit_common::preprocessed::{PreprocessedCircuit, layout_from_component_sizes};
use circuit_verifier::circuit_components::ComponentId;
use circuit_verifier::circuit_hash::config_words;
use circuit_verifier::component_log_sizes::ComponentLogSizes;
use circuit_verifier::verify::CircuitConfig;
use circuits::context::FinalizedContext;
use circuits::utils::le_u32s_from_bytes;
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;
use stwo::core::vcs::blake2_hash::{Blake2sHash, Blake2sHasher};
use stwo::core::vcs_lifted::Hasher;
use stwo::core::vcs_lifted::blake2_merkle::{Blake2sMerkleChannel, Blake2sMerkleHasher};
use stwo::prover::backend::simd::m31::N_LANES;

use crate::prover::test::build_blake_g_gate_context;
use crate::prover::{CircuitProver, prepare_circuit_proof_for_circuit_verifier};
use crate::test_utils::{
    assert_rejected_by_shape_check, build_sha256_context, preprocessed_root_from_proof,
    prove_for_circuit_verifier, with_component,
};

/// The eleven mandatory components, in `ComponentId` order.
const MANDATORY_COMPONENTS: [&str; 11] = [
    "eq",
    "qm_31_ops",
    "triple_xor",
    "m_31_to_u_32",
    "blake_g_gate",
    "verify_bitwise_xor_8",
    "verify_bitwise_xor_12",
    "verify_bitwise_xor_4",
    "verify_bitwise_xor_7",
    "verify_bitwise_xor_9",
    "range_check_16",
];

/// The optional SHA-256 components, in `ComponentId` order.
const SHA256_COMPONENTS: [&str; 3] = ["u_32_add", "sha_256_schedule", "sha_256_rounds"];

/// The AIR and proof shape of one proof of a circuit, everything the optional components could
/// change.
#[derive(Debug, PartialEq, Eq)]
struct ProofShape {
    present_components: Vec<&'static str>,
    n_preprocessed_columns: usize,
    /// `(trace_columns, interaction_columns)` per present component.
    component_shapes: Vec<(usize, usize)>,
    n_trace_columns: usize,
    n_interaction_columns: usize,
    trace_log_size: u32,
    /// The log sizes the circuit verifier packs, one per present component.
    packed_log_sizes: Vec<u32>,
    /// The circuit-hash config bytes, padding included.
    config_bytes: Vec<u8>,
    circuit_hash: [u32; 8],
    preprocessed_root: [u32; 8],
    stark_proof_size_estimate: usize,
    /// The Blake2s hash of the `Debug` rendering of the stwo proof.
    stark_proof_digest: [u32; 8],
    /// The lengths of the circuit-verifier proof's claimed sums and OODS values (preprocessed,
    /// trace, interaction).
    circuit_verifier_proof_lens: [usize; 4],
    /// The Blake2s hash of the `Debug` rendering of the circuit-verifier proof.
    circuit_verifier_proof_digest: [u32; 8],
}

/// The little-endian bytes of `words`.
fn le_bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

fn debug_digest(value: &impl std::fmt::Debug) -> [u32; 8] {
    le_u32s_from_bytes(Blake2sHasher::hash(format!("{value:?}").as_bytes()).0)
}

/// The circuit hash over the config `words` and `preprocessed_root`: the Blake2s hash of the words
/// followed by the root. Re-derived here independently of the prover's circuit-hash computation.
fn circuit_hash_over(words: &[u32], preprocessed_root: [u32; 8]) -> [u32; 8] {
    let preprocessed_root: Blake2sHash = preprocessed_root.into();
    let hash = Blake2sMerkleHasher::hash_u32s_followed_by_digest(words, preprocessed_root);
    le_u32s_from_bytes(hash.0)
}

/// The names of the components present in `component_log_sizes`.
fn present_component_names(component_log_sizes: &ComponentLogSizes) -> Vec<&'static str> {
    component_log_sizes.ids().map(ComponentId::name).collect()
}

/// Proves `context` and returns the shape of the proof.
fn prove_and_get_shape(mut context: FinalizedContext<QM31>) -> ProofShape {
    context.validate_circuit();
    let prover = CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
    let circuit_proof = prover.prove_circuit(context.values()).unwrap();
    let circuit_config = prover.circuit_config();
    let component_log_sizes = &circuit_config.component_log_sizes;
    assert_eq!(circuit_config.pcs_config(), circuit_proof.pcs_config);
    let config = circuit_config.proof_config();
    let log_blowup_factor = circuit_proof.pcs_config.fri_params.log_blowup_factor;
    let circuit_hash: [u32; 8] = le_u32s_from_bytes(circuit_proof.circuit_hash.0);
    let preprocessed_root = preprocessed_root_from_proof(&circuit_proof);
    let stark_proof_size_estimate = circuit_proof.stark_proof.proof.size_estimate();
    let stark_proof_digest = debug_digest(&circuit_proof.stark_proof.proof);

    let (proof, _) = prepare_circuit_proof_for_circuit_verifier(circuit_proof, circuit_config);
    proof.validate_structure(&config);

    ProofShape {
        present_components: present_component_names(component_log_sizes),
        n_preprocessed_columns: config.n_preprocessed_columns,
        component_shapes: config
            .component_shapes
            .iter()
            .map(|shape| (shape.trace_columns, shape.interaction_columns))
            .collect(),
        n_trace_columns: config.n_trace_columns,
        n_interaction_columns: config.n_interaction_columns,
        trace_log_size: config.fri.trace_log_size,
        packed_log_sizes: component_log_sizes.log_sizes().collect(),
        config_bytes: le_bytes(&config_words(log_blowup_factor, component_log_sizes)),
        circuit_hash,
        preprocessed_root,
        stark_proof_size_estimate,
        stark_proof_digest,
        circuit_verifier_proof_lens: [
            proof.claimed_sums.len(),
            proof.preprocessed_columns_at_oods.len(),
            proof.trace_at_oods.len(),
            proof.interaction_at_oods.len(),
        ],
        circuit_verifier_proof_digest: debug_digest(&proof),
    }
}

/// The shape of the proof of [`build_blake_g_gate_context`] under `FriParams::test_params()`:
/// the eleven-component AIR with no optional component.
///
/// The values are those of [`prove_and_get_shape`] on that circuit, cross-checked against the
/// goldens: `preprocessed_root` is the pinned root of
/// `test_prove_and_circuit_verify_blake_g_gate_context`, and `config_bytes` has the layout of
/// `GOLDEN_CONFIG_BYTES` in `circuit_hash_test.rs` (`log_blowup_factor` then one log-size byte per
/// component).
fn blake_g_gate_proof_shape_without_sha256() -> ProofShape {
    ProofShape {
        present_components: MANDATORY_COMPONENTS.to_vec(),
        n_preprocessed_columns: 45,
        component_shapes: vec![
            (4, 4),
            (12, 8),
            (20, 24),
            (4, 12),
            (52, 52),
            (2, 4),
            (16, 32),
            (1, 4),
            (1, 4),
            (1, 4),
            (1, 4),
        ],
        n_trace_columns: 114,
        n_interaction_columns: 152,
        trace_log_size: 20,
        packed_log_sizes: vec![4, 9, 4, 4, 4, 16, 20, 8, 14, 18, 16],
        config_bytes: vec![1, 4, 9, 4, 4, 4, 16, 20, 8, 14, 18, 16],
        circuit_hash: [
            2135782504, 2365196266, 3402124258, 3907723934, 2933142396, 3451162885, 2602531994,
            2616855351,
        ],
        preprocessed_root: [
            2845429778, 2218835085, 1205125096, 2501607039, 240595925, 1726247725, 2770929447,
            238604015,
        ],
        stark_proof_size_estimate: 35212,
        stark_proof_digest: [
            3530466776, 2879507077, 3762277343, 3262532722, 3675935863, 3104816208, 4136760236,
            2145122016,
        ],
        circuit_verifier_proof_lens: [11, 45, 114, 152],
        circuit_verifier_proof_digest: [
            4274695184, 2649480580, 3922834601, 4053370278, 3418644312, 1122934140, 3229165920,
            760487526,
        ],
    }
}

/// A circuit without SHA-256 gates gets the proof of the eleven-component AIR: the eleven
/// components, the pinned proof config and claim shape, the pinned circuit hash and a proof whose
/// stwo and circuit-verifier forms hash to the pinned digests.
#[test]
fn test_non_sha256_proof_is_unchanged() {
    let shape = prove_and_get_shape(build_blake_g_gate_context().finalize(false));
    let expected = blake_g_gate_proof_shape_without_sha256();

    // The parts the optional components are about, checked one by one for a clear failure.
    assert_eq!(shape.present_components, expected.present_components);
    assert_eq!(shape.component_shapes, expected.component_shapes);
    assert_eq!(shape.packed_log_sizes, expected.packed_log_sizes);
    assert_eq!(shape.circuit_verifier_proof_lens[0], MANDATORY_COMPONENTS.len());
    assert_eq!(shape.config_bytes, expected.config_bytes);
    assert_eq!(shape.circuit_hash, expected.circuit_hash);
    assert_eq!(shape, expected);

    // The config layout without optional components: `log_blowup_factor`, then one log-size byte
    // per component, and the circuit hash over it and the preprocessed root.
    let log_blowup_factor = FriParams::test_params().log_blowup_factor;
    let pre_optional_bytes = chain_bytes(log_blowup_factor, &expected.packed_log_sizes);
    assert_eq!(shape.config_bytes, pre_optional_bytes);
    let pre_optional_words = pre_optional_bytes
        .chunks(4)
        .map(|chunk| u32::from_le_bytes(chunk.try_into().unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(circuit_hash_over(&pre_optional_words, shape.preprocessed_root), shape.circuit_hash);
}

/// `log_blowup_factor` then `log_sizes`, one byte each.
fn chain_bytes(log_blowup_factor: u32, log_sizes: &[u32]) -> Vec<u8> {
    std::iter::once(log_blowup_factor).chain(log_sizes.iter().copied()).map(|b| b as u8).collect()
}

/// A circuit with SHA-256 gates has exactly the three SHA-256 components present on top of the
/// eleven, in the component set declared by its padded sizes (whose layout is the one the
/// prover commits to), and its proof has exactly three more claimed sums than the proof of a
/// circuit without them. Its circuit-hash config has exactly a mask byte and three log-size
/// bytes more than the same circuit's without them, and the prover's circuit hash is over that
/// config.
#[test]
fn test_sha256_context_has_three_more_present_components() {
    let sizes = compute_padded_sizes(&build_sha256_context(b"abc").finalize(false));
    assert!(
        [sizes.u32_add, sizes.sha256_schedule, sizes.sha256_rounds].iter().all(|&size| size > 0)
    );
    let layout = layout_from_component_sizes(&sizes);

    // The layout is the one the prover commits to.
    let preprocessed =
        PreprocessedCircuit::preprocess_circuit(&mut build_sha256_context(b"abc").finalize(false));
    let prover_layout = preprocessed.preprocessed_trace.log_sizes();
    assert_eq!(prover_layout.keys().collect::<Vec<_>>(), layout.keys().collect::<Vec<_>>());
    assert_eq!(prover_layout.values().collect::<Vec<_>>(), layout.values().collect::<Vec<_>>());

    // A circuit without SHA-256 gates has the SHA-256 components absent.
    let non_sha256_sizes = compute_padded_sizes(&build_blake_g_gate_context().finalize(false));
    assert_eq!(
        [
            non_sha256_sizes.u32_add,
            non_sha256_sizes.sha256_schedule,
            non_sha256_sizes.sha256_rounds
        ],
        [0; 3]
    );
    assert_eq!(
        present_component_names(&ComponentLogSizes::from_padded_sizes(&non_sha256_sizes)),
        MANDATORY_COMPONENTS
    );

    // Exactly the three SHA-256 components are present on top of the eleven.
    let component_log_sizes = ComponentLogSizes::from_padded_sizes(&sizes);
    assert_eq!(
        present_component_names(&component_log_sizes),
        [MANDATORY_COMPONENTS.as_slice(), SHA256_COMPONENTS.as_slice()].concat()
    );
    let circuit_config = CircuitConfig {
        fri_params: FriParams::test_params(),
        component_log_sizes: component_log_sizes.clone(),
    };
    assert_eq!(circuit_config.preprocessed_column_log_sizes(), layout);
    let config = circuit_config.proof_config();
    assert_eq!(config.n_components(), MANDATORY_COMPONENTS.len() + 3);

    // The config bytes: the same circuit's without the SHA-256 components, then the mask byte
    // (all three bits) and the three log sizes; 12 + 4 bytes, so no padding on either.
    let log_blowup_factor = FriParams::test_params().log_blowup_factor;
    let without_sha256 = ComponentLogSizes::new(
        component_log_sizes.iter().filter(|(id, _)| !id.is_optional()).collect(),
    );
    let bytes = le_bytes(&config_words(log_blowup_factor, &component_log_sizes));
    let bytes_without_sha256 = le_bytes(&config_words(log_blowup_factor, &without_sha256));
    assert_eq!(bytes_without_sha256.len(), 1 + MANDATORY_COMPONENTS.len());
    let sha256_log_sizes =
        [ComponentId::U32Add, ComponentId::Sha256Schedule, ComponentId::Sha256Rounds].map(|id| {
            component_log_sizes.get(id).expect(
                "the SHA-256 padded sizes are asserted non-zero above, so the components are \
                 present",
            )
        });
    let expected = [
        bytes_without_sha256.as_slice(),
        &[0b111],
        &sha256_log_sizes.map(|log_size| log_size as u8),
    ]
    .concat();
    assert_eq!(bytes, expected);

    // The proof: the three SHA-256 components on top of the eleven, three more claimed sums
    // than the non-SHA-256 proof, and the circuit hash over the config with the mask byte.
    let shape = prove_and_get_shape(build_sha256_context(b"abc").finalize(false));
    let non_sha256_shape = blake_g_gate_proof_shape_without_sha256();
    assert_eq!(shape.present_components, present_component_names(&component_log_sizes));
    assert_eq!(shape.component_shapes.len(), MANDATORY_COMPONENTS.len() + 3);
    assert_eq!(
        shape.circuit_verifier_proof_lens[0],
        non_sha256_shape.circuit_verifier_proof_lens[0] + 3
    );
    assert_eq!(shape.packed_log_sizes, component_log_sizes.log_sizes().collect::<Vec<_>>());
    assert_eq!(shape.config_bytes, bytes);
    assert_eq!(
        circuit_hash_over(
            &config_words(log_blowup_factor, &component_log_sizes),
            shape.preprocessed_root
        ),
        shape.circuit_hash
    );
}

/// A proof of a circuit without SHA-256 gates, verified under its prover's config with `u32_add`
/// additionally declared (at 16 rows, the smallest padded size), is rejected by the verifier's
/// check of the proof's shape against the declared one: `Proof::validate_structure`, the first
/// step of the STARK verifier, asserts that the proof has exactly one claimed sum per declared
/// component (and then the declared numbers of OODS values and decommitted columns). The check
/// exists because the verifier circuit's topology is fixed by the declared config: it reads one
/// claimed sum and the columns of each declared component and evaluates the constraints of
/// exactly those components, so a proof of another shape cannot be laid out in it. Declaring an
/// extra component adds a claimed sum and columns the proof does not have, so this check fires
/// before anything is mixed into the transcript.
///
/// The proof is converted with the prover's config, as the prover hands it over; only the
/// verifier's declared set is wrong.
#[test]
fn test_non_sha256_proof_is_rejected_with_u32_add_declared() {
    let (circuit_config, preprocessed_root, proof, public_data) =
        prove_for_circuit_verifier(build_blake_g_gate_context().finalize(false));
    assert!(!circuit_config.component_log_sizes.contains(ComponentId::U32Add));

    let wrong_config = with_component(&circuit_config, ComponentId::U32Add, Some(N_LANES.ilog2()));
    assert_eq!(wrong_config.proof_config().n_components(), proof.claimed_sums.len() + 1);
    assert_rejected_by_shape_check(
        &circuit_config,
        wrong_config,
        preprocessed_root,
        proof,
        public_data,
    );
}
