use std::sync::{Arc, OnceLock};

use circuit_common::Qm31OpsTraceGenerator;
use circuit_common::preprocessed::PreprocessedCircuit;
use circuit_verifier::circuit_claim::{CircuitInteractionElements, logup_sum};
use circuit_verifier::circuit_proof::CircuitProof;
use circuit_verifier::statement::{
    INTERACTION_POW_BITS, all_circuit_components, circuit_component_log_sizes, to_component_array,
};
use circuit_verifier::verify::CircuitPublicData;
use circuits::context::FinalizedContext;
use circuits::hash::DIGEST_N_WORDS;
use circuits::ivalue::IValue;
use circuits_stark_verifier::proof::{Proof, ProofConfig};
use circuits_stark_verifier::proof_from_stark_proof::proof_from_stark_proof;
use num_traits::Zero;
use stwo::core::channel::{Channel, MerkleChannel};
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::{FriConfig, FriParams};
use stwo::core::pcs::PcsConfig;
use stwo::core::proof_of_work::GrindOps;
use stwo::core::utils::MaybeOwned;
use stwo::core::vcs_lifted::Hasher;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleHasher;
use stwo::prover::backend::BackendForChannel;
pub use stwo::prover::backend::simd::SimdBackend;
use stwo::prover::caches::ProverCaches;
pub use stwo::prover::mempool::BaseColumnPool;
use stwo::prover::poly::circle::PolyOps;
use stwo::prover::poly::twiddles::TwiddleTree;
use stwo::prover::{CommitmentSchemeProver, CommitmentTreeProver, ProvingError, prove_ex};
use stwo_constraint_framework::PREPROCESSED_TRACE_IDX;

use crate::circuit_air::circuit_components::CircuitComponents;
use crate::circuit_hash::compute_circuit_hash;
use crate::witness::trace::{TraceGenerator, write_interaction_trace, write_trace};

#[cfg(test)]
#[path = "prover_test.rs"]
pub mod test;

/// Proves one circuit under one [`FriParams`].
///
/// A prover is built for one circuit and one set of FRI parameters, which together determine its
/// [`PcsConfig`]. It can prove that circuit any number of times and cannot prove another one.
///
/// The prover keeps the circuit's preprocessed tree, the twiddles and a column pool between
/// proofs, so only the first proof pays for them. Use [`Self::with_caches`] to share the twiddles
/// and the column pool with other provers.
pub struct CircuitProver<MC: MerkleChannel>
where
    SimdBackend: BackendForChannel<MC>,
{
    preprocessed_circuit: PreprocessedCircuit,
    pcs_config: PcsConfig,
    caches: Arc<ProverCaches<SimdBackend>>,
    preprocessed_tree: OnceLock<CommitmentTreeProver<SimdBackend, MC>>,
}

