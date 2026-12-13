use std::sync::Arc;

use cairo_air::CairoProof;
use cairo_air::flat_claims::FlatClaim;
use circuit_verifier::zk_blinding::add_zk_blinding;
use circuits::context::{Context, FinalizedContext};
use circuits::hash::HashValue;
use circuits::ivalue::{IValue, NoValue};
use circuits::ops::Guess;
use circuits::utils::bytes_from_le_u32s;
use circuits_stark_verifier::constraint_eval::CircuitEval;
use circuits_stark_verifier::proof::{Proof, ProofConfig, empty_proof};
use circuits_stark_verifier::proof_from_stark_proof::proof_from_stark_proof;
use circuits_stark_verifier::verify::verify;
use indexmap::IndexMap;
use itertools::{Itertools, zip_eq};
use num_traits::Zero;
use stwo::core::fields::m31::M31;
use stwo::core::fields::qm31::QM31;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleHasher;
use stwo_cairo_common::preprocessed_columns::preprocessed_trace::PreProcessedTraceVariant;

use crate::all_components::all_components;
use crate::statement::{
    AUX_DATA_FIXED_LEN, CairoStatement, MEMORY_VALUES_LIMBS, serialize_aux_data, to_component_vec,
};

/// Logup security is defined by the `QM31` space (~124 bits) + `INTERACTION_POW_BITS` -
/// log2(number of relation terms).
/// The number of relation terms is defined as n_terms * n_relations * n_uses, where:
/// n_terms = number of terms in each relation (the size of the relation entry) < 2^7,
/// n_relations = number of different relations ids < 2^6,
/// n_uses is bounded by the characteristic of the field = 2^31.
/// E.g. assuming a 100-bit security target, the witness may contain up to
/// 1 << (24 + INTERACTION_POW_BITS) relation terms.
pub const INTERACTION_POW_BITS: u32 = 24;

/// Returns the `Blake2sMerkleChannel` commitment to the `CanonicalSmall` preprocessed trace
/// for the given log blowup factor. `export_circuit_cairo_verifier_preprocessed_roots` generates
/// the roots checked by `test_circuit_cairo_preprocessed_roots_up_to_date`.
pub fn canonical_small_cairo_preprocessed_root(log_blowup_factor: u32) -> HashValue<QM31> {
    let root = match log_blowup_factor {
        1 => [
            1712426246, 3975215561, 3393287716, 971513401, 2481352801, 3435847491, 949366627,
            3962244455,
        ],
        2 => [
            1339935525, 1265118357, 1284994137, 2854722301, 3594581873, 3353940013, 4006659842,
            3223691736,
        ],
        3 => [
            2271225220, 1855536874, 1802924152, 654143153, 3715309987, 1517124483, 206973071,
            750452746,
        ],
        _ => panic!("Unsupported log_blowup_factor: {log_blowup_factor}"),
    };
    root.into()
}

/// How many M31s of information about the trace are present in the proof, excluding query
/// answers. This accounts for 2 OODS queries (4 each since their answers are in QM31) +
/// 2 M31s extra for safety.
pub const NON_QUERY_INFO_LEAK: usize = 10;

/// Configuration for the circuit that verifies the Cairo AIR.
///
/// Bundles everything the verifier needs that is fixed for a given Cairo program and proof
/// configuration: the STARK parameters, the program itself, and the preprocessed trace root.
pub struct CairoVerifierConfig {
    /// STARK proof configuration (component shapes, FRI parameters, PoW bits, etc.).
    pub proof_config: ProofConfig,
    /// One flag per component in the full list of components (in the order returned by
    /// `all_components()`), indicating whether it is enabled.
    pub enabled_bits: Vec<bool>,
    /// The Cairo program being verified. Each memory cell is encoded as `MEMORY_VALUES_LIMBS`
    /// nine-bit M31 limbs.
    pub program: Arc<[[M31; MEMORY_VALUES_LIMBS]]>,
    /// Merkle root of the preprocessed (constant) trace columns.
    pub cairo_preprocessed_root: HashValue<QM31>,
    /// Which preprocessed trace variant to use.
    pub preprocessed_trace_variant: PreProcessedTraceVariant,
    /// Amount of ZK blinding to add to the verifier circuit. To be effective, should be >= the
    /// number of zk blinding rows added to the circuit verifier components.
    /// None disables ZK blinding.
    pub zk_blinding_amount: Option<usize>,
}

/// Verifies a [Proof] for a fixed [CairoVerifierConfig].
pub fn verify_fixed_cairo_circuit(
    verifier_config: &CairoVerifierConfig,
    proof: Proof<QM31>,
    serialized_aux_data: Vec<M31>,
    output_hash: Blake2sHash,
) -> Result<FinalizedContext<QM31>, String> {
    let context = build_and_fill_cairo_verifier_circuit(
        verifier_config,
        proof,
        serialized_aux_data,
        output_hash,
    );

    // Check the verifier circuit gates topology only in test mode.
    #[cfg(test)]
    context.check_vars_used();
    #[cfg(test)]
    context.circuit().check_yields();
    // Always validate the circuit values.
    if !context.is_circuit_valid() {
        return Err("Verification failed".to_string());
    }
    Ok(context)
}

