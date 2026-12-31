use std::fs::read_to_string;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, OnceLock};

use anyhow::Result;
use cairo_air::CairoProof;
use cairo_air::cairo_components::CairoComponents;
use cairo_air::claims::{CairoClaim, logup_sum};
use cairo_air::relations::CommonLookupElements;
use cairo_air::utils::{ProofFormat, serialize_proof_to_file};
use cairo_air::verifier::{INTERACTION_POW_BITS, verify_cairo_ex};
use num_traits::Zero;
use serde::Serialize;
use stwo::core::channel::{Channel, MerkleChannel};
use stwo::core::fields::m31::BaseField;
use stwo::core::fields::qm31::SecureField;
use stwo::core::fri::FriParams;
use stwo::core::pcs::PcsConfig;
use stwo::core::pcs::utils::InvalidLiftingLogSizeError;
use stwo::core::poly::circle::{InvalidCanonicCosetLogSize, MAX_CIRCLE_DOMAIN_LOG_SIZE};
use stwo::core::proof_of_work::GrindOps;
use stwo::core::utils::MaybeOwned;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
use stwo::core::vcs_lifted::hasher::Hasher;
use stwo::core::vcs_lifted::merkle_hasher::MerkleHasherLifted;
use stwo::prover::backend::simd::SimdBackend;
use stwo::prover::backend::{BackendForChannel, Column};
use stwo::prover::caches::ProverCaches;
use stwo::prover::mempool::BaseColumnPool;
use stwo::prover::poly::BitReversedOrder;
use stwo::prover::poly::circle::PolyOps;
use stwo::prover::poly::twiddles::TwiddleTree;
use stwo::prover::{CommitmentSchemeProver, CommitmentTreeProver, ProvingError, prove_ex};
use stwo_cairo_adapter::ProverInput;
use stwo_cairo_common::preprocessed_columns::pedersen::{PEDERSEN_TABLE_9, PEDERSEN_TABLE_18};
use stwo_cairo_common::preprocessed_columns::preprocessed_trace::{
    PreProcessedTrace, PreProcessedTraceVariant,
};
use stwo_cairo_common::preprocessed_columns::simd_prelude::CircleEvaluation;
use stwo_cairo_common::prover_params::{ChannelHash, LiftingSizePolicy, ProverParameters};
use stwo_cairo_serialize::CairoSerialize;
use tracing::{Level, event, span};

use crate::utils::cairo_provers;
use crate::witness::cairo::create_cairo_claim_generator;
use crate::witness::cairo_claim_generator::CairoInteractionClaimGenerator;
use crate::witness::preprocessed_trace::gen_trace;
use crate::witness::utils::witness_trace_cells;

mod json {
    #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
    pub use serde_json::from_str;
    #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
    pub use sonic_rs::from_str;
}

/// Proves a Cairo program.
///
/// A CairoProver caches the preprocessed trace and its commitment tree, which the first proof
/// builds. Later proofs must use the same preprocessed trace variant, preprocessed lifting size,
/// blowup factor and `store_polynomials_coefficients`, and panic otherwise. Use one prover for
/// all the proofs that agree on these four, and a separate prover for each other combination.
#[derive(Default)]
pub struct CairoProver<MC: MerkleChannel>
where
    SimdBackend: BackendForChannel<MC>,
{
    /// The twiddles and the column pool, which other provers can share.
    pub caches: Arc<ProverCaches<SimdBackend>>,
    /// The preprocessed trace, set by the first proof. It fixes the prover's preprocessed trace
    /// variant.
    pub preprocessed_trace: Arc<OnceLock<Arc<PreProcessedTrace>>>,
    /// The commitment tree of the preprocessed trace, built by the first proof. It fixes the
    /// prover's lifting size, blowup factor and `store_polynomials_coefficients`.
    pub preprocessed_tree: Arc<OnceLock<CommitmentTreeProver<SimdBackend, MC>>>,
}