impl<MC: MerkleChannel> CircuitProver<MC>
where
    SimdBackend: BackendForChannel<MC>,
{
    /// The prover of `context`'s circuit under `fri_params`.
    ///
    /// Pads `context` as [`PreprocessedCircuit::preprocess_circuit`] does, so the values to prove
    /// are the ones a context holds after the same padding.
    pub fn new(context: &mut FinalizedContext<impl IValue>, fri_params: FriParams) -> Self {
        Self::with_caches(context, fri_params, Default::default())
    }

    /// [`Self::new`] with `caches` shared with other provers.
    pub fn with_caches(
        context: &mut FinalizedContext<impl IValue>,
        fri_params: FriParams,
        caches: Arc<ProverCaches<SimdBackend>>,
    ) -> Self {
        let preprocessed_circuit = PreprocessedCircuit::preprocess_circuit(context);
        let pcs_config = PcsConfig::from_fri_config(FriConfig {
            params: fri_params,
            trace_log_size: preprocessed_circuit.trace_log_size(),
        });
        Self { preprocessed_circuit, pcs_config, caches, preprocessed_tree: OnceLock::new() }
    }

    /// The caches this prover uses, to hand to [`Self::with_caches`] of another prover.
    pub fn caches(&self) -> &Arc<ProverCaches<SimdBackend>> {
        &self.caches
    }

    pub fn preprocessed_circuit(&self) -> &PreprocessedCircuit {
        &self.preprocessed_circuit
    }

    pub fn pcs_config(&self) -> PcsConfig {
        self.pcs_config
    }

    /// The root of the preprocessed tree every proof of this circuit commits to.
    pub fn preprocessed_root(&self) -> <MC::H as Hasher>::Hash {
        self.preprocessed_tree().commitment.root()
    }

    /// The hash every proof of this circuit mixes into its channel: the circuit's identity under
    /// `pcs_config`, see [`compute_circuit_hash`].
    pub fn circuit_hash(&self) -> <MC::H as Hasher>::Hash {
        let component_log_sizes = circuit_component_log_sizes(
            &all_circuit_components::<QM31>(),
            &self.preprocessed_circuit.preprocessed_trace.log_sizes(),
        );
        compute_circuit_hash::<MC::H>(
            &component_log_sizes,
            self.pcs_config.fri_params.log_blowup_factor,
            self.preprocessed_root(),
        )
    }

    /// Twiddles for the evaluation domain of the circuit's tallest column.
    ///
    /// Panics if no canonic coset is as large as that domain.
    fn twiddles(&self) -> Arc<TwiddleTree<SimdBackend>> {
        self.caches
            .twiddles
            .get(
                self.preprocessed_circuit.trace_log_size()
                    + self.pcs_config.fri_params.log_blowup_factor,
            )
            .expect("The circuit's evaluation domain is larger than any canonic coset")
    }

    fn preprocessed_tree(&self) -> &CommitmentTreeProver<SimdBackend, MC> {
        self.preprocessed_tree.get_or_init(|| {
            let preprocessed_trace =
                self.preprocessed_circuit.preprocessed_trace.get_trace::<SimdBackend>();
            let twiddles = self.twiddles();
            let preprocessed_trace_polys =
                SimdBackend::interpolate_columns(preprocessed_trace, &twiddles);
            let store_polynomials_coefficients = true;
            CommitmentTreeProver::<SimdBackend, MC>::new(
                preprocessed_trace_polys,
                self.pcs_config.fri_params.log_blowup_factor,
                &twiddles,
                store_polynomials_coefficients,
                self.pcs_config.preprocessed_lifting_log_size,
                &self.caches.base_column_pool,
            )
        })
    }

    pub fn prove_circuit(&self, values: &[QM31]) -> Result<CircuitProof<MC::H>, ProvingError> {
        let PreprocessedCircuit { preprocessed_trace, first_permutation_row, n_outputs } =
            &self.preprocessed_circuit;
        assert_eq!(*n_outputs, DIGEST_N_WORDS, "The circuit must output a 256-bit digest.");
        let trace_generator = TraceGenerator {
            qm31_ops_trace_generator: Qm31OpsTraceGenerator {
                first_permutation_row: *first_permutation_row,
            },
        };
        let pcs_config = self.pcs_config;

        // Setup protocol.
        let channel = &mut MC::C::default();

        // Mix channel salt. Note that we first reduce it modulo `M31::P`, then cast it as QM31.
        let channel_salt = 0_u32;
        channel.mix_felts(&[channel_salt.into()]);
        pcs_config.fri_params.mix_into(channel);
        let twiddles = self.twiddles();
        let mut commitment_scheme = CommitmentSchemeProver::<SimdBackend, MC>::with_memory_pool(
            pcs_config,
            &twiddles,
            &self.caches.base_column_pool,
        );

        commitment_scheme.set_store_polynomials_coefficients();

        let preprocessed_tree = self.preprocessed_tree();

        // Grab the preprocessed root for the circuit hash before it is consumed by `commit_tree`
        // below.
        let preprocessed_root = preprocessed_tree.commitment.root();

        // Preprocessed trace.
        commitment_scheme.commit_tree(MaybeOwned::Borrowed(preprocessed_tree), channel);

        // Base trace.
        let mut tree_builder = commitment_scheme.tree_builder();
        let (claim, component_log_sizes, interaction_generator) = write_trace(
            values,
            preprocessed_trace.clone(),
            &mut tree_builder,
            &trace_generator,
            &twiddles,
        );

        let circuit_hash = compute_circuit_hash::<MC::H>(
            &component_log_sizes,
            pcs_config.fri_params.log_blowup_factor,
            preprocessed_root,
        );
        MC::mix_hash(channel, circuit_hash);
        claim.mix_into(channel);
        tree_builder.commit(channel);

        // Draw interaction elements.
        let interaction_pow_nonce = SimdBackend::grind(channel, INTERACTION_POW_BITS);
        channel.mix_u64(interaction_pow_nonce);
        let interaction_elements = CircuitInteractionElements::draw(channel);

        // Interaction trace.
        let mut tree_builder = commitment_scheme.tree_builder();
        let interaction_claim = write_interaction_trace(
            &component_log_sizes,
            interaction_generator,
            &mut tree_builder,
            &interaction_elements,
            &twiddles,
        );

        // Validate lookup argument.
        assert_eq!(logup_sum(&claim, &interaction_claim, &interaction_elements), QM31::zero());

        interaction_claim.mix_into(channel);
        tree_builder.commit(channel);
        // Component provers.
        let circuit_components = CircuitComponents::new(
            &interaction_elements,
            &interaction_claim,
            &component_log_sizes,
            &preprocessed_trace.ids(),
        );
        let components = circuit_components.component_provers();

        // Prove stark.
        let stark_proof =
            prove_ex::<SimdBackend, _>(&components, channel, commitment_scheme, true)?;
        Ok(CircuitProof {
            pcs_config,
            claim,
            interaction_pow_nonce,
            interaction_claim,
            stark_proof,
            channel_salt,
            circuit_hash,
        })
    }
}

pub fn prepare_circuit_proof_for_circuit_verifier(
    circuit_proof: CircuitProof<Blake2sMerkleHasher>,
) -> (Proof<QM31>, CircuitPublicData<QM31>) {
    let CircuitProof {
        pcs_config,
        claim,
        interaction_pow_nonce,
        interaction_claim,
        stark_proof,
        channel_salt,
        circuit_hash: _,
    } = circuit_proof;

    let public_data = CircuitPublicData { output_digest: claim.output_digest.into() };

    let proof_config = ProofConfig::new(
        &to_component_array(&all_circuit_components::<QM31>()),
        stark_proof.proof.sampled_values[PREPROCESSED_TRACE_IDX].len(),
        &pcs_config,
        INTERACTION_POW_BITS,
    );

    let proof = proof_from_stark_proof(
        &stark_proof,
        &proof_config,
        interaction_claim.claimed_sums.into_array().to_vec(),
        interaction_pow_nonce,
        channel_salt,
    );
    (proof, public_data)
}