/// Returns the entries of [`all_components`] whose corresponding bit in `enabled_bits` is set,
/// preserving the order of [`all_components`].
pub fn enabled_components<V: IValue>(
    enabled_bits: &[bool],
) -> IndexMap<&'static str, Box<dyn CircuitEval<V>>> {
    zip_eq(all_components::<V>(), enabled_bits)
        .filter_map(|((name, component), &enabled)| enabled.then_some((name, component)))
        .collect()
}

/// Builds the Cairo verifier circuit context and sets its values from the given proof.
///
/// The circuit topology depends only on `verifier_config`. The proof,
/// claim and output are used to set the inputs to the circuit.
///
/// The context can be used for proof verification or recursive proving.
pub fn build_and_fill_cairo_verifier_circuit(
    verifier_config: &CairoVerifierConfig,
    proof: Proof<QM31>,
    serialized_aux_data: Vec<M31>,
    output_hash: Blake2sHash,
) -> FinalizedContext<QM31> {
    let config = &verifier_config.proof_config;

    let mut context = Context::new();
    let statement = CairoStatement::<QM31>::new(
        &mut context,
        serialized_aux_data,
        HashValue::<QM31>::from(output_hash),
        verifier_config.program.clone(),
        verifier_config.enabled_bits.clone(),
        verifier_config.cairo_preprocessed_root.clone(),
        verifier_config.preprocessed_trace_variant,
    );

    let proof_vars = proof.guess(&mut context);
    verify(&mut context, &proof_vars, config, &statement);

    let mut finalized_context = context.finalize(false);

    if let Some(zk_blinding_size) = verifier_config.zk_blinding_amount {
        let zk_blinding_seed = bytes_from_le_u32s(proof.trace_root.0.map(|w| w.raw().unpack_u32()));
        add_zk_blinding(&mut finalized_context, zk_blinding_seed, zk_blinding_size);
    }
    finalized_context
}

/// Builds the Cairo verifier circuit topology without needing a proof.
///
/// The circuit structure is deterministic given the verifier config, so we can construct it using
/// [NoValue] and an [empty_proof].
pub fn build_cairo_verifier_circuit(
    verifier_config: &CairoVerifierConfig,
) -> FinalizedContext<NoValue> {
    let config = &verifier_config.proof_config;

    let program_len = verifier_config.program.len();
    let n_components = verifier_config.enabled_bits.iter().filter(|b| **b).count();
    let serialized_aux_data = vec![M31::zero(); AUX_DATA_FIXED_LEN + program_len + n_components];

    let mut context: Context<NoValue> = Context::new();
    let statement = CairoStatement::new(
        &mut context,
        serialized_aux_data,
        HashValue::no_value(),
        verifier_config.program.clone(),
        verifier_config.enabled_bits.clone(),
        verifier_config.cairo_preprocessed_root.clone(),
        verifier_config.preprocessed_trace_variant,
    );

    let proof_vars = empty_proof(config).guess(&mut context);
    verify(&mut context, &proof_vars, config, &statement);

    let mut finalized_context = context.finalize(false);

    if let Some(zk_blinding_amount) = verifier_config.zk_blinding_amount {
        let zk_blinding_seed = [0; 32];
        add_zk_blinding(&mut finalized_context, zk_blinding_seed, zk_blinding_amount);
    }
    finalized_context
}

/// Converts a [CairoProof] to a [Proof] and serialized aux data for the circuit verifier.
pub fn prepare_cairo_proof_for_circuit_verifier(
    proof: &CairoProof<Blake2sMerkleHasher>,
) -> (Proof<QM31>, Vec<M31>) {
    let CairoProof {
        claim,
        interaction_pow,
        interaction_claim,
        extended_stark_proof,
        channel_salt,
        preprocessed_trace_variant,
    } = proof;

    let flat_claim = claim.flatten_claim();
    let FlatClaim { component_enable_bits, component_log_sizes, public_data: _ } = &flat_claim;
    let claimed_sums = interaction_claim.flatten_interaction_claim();

    let components = all_components::<QM31>()
        .into_iter()
        .zip_eq(component_enable_bits)
        .filter_map(|(component, enable)| enable.then_some(component))
        .collect::<IndexMap<_, _>>();

    let proof_config = ProofConfig::new(
        &to_component_vec(&components),
        preprocessed_trace_variant.n_columns(),
        &extended_stark_proof.proof.config,
        INTERACTION_POW_BITS,
    );

    debug_assert_eq!(component_log_sizes.len(), proof_config.n_components());
    debug_assert_eq!(claimed_sums.len(), proof_config.n_components());

    let proof = proof_from_stark_proof(
        extended_stark_proof,
        &proof_config,
        claimed_sums,
        *interaction_pow,
        *channel_salt,
    );

    let serialized_aux_data = serialize_aux_data(&flat_claim);

    (proof, serialized_aux_data)
}
