//! One-time setup of the single circuit shape that verifies every layer of the recursive tree.
//!
//! Because the leaf cairo-verifier circuit and the multiverifier circuit are both padded to the
//! same target component sizes — taken from the circuit registry — they share the
//! same preprocessed-trace layout and `trace_log_size`. As a result a *single* multiverifier
//! circuit shape can verify both leaf proofs (layer 1) and multiverifier proofs (every layer
//! above), with one [`SharedConfig`] and one preprocessed root. This is what makes the reduction
//! homogeneous and lets an unpaired entry be carried up to a higher layer unchanged.

use circuit_common::finalize::{ComponentSizes, pad_to_targets};
use circuit_common::preprocessed::layout_and_pcs_config;
use circuit_prover::prover::CircuitProver;
use circuit_registry::{CircuitRegistry, DigestHex};
use circuit_verifier::multiverifier::{
    SharedConfig, build_multiverifier_context_from_shared_config, shared_config,
};
use starknet_types_core::felt::Felt as FieldElement252;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
use stwo::core::vcs_lifted::poseidon252_merkle::Poseidon252MerkleChannel;
use tracing::{Level, info, span};

use crate::{ProofFormat, RecursiveTreeError};

/// Everything that is identical for every node of the tree. Built once at startup and threaded by
/// reference into every `reduce_pair` call.
pub struct CanonicalCircuit {
    /// Proves the multiverifier circuit, the shape every layer's proof is generated against,
    /// under `shared_config`'s `pcs_config`, with one preprocessed tree for every fold.
    pub prover: CircuitProver<Blake2sMerkleChannel>,
    /// Config shared by all proofs being verified by the multiverifier. Its `proof_config` also
    /// deserializes the leaf proofs.
    pub shared_config: SharedConfig,
    /// The registry's padding target, applied to both the leaf and multiverifier circuits so one
    /// proof shape verifies every layer.
    pub target_sizes: ComponentSizes,
    /// The registry's Blake2s identity of the multiverifier circuit, which every Blake2s fold
    /// proof is held to.
    pub multiverifier_circuit_hash: DigestHex,
    /// The prover of a root for a Cairo circuit verifier. `None` when the tree's root has another
    /// format, or when the registry's multiverifier has no `cairo_verifier_root`, and then the
    /// tree cannot be folded into such a root.
    pub cairo_verifier_root: Option<CairoVerifierRoot>,
}

/// The prover of a root for a Cairo circuit verifier, and the identity that root is held to.
///
/// The root is the same multiverifier circuit, proven under the registry's `cairo_verifier_root`
/// config, which both builds of the Cairo circuit verifier pin. The prover shares the canonical
/// prover's twiddles and column pool.
pub enum CairoVerifierRoot {
    /// A root for the default build, held to a Blake2s identity.
    Blake { prover: CircuitProver<Blake2sMerkleChannel>, circuit_hash: DigestHex },
    /// A root for the `poseidon252_verifier` build, held to a felt identity.
    Poseidon { prover: CircuitProver<Poseidon252MerkleChannel>, circuit_hash: FieldElement252 },
}

impl CanonicalCircuit {
    /// Builds the canonical circuit shape and all the configuration derived from it.
    ///
    /// `registry`'s multiverifier config supplies the FRI params the leaf circuit proofs were
    /// produced with and the padding target every circuit here is built to, and its entry supplies
    /// the hashes the fold proofs are checked against and, when it has a root for a Cairo circuit
    /// verifier, that root's config. The root's prover is built only when `root_proof_format` is
    /// one of the Cairo verifier formats.
    pub fn build(
        registry: &CircuitRegistry,
        root_proof_format: ProofFormat,
    ) -> Result<Self, RecursiveTreeError> {
        let _span = span!(Level::INFO, "CanonicalCircuit::build").entered();

        let multiverifier_entry = registry.multiverifier()?;
        let circuit_proof_config = registry.config(&multiverifier_entry.config)?;
        let target_sizes = circuit_proof_config.target_sizes();

        // 1. The shared config for verifying a child circuit proof — a proof the multiverifier
        //    verifies, a leaf proof at layer 1 and a multiverifier proof above: the layout every
        //    circuit in the registry has, derived from the shared target.
        let (preprocessed_column_log_sizes, circuit_pcs_config) =
            layout_and_pcs_config(&target_sizes, circuit_proof_config.fri_params);
        let trace_log_size =
            *preprocessed_column_log_sizes.values().max().expect("the layout is non-empty");
        let shared_config = shared_config(preprocessed_column_log_sizes, circuit_pcs_config);

        // 2. The multiverifier circuit shape, padded to the registry's target.
        let mut multiverifier_context =
            build_multiverifier_context_from_shared_config(&shared_config);
        pad_to_targets(&mut multiverifier_context, &target_sizes);
        let prover = CircuitProver::<Blake2sMerkleChannel>::new(
            &mut multiverifier_context,
            circuit_proof_config.fri_params,
        );

        // 3. Homogeneity check: the multiverifier must itself have the layout and the config it was
        //    built to verify — otherwise one `proof_config` / `preprocessed_column_log_sizes`
        //    cannot verify BOTH a leaf child proof (layer 1) and a multiverifier child proof (every
        //    layer above).
        if prover.preprocessed_circuit().preprocessed_trace.log_sizes()
            != shared_config.preprocessed_column_log_sizes
            || prover.pcs_config() != shared_config.pcs_config
        {
            return Err(RecursiveTreeError::PaddingParity);
        }
        info!(trace_log_size, "Canonical multiverifier circuit ready.");

        // 4. A root for a Cairo circuit verifier proves the same padded circuit, so its config must
        //    have the multiverifier's sizes. Only its FRI params may differ.
        let cairo_verifier_root = match &multiverifier_entry.cairo_verifier_root {
            Some(root) => {
                let root_proof_config = registry.config(&root.config)?;
                if root_proof_config.component_log_sizes != circuit_proof_config.component_log_sizes
                {
                    return Err(RecursiveTreeError::CairoVerifierRootSizes {
                        expected: circuit_proof_config.component_log_sizes.clone(),
                        got: root_proof_config.component_log_sizes.clone(),
                    });
                }
                match root_proof_format {
                    ProofFormat::CairoVerifier => Some(CairoVerifierRoot::Blake {
                        prover: CircuitProver::with_caches(
                            &mut multiverifier_context,
                            root_proof_config.fri_params,
                            prover.caches().clone(),
                        ),
                        circuit_hash: root.blake_circuit_hash,
                    }),
                    ProofFormat::PoseidonCairoVerifier => Some(CairoVerifierRoot::Poseidon {
                        prover: CircuitProver::with_caches(
                            &mut multiverifier_context,
                            root_proof_config.fri_params,
                            prover.caches().clone(),
                        ),
                        circuit_hash: root.poseidon_circuit_hash,
                    }),
                    ProofFormat::Circuit | ProofFormat::ApplicativeCircuit => None,
                }
            }
            None => None,
        };

        Ok(Self {
            prover,
            shared_config,
            target_sizes,
            multiverifier_circuit_hash: multiverifier_entry.circuit_hash,
            cairo_verifier_root,
        })
    }
}