impl<MC: MerkleChannel> CairoProver<MC>
where
    SimdBackend: BackendForChannel<MC>,
{
    fn twiddles(
        &self,
        max_lifting_log_size: u32,
    ) -> Result<Arc<TwiddleTree<SimdBackend>>, InvalidCanonicCosetLogSize> {
        self.caches.twiddles.get(max_lifting_log_size)
    }

    fn preprocessed_trace(&self, variant: PreProcessedTraceVariant) -> &Arc<PreProcessedTrace> {
        let result =
            self.preprocessed_trace.get_or_init(|| Arc::new(variant.to_preprocessed_trace()));
        assert_eq!(
            result.variant, variant,
            "Cannot use one CairoProver with multiple preprocessed trace variants"
        );
        result
    }

    /// The preprocessed tree, built on the first call with `twiddles`, which must cover
    /// `preprocessed_lifting_log_size`.
    fn preprocessed_tree(
        &self,
        twiddles: &TwiddleTree<SimdBackend>,
        log_blowup_factor: u32,
        store_polynomials_coefficients: bool,
        preprocessed_lifting_log_size: u32,
    ) -> &CommitmentTreeProver<SimdBackend, MC> {
        let preprocessed_trace = &self.preprocessed_trace.get().unwrap();
        let result = self.preprocessed_tree.get_or_init(|| {
            let preprocessed_trace_polys = SimdBackend::interpolate_columns(
                gen_trace((*preprocessed_trace).clone()),
                twiddles,
            );
            CommitmentTreeProver::<SimdBackend, MC>::new(
                preprocessed_trace_polys,
                log_blowup_factor,
                twiddles,
                store_polynomials_coefficients,
                preprocessed_lifting_log_size,
                &self.caches.base_column_pool,
            )
        });
        assert_eq!(
            result.commitment.layers.last().unwrap().len(),
            1 << preprocessed_lifting_log_size,
            "Cannot use one CairoProver with multiple lifting sizes"
        );
        // The lifting size fixes the blowup factor only under `LiftingSizePolicy::Auto`.
        assert_eq!(
            result.polynomials.iter().map(|poly| poly.evals.domain.log_size()).max().unwrap(),
            preprocessed_trace.log_sizes().into_iter().max().unwrap() + log_blowup_factor,
            "Cannot use one CairoProver with multiple blowup factors"
        );
        assert_eq!(
            result.polynomials[0].coeffs.is_some(),
            store_polynomials_coefficients,
            "Cannot use one CairoProver with both store_polynomials_coefficients settings"
        );
        result
    }

    /// Proves the Cairo run `input` under `prover_params`, with no limit on the lifting size.
    pub fn prove_cairo(
        &self,
        input: ProverInput,
        prover_params: ProverParameters,
    ) -> Result<CairoProof<MC::H>, ProvingError>
    where
        SimdBackend: BackendForChannel<MC>,
    {
        // The largest lifting size a circle domain has, so this limit rejects no provable run.
        self.prove_cairo_with_lifting_limit(input, prover_params, MAX_CIRCLE_DOMAIN_LOG_SIZE)
    }

    /// [`Self::prove_cairo`] for a caller that accepts lifting log sizes up to
    /// `lifting_log_size_limit` only.
    ///
    /// A run that needs a larger lifting size gets [`ProvingError::InvalidLiftingLogSize`].
    ///
    /// - The check comes before the twiddles and the preprocessed tree are built or read, so a
    ///   rejected run leaves the caches that depend on the lifting size as they were.
    /// - The check comes after the trace is written, because the trace gives the lifting size.
    ///   Writing the trace needs the preprocessed trace, so a rejected run on a new prover still
    ///   fixes the prover's preprocessed trace variant.
    pub fn prove_cairo_with_lifting_limit(
        &self,
        input: ProverInput,
        prover_params: ProverParameters,
        lifting_log_size_limit: u32,
    ) -> Result<CairoProof<MC::H>, ProvingError>
    where
        SimdBackend: BackendForChannel<MC>,
    {
        let _span = span!(Level::INFO, "prove_cairo").entered();
        let ProverParameters {
            channel_hash: _,
            channel_salt: _,
            fri_params,
            preprocessed_trace_variant,
            store_polynomials_coefficients,
            include_all_preprocessed_columns: _,
            opt_n_id_to_big_components,
            lifting_size_policy,
        } = prover_params;

        let span = span!(Level::INFO, "Write Preprocessed trace").entered();
        let preprocessed_trace = self.preprocessed_trace(preprocessed_trace_variant);
        span.exit();

        warm_pedersen_pp_trace(preprocessed_trace_variant);

        // Run Cairo.
        let cairo_claim_generator = create_cairo_claim_generator(input, preprocessed_trace.clone());
        // Base trace.
        let span = span!(Level::INFO, "Write Base trace").entered();
        let (trace_evals, claim, interaction_generator) =
            cairo_claim_generator.write_trace(opt_n_id_to_big_components);
        span.exit();

        // Calculate max trace and preprocessed trace log size.
        let cairo_air_log_degree_bound = 1;
        assert!(cairo_air_log_degree_bound <= fri_params.log_blowup_factor);
        let trace_domain_log_size = claim.log_sizes().iter().flatten().copied().max().unwrap()
            + fri_params.log_blowup_factor;
        let preprocessed_trace_domain_log_size =
            preprocessed_trace_variant.max_log_trace_size() + fri_params.log_blowup_factor;

        // The heights the trace trees and the preprocessed tree are lifted to, per
        // `LiftingSizePolicy`. The pair goes into the proof's `PcsConfig`, which is what the
        // verifier commits with.
        let (trace_lifting_log_size, preprocessed_lifting_log_size) = match lifting_size_policy {
            LiftingSizePolicy::Auto => (trace_domain_log_size, preprocessed_trace_domain_log_size),
            LiftingSizePolicy::Fixed(size) => (size, size),
            LiftingSizePolicy::AtLeastPreprocessed => {
                let size = trace_domain_log_size.max(preprocessed_trace_domain_log_size);
                (size, size)
            }
        };
        // Each tree is lifted to a height that must dominate its own columns, which
        // `MerkleVerifierLifted::new` asserts on the verifier side.
        for (lifting_log_size, min_lifting_log_size) in [
            (trace_lifting_log_size, trace_domain_log_size),
            (preprocessed_lifting_log_size, preprocessed_trace_domain_log_size),
        ] {
            if lifting_log_size < min_lifting_log_size {
                return Err(ProvingError::InvalidLiftingLogSize(InvalidLiftingLogSizeError {
                    lifting_log_size,
                    min_lifting_log_size,
                }));
            }
        }

        let pcs_config =
            PcsConfig { fri_params, trace_lifting_log_size, preprocessed_lifting_log_size };
        // The twiddles must cover the tallest tree, whichever of the two it is.
        let max_lifting_log_size = trace_lifting_log_size.max(preprocessed_lifting_log_size);
        if max_lifting_log_size > lifting_log_size_limit {
            return Err(ProvingError::InvalidLiftingLogSize(InvalidLiftingLogSizeError {
                lifting_log_size: lifting_log_size_limit,
                min_lifting_log_size: max_lifting_log_size,
            }));
        }

        let span = span!(Level::INFO, "Precompute Twiddles").entered();
        let twiddles = self.twiddles(max_lifting_log_size)?;
        span.exit();

        let span = span!(Level::INFO, "Compute preprocessed trace commitment").entered();

        let base_column_pool = &self.caches.base_column_pool;
        let preprocessed_tree = MaybeOwned::Borrowed(self.preprocessed_tree(
            &twiddles,
            fri_params.log_blowup_factor,
            store_polynomials_coefficients,
            preprocessed_lifting_log_size,
        ));
        span.exit();

        prove_cairo_common::<MC>(
            &twiddles,
            base_column_pool,
            (*preprocessed_trace).clone(),
            preprocessed_tree,
            trace_evals,
            claim,
            interaction_generator,
            prover_params,
            pcs_config,
        )
    }
}

fn prove_verify_serialize<MC: MerkleChannel>(
    input: ProverInput,
    verify: bool,
    proof_path: &Path,
    proof_format: ProofFormat,
    proof_params: ProverParameters,
) -> Result<()>
where
    SimdBackend: BackendForChannel<MC>,
    MC::H: MerkleHasherLifted + Serialize,
    <MC::H as Hasher>::Hash: CairoSerialize,
{
    let prover = CairoProver::<MC>::default();
    let cairo_proof = prover.prove_cairo(input, proof_params)?;
    if verify {
        verify_cairo_ex::<MC>(
            cairo_proof.clone().into(),
            proof_params.include_all_preprocessed_columns,
        )?;
    }
    serialize_proof_to_file(&cairo_proof, proof_path, proof_format)?;
    Ok(())
}

/// Builds the preprocessed Pedersen points table up front, on the calling thread.
///
/// The table is a `LazyLock` whose initializer itself uses rayon. Forcing it before the parallel
/// witness generation avoids a deadlock: if first built from within that section, the worker pool
/// is exhausted and the initializer can't get the threads it needs to finish.
pub fn warm_pedersen_pp_trace(variant: PreProcessedTraceVariant) {
    match variant {
        PreProcessedTraceVariant::Canonical => {
            LazyLock::force(&PEDERSEN_TABLE_18);
        }
        PreProcessedTraceVariant::CanonicalSmall => {
            LazyLock::force(&PEDERSEN_TABLE_9);
        }
        PreProcessedTraceVariant::CanonicalWithoutPedersen => {}
    }
}

fn prove_cairo_common<'a, MC: MerkleChannel>(
    twiddles: &TwiddleTree<SimdBackend>,
    base_column_pool: &BaseColumnPool<SimdBackend>,
    preprocessed_trace: Arc<PreProcessedTrace>,
    preprocessed_tree: MaybeOwned<'a, CommitmentTreeProver<SimdBackend, MC>>,
    trace_evals: Vec<CircleEvaluation<SimdBackend, BaseField, BitReversedOrder>>,
    claim: CairoClaim,
    interaction_generator: CairoInteractionClaimGenerator,
    prover_params: ProverParameters,
    pcs_config: PcsConfig,
) -> Result<CairoProof<MC::H>, ProvingError>
where
    SimdBackend: BackendForChannel<MC>,
{
    let ProverParameters {
        channel_hash: _,
        channel_salt,
        fri_params: _,
        preprocessed_trace_variant,
        store_polynomials_coefficients,
        include_all_preprocessed_columns,
        opt_n_id_to_big_components: _,
        lifting_size_policy: _,
    } = prover_params;

    // Setup protocol.
    let channel = &mut MC::C::default();

    // Mix channel salt. Note that we first reduce it modulo `M31::P`, then cast it as QM31.
    channel.mix_felts(&[channel_salt.into()]);
    // Mix PCS config.
    pcs_config.fri_params.mix_into(channel);
    let mut commitment_scheme = CommitmentSchemeProver::<SimdBackend, MC>::with_memory_pool(
        pcs_config,
        twiddles,
        base_column_pool,
    );
    if store_polynomials_coefficients {
        commitment_scheme.set_store_polynomials_coefficients();
    }

    // Add the preprocessed trace commitment that was computed earlier to the commitment scheme.
    commitment_scheme.commit_tree(preprocessed_tree, channel);

    // Base trace.
    claim.mix_into::<MC>(channel);
    let span = span!(Level::INFO, "Compute base trace commitment").entered();
    let mut tree_builder = commitment_scheme.tree_builder();
    tree_builder.extend_evals(trace_evals);
    tree_builder.commit(channel);
    span.exit();

    // Draw interaction elements.
    let interaction_pow = SimdBackend::grind(channel, INTERACTION_POW_BITS);
    channel.mix_u64(interaction_pow);
    let interaction_elements = CommonLookupElements::draw(channel);

    // Interaction trace.
    let span = span!(Level::INFO, "Write interaction trace").entered();
    let (interaction_trace_evals, interaction_claim) =
        interaction_generator.write_interaction_trace(&interaction_elements);
    span.exit();

    tracing::info!("Witness trace cells: {:?}", witness_trace_cells(&claim, &preprocessed_trace));
    // Validate lookup argument.
    debug_assert_eq!(
        logup_sum(&claim, &interaction_elements, &interaction_claim),
        SecureField::zero()
    );
    interaction_claim.mix_into(channel);

    let span = span!(Level::INFO, "Compute interaction trace commitment").entered();
    let mut tree_builder = commitment_scheme.tree_builder();
    tree_builder.extend_evals(interaction_trace_evals);
    tree_builder.commit(channel);
    span.exit();

    // Component provers.
    let component_builder = CairoComponents::new(
        &claim,
        &interaction_elements,
        &interaction_claim,
        &preprocessed_trace.ids(),
    );

    // TODO(Ohad): move to a testing routine.
    #[cfg(feature = "relation-tracker")]
    {
        use crate::debug_tools::relation_tracker::track_and_summarize_cairo_relations;
        let summary = track_and_summarize_cairo_relations(
            &commitment_scheme,
            &component_builder,
            &claim.public_data,
        );
        tracing::info!("Relations summary: {:?}", summary);
    }

    let components = cairo_provers(&component_builder);

    // Prove stark.
    let span = span!(Level::INFO, "Prove STARKs").entered();
    let proof = prove_ex::<SimdBackend, _>(
        &components,
        channel,
        commitment_scheme,
        include_all_preprocessed_columns,
    )?;
    span.exit();

    event!(name: "component_info", Level::DEBUG, "Components: {}", component_builder);

    Ok(CairoProof {
        claim,
        interaction_pow,
        interaction_claim,
        extended_stark_proof: proof,
        channel_salt,
        preprocessed_trace_variant,
    })
}

/// Generates proof given the Cairo VM output and prover config/parameters.
/// Serializes the proof as JSON and write to the output path.
/// Verifies the proof in case the respective flag is set.
pub fn create_and_serialize_proof(
    input: ProverInput,
    verify: bool,
    proof_path: PathBuf,
    proof_format: ProofFormat,
    proof_params_json: Option<PathBuf>,
) -> Result<()> {
    let proof_params = if let Some(proof_params_json) = proof_params_json {
        json::from_str(&read_to_string(&proof_params_json)?)?
    } else {
        // The default prover parameters for prod use (96 bits of security).
        // The formula is `security_bits = pow_bits + log_blowup_factor * n_queries`.
        ProverParameters {
            channel_hash: ChannelHash::Blake2s,
            channel_salt: 0,
            fri_params: FriParams {
                // Stay within 500ms on M3.
                pow_bits: 26,
                log_last_layer_degree_bound: 0,
                // Blowup factor > 1 significantly degrades proving speed.
                // Can be in range [1, 16].
                log_blowup_factor: 1,
                // The more FRI queries, the larger the proof.
                // Proving time is not affected much by increasing this value.
                n_queries: 91,
                fold_step: 1,
                fold_pow_bits: 24,
            },
            preprocessed_trace_variant: PreProcessedTraceVariant::Canonical,
            store_polynomials_coefficients: false,
            include_all_preprocessed_columns: false,
            opt_n_id_to_big_components: None,
            lifting_size_policy: LiftingSizePolicy::Auto,
        }
    };

    match proof_params.channel_hash {
        ChannelHash::Blake2s => {
            prove_verify_serialize::<Blake2sMerkleChannel>(
                input,
                verify,
                &proof_path,
                proof_format,
                proof_params,
            )?;
        }
        #[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
        ChannelHash::Poseidon252 => {
            unimplemented!("Poseidon252 is not supported for wasm targets");
        }
        #[cfg(not(any(target_arch = "wasm32", target_arch = "wasm64")))]
        ChannelHash::Poseidon252 => {
            use stwo::core::vcs_lifted::poseidon252_merkle::Poseidon252MerkleChannel;
            prove_verify_serialize::<Poseidon252MerkleChannel>(
                input,
                verify,
                &proof_path,
                proof_format,
                proof_params,
            )?;
        }
    };

    Ok(())
}

#[cfg(test)]
pub mod tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use cairo_air::verifier::verify_cairo;
    use cairo_vm::types::layout_name::LayoutName;
    use stwo::core::circle::M31_CIRCLE_LOG_ORDER;
    use stwo::core::fri::FriParams;
    use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
    use stwo_cairo_adapter::ExecutionResources;
    use stwo_cairo_common::preprocessed_columns::preprocessed_trace::PreProcessedTrace;
    use stwo_cairo_common::prover_params::{ChannelHash, LiftingSizePolicy, ProverParameters};
    use stwo_cairo_dev_utils::utils::get_compiled_cairo_program_path;
    use stwo_cairo_dev_utils::vm_utils::{ProgramType, run_and_adapt};

    use crate::debug_tools::assert_constraints::assert_cairo_constraints;

    /// The adapter counts the distinct aggregator inputs straight from the builtin segment, with no
    /// trace generation. All four programs hash 15 distinct inputs, a different count means the
    /// adapter and the generated builtin component disagree on what an aggregator input is.
    #[test]
    fn test_unique_aggregator_inputs_count_distinct_hash_inputs() {
        for (program, builtin) in [
            ("test_prove_verify_pedersen_builtin", "pedersen_builtin"),
            ("test_pedersen_aggregator", "pedersen_builtin"),
            ("test_prove_verify_poseidon_builtin", "poseidon_builtin"),
            ("test_poseidon_aggregator", "poseidon_builtin"),
        ] {
            let input = run_and_adapt(
                &get_compiled_cairo_program_path(program),
                ProgramType::Json,
                LayoutName::all_cairo_stwo,
                None,
            )
            .unwrap();

            let execution_resources = ExecutionResources::from_prover_input(&input);

            assert_eq!(
                execution_resources.unique_aggregator_inputs[builtin], 15,
                "{program}: unexpected number of unique {builtin} aggregator inputs, out of {} \
                 instances",
                execution_resources.builtin_instance_counter[builtin]
            );
        }
    }

    use crate::prover::{CairoProver, PreProcessedTraceVariant, ProvingError};

    #[test]
    fn test_all_cairo_constraints_small_ppt() {
        let compiled_program =
            get_compiled_cairo_program_path("test_prove_verify_all_opcode_components");
        let input =
            run_and_adapt(&compiled_program, ProgramType::Json, LayoutName::all_cairo_stwo, None)
                .unwrap();
        let pp_tree = Arc::new(PreProcessedTrace::canonical_small());
        assert_cairo_constraints(input, pp_tree);
    }

    // TODO(Ohad): fine-grained constraints tests.
    #[test]
    fn test_cairo_constraints() {
        let compiled_program =
            get_compiled_cairo_program_path("test_prove_verify_all_opcode_components");
        let input =
            run_and_adapt(&compiled_program, ProgramType::Json, LayoutName::all_cairo_stwo, None)
                .unwrap();
        assert_cairo_constraints(input, Arc::new(PreProcessedTrace::canonical_without_pedersen()));
    }

    #[test]
    fn test_add_mod_builtin_constraints() {
        let compiled_program = get_compiled_cairo_program_path("test_prove_verify_add_mod_builtin");
        let input =
            run_and_adapt(&compiled_program, ProgramType::Json, LayoutName::all_cairo_stwo, None)
                .unwrap();
        assert_cairo_constraints(input, Arc::new(PreProcessedTrace::canonical_without_pedersen()));
    }

    #[test]
    fn test_pedersen_narrow_windows_builtin_constraints() {
        let compiled_program =
            get_compiled_cairo_program_path("test_prove_verify_pedersen_builtin");
        let input =
            run_and_adapt(&compiled_program, ProgramType::Json, LayoutName::all_cairo_stwo, None)
                .unwrap();
        assert_cairo_constraints(input, Arc::new(PreProcessedTrace::canonical_small()));
    }

    /// Executables declare only the builtins they use, so `main` gets fewer than 11 segment
    /// pointers. The public segments must follow the program's builtins, not the bootloader's full
    /// list. The fixtures were compiled from the `.cairo` files next to them with Scarb 2.18.0.
    #[test]
    fn test_prove_verify_executables_with_subset_of_builtins() {
        let test_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../test_data/test_prove_verify_subset_builtins");
        for (program, has_bitwise_and_poseidon) in
            [("fibonacci", false), ("bitwise_poseidon", true)]
        {
            let input = run_and_adapt(
                &test_dir.join(program).with_extension("executable.json"),
                ProgramType::Executable,
                LayoutName::all_cairo_stwo,
                Some(&test_dir.join("args.json")),
            )
            .unwrap();
            let prover_params = ProverParameters {
                channel_hash: ChannelHash::Blake2s,
                fri_params: FriParams::test_params(),
                preprocessed_trace_variant: PreProcessedTraceVariant::CanonicalSmall,
                channel_salt: 0,
                store_polynomials_coefficients: false,
                include_all_preprocessed_columns: false,
                opt_n_id_to_big_components: None,
                lifting_size_policy: LiftingSizePolicy::Auto,
            };
            let cairo_proof = CairoProver::<Blake2sMerkleChannel>::default()
                .prove_cairo(input, prover_params)
                .unwrap_or_else(|e| panic!("{program}: proving failed: {e:?}"));

            // Each segment is assigned to a builtin that the program declares.
            let segments = &cairo_proof.claim.public_data.public_memory.public_segments;
            assert!(segments.range_check_128.is_some());
            assert_eq!(segments.bitwise.is_some(), has_bitwise_and_poseidon);
            assert_eq!(segments.poseidon.is_some(), has_bitwise_and_poseidon);
            assert!(segments.pedersen.is_none());
            assert!(segments.ecdsa.is_none());

            verify_cairo::<Blake2sMerkleChannel>(cairo_proof.into())
                .unwrap_or_else(|e| panic!("{program}: verification failed: {e:?}"));
        }
    }

    #[test]
    fn test_prove_verify_pedersen_canonical_small() {
        let compiled_program =
            get_compiled_cairo_program_path("test_prove_verify_pedersen_builtin");
        let input =
            run_and_adapt(&compiled_program, ProgramType::Json, LayoutName::stwo_no_ecop, None)
                .unwrap();
        let prover_params = ProverParameters {
            channel_hash: ChannelHash::Blake2s,
            fri_params: FriParams::test_params(),
            preprocessed_trace_variant: PreProcessedTraceVariant::CanonicalSmall,
            channel_salt: 0,
            store_polynomials_coefficients: false,
            include_all_preprocessed_columns: false,
            opt_n_id_to_big_components: None,
            lifting_size_policy: LiftingSizePolicy::Auto,
        };
        let prover = CairoProver::<Blake2sMerkleChannel>::default();
        // The run is smaller than the preprocessed trace, so that trace gives the lifting size.
        let lifting_log_size = PreProcessedTraceVariant::CanonicalSmall.max_log_trace_size()
            + prover_params.fri_params.log_blowup_factor;

        // A run above the caller's lifting limit is an error, and a new prover builds no
        // preprocessed tree for it.
        assert!(matches!(
            prover.prove_cairo_with_lifting_limit(
                input.clone(),
                prover_params,
                lifting_log_size - 1
            ),
            Err(ProvingError::InvalidLiftingLogSize(_))
        ));
        assert!(prover.preprocessed_tree.get().is_none());

        // The rejected run left the prover usable. The same run passes under a limit that fits it.
        let cairo_proof = prover
            .prove_cairo_with_lifting_limit(input.clone(), prover_params, lifting_log_size)
            .unwrap();
        let pcs_config = cairo_proof.extended_stark_proof.proof.config;
        assert_eq!(
            pcs_config.trace_lifting_log_size.max(pcs_config.preprocessed_lifting_log_size),
            lifting_log_size
        );
        verify_cairo::<Blake2sMerkleChannel>(cairo_proof.into()).unwrap();

        // A lifting size that no circle domain has is an error, not a panic.
        let oversized_lifting = ProverParameters {
            lifting_size_policy: LiftingSizePolicy::Fixed(M31_CIRCLE_LOG_ORDER),
            ..prover_params
        };
        assert!(matches!(
            prover.prove_cairo(input, oversized_lifting),
            Err(ProvingError::InvalidLiftingLogSize(_))
        ));
    }
}
