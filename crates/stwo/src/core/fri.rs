use core::fmt::Debug;
use core::iter::zip;
use core::ops::RangeInclusive;

use hashbrown::HashMap;
use itertools::Itertools;
use num_traits::Zero;
use serde::{Deserialize, Serialize};
use std_shims::{Vec, vec};
use thiserror::Error;

use super::channel::{Channel, MerkleChannel};
use super::fields::qm31::{QM31, SECURE_EXTENSION_DEGREE, SecureField};
use super::poly::circle::CircleDomain;
use super::queries::{Queries, draw_queries};
use crate::core::circle::Coset;
use crate::core::fft::ibutterfly;
use crate::core::fields::m31::BaseField;
use crate::core::poly::circle::CanonicCoset;
use crate::core::poly::line::{LineDomain, LinePoly};
use crate::core::utils::bit_reverse_index;
use crate::core::vcs_lifted::merkle_hasher::MerkleHasherLifted;
use crate::core::vcs_lifted::verifier::{
    LOG_PACKED_LEAF_SIZE, MerkleDecommitmentLifted, MerkleDecommitmentLiftedAux,
    MerkleVerificationError, MerkleVerifierLifted,
};

/// FRI proof config
// TODO(andrew): Support different step sizes.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FriParams {
    /// The number of proof of work bits before the FRI queries.
    pub pow_bits: u32,
    /// Log2 of the blowup factor.
    pub log_blowup_factor: u32,
    /// Log2 of the number of coefficients in the last layer of FRI.
    pub log_last_layer_degree_bound: u32,
    /// Number of queries.
    pub n_queries: usize,
    /// The step of the folds in FRI's layers.
    pub fold_step: u32,
    /// The number of proof of work bits ground before the first folding challenge is drawn.
    /// The proof of work phase is skipped when the bits are set to 0.
    pub fold_pow_bits: u32,
}

impl FriParams {
    const LOG_MIN_LAST_LAYER_DEGREE_BOUND: u32 = 0;
    const LOG_MAX_LAST_LAYER_DEGREE_BOUND: u32 = 10;
    const LOG_LAST_LAYER_DEGREE_BOUND_RANGE: RangeInclusive<u32> =
        Self::LOG_MIN_LAST_LAYER_DEGREE_BOUND..=Self::LOG_MAX_LAST_LAYER_DEGREE_BOUND;

    const LOG_MIN_BLOWUP_FACTOR: u32 = 1;
    const LOG_MAX_BLOWUP_FACTOR: u32 = 16;
    const LOG_BLOWUP_FACTOR_RANGE: RangeInclusive<u32> =
        Self::LOG_MIN_BLOWUP_FACTOR..=Self::LOG_MAX_BLOWUP_FACTOR;

    /// The largest supported [`FriParams::fold_pow_bits`]. Bounded by the in-circuit verifier's
    /// proof of work check, which supports at most 30 bits.
    pub const MAX_FOLD_POW_BITS: u32 = 30;

    /// Creates new FRI parameters.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// * `log_last_layer_degree_bound` is greater than 10.
    /// * `log_blowup_factor` is equal to zero or greater than 16.
    /// * `fold_step` is zero.
    /// * `fold_pow_bits` is greater than [`FriParams::MAX_FOLD_POW_BITS`].
    pub fn new(
        pow_bits: u32,
        log_last_layer_degree_bound: u32,
        log_blowup_factor: u32,
        n_queries: usize,
        fold_step: u32,
        fold_pow_bits: u32,
    ) -> Self {
        assert!(Self::LOG_LAST_LAYER_DEGREE_BOUND_RANGE.contains(&log_last_layer_degree_bound));
        assert!(Self::LOG_BLOWUP_FACTOR_RANGE.contains(&log_blowup_factor));
        assert!(fold_step > 0, "Line fold step must be positive.");
        assert!(fold_pow_bits <= Self::MAX_FOLD_POW_BITS, "fold_pow_bits is too large.");
        Self {
            pow_bits,
            log_blowup_factor,
            log_last_layer_degree_bound,
            n_queries,
            fold_step,
            fold_pow_bits,
        }
    }

    pub fn mix_into(&self, channel: &mut impl Channel) {
        let Self {
            pow_bits,
            log_blowup_factor,
            n_queries,
            log_last_layer_degree_bound,
            fold_step,
            fold_pow_bits,
        } = self;

        channel.mix_u32s(&[
            *pow_bits,
            *log_blowup_factor,
            (*n_queries).try_into().unwrap(),
            *log_last_layer_degree_bound,
            *fold_step,
            *fold_pow_bits,
        ]);
    }

    pub const fn last_layer_domain_size(&self) -> usize {
        1 << (self.log_last_layer_degree_bound + self.log_blowup_factor)
    }

    /// The security bits of the query phase.
    pub const fn security_bits(&self) -> u32 {
        self.pow_bits + self.log_blowup_factor * self.n_queries as u32
    }

    /// The fold step of each FRI round for a trace of size `2^trace_log_size`, in round order: one
    /// entry per FRI layer commitment. Every round folds `fold_step` times except the last, which
    /// folds whatever remains to reach the last layer degree bound.
    ///
    /// The first round always folds a full `fold_step`, so there is at least one round.
    ///
    /// # Errors
    ///
    /// Returns [`FriVerificationError::InvalidFriConfiguration`] if `fold_step` is zero, or if
    /// `log_last_layer_degree_bound + fold_step` is greater than `trace_log_size`, i.e. the first
    /// round cannot fold a full `fold_step`.
    pub fn fold_steps(&self, trace_log_size: u32) -> Result<Vec<u32>, FriVerificationError> {
        let degree_log_ratio = trace_log_size
            .checked_sub(self.log_last_layer_degree_bound)
            .ok_or(FriVerificationError::InvalidFriConfiguration)?;
        let fold_step = self.fold_step;
        if fold_step == 0 || degree_log_ratio < fold_step {
            return Err(FriVerificationError::InvalidFriConfiguration);
        }
        let n_folds = degree_log_ratio.div_ceil(fold_step).try_into().unwrap();
        let rem = degree_log_ratio % fold_step;
        let mut fold_steps = vec![fold_step; n_folds];
        if rem != 0 {
            *fold_steps.last_mut().unwrap() = rem;
        }
        Ok(fold_steps)
    }

    /// The proof of work bits to grind before the folding challenge of each FRI round for a trace
    /// of size `2^trace_log_size`, in round order: one entry per FRI layer, 0 for the rounds that
    /// do not grind.
    ///
    /// A round's commit-phase soundness error is proportional to the size of the domain it folds.
    /// A round with fold step `k` shrinks the domain by `2^k`, so the next round needs `k` fewer
    /// bits to reach the same security. Thus the first round grinds `fold_pow_bits`, and each
    /// later round grinds its predecessor's bits minus the predecessor's fold step, floored at 0.
    /// Every round then has at least the first round's security.
    ///
    /// # Panics
    ///
    /// Panics when [`FriParams::fold_steps`] raises an error. For error sensitive applications,
    /// call [`FriParams::fold_steps`] first, and only call this method if it returns `Ok`.
    pub fn fold_rounds_pow_bits(&self, trace_log_size: u32) -> Vec<u32> {
        let mut fold_pow_bits = self.fold_pow_bits;
        self.fold_steps(trace_log_size)
            .unwrap()
            .iter()
            .map(|&step| {
                let round_pow_bits = fold_pow_bits;
                fold_pow_bits = fold_pow_bits.saturating_sub(step);
                round_pow_bits
            })
            .collect()
    }

    /// Parameters for tests and benchmarks.
    pub fn test_params() -> Self {
        FriParams::new(10, 0, 1, 3, 1, 6)
    }
}

/// The FRI parameters together with the trace size they are applied to.
///
/// [`FriParams`] alone does not determine the protocol's layer structure: the number of layers and
/// their sizes follow from the trace size being proven. This pairs the two, so that every consumer
/// of the pair carries one value instead of two that must be kept in sync.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct FriConfig {
    pub params: FriParams,
    /// Log2 of the trace size: the degree bound of the committed columns, before the blowup.
    pub trace_log_size: u32,
}

impl FriConfig {
    /// Log2 of the size of the domain the columns are committed over.
    pub const fn log_evaluation_domain_size(&self) -> u32 {
        self.trace_log_size + self.params.log_blowup_factor
    }

    /// See [`FriParams::fold_steps`].
    pub fn fold_steps(&self) -> Result<Vec<u32>, FriVerificationError> {
        self.params.fold_steps(self.trace_log_size)
    }

    /// See [`FriParams::fold_rounds_pow_bits`].
    pub fn fold_rounds_pow_bits(&self) -> Vec<u32> {
        self.params.fold_rounds_pow_bits(self.trace_log_size)
    }

    /// The number of FRI folding rounds that grind, i.e. the number of entries in
    /// [`FriProof::fold_proofs_of_work`]. See [`FriParams::fold_rounds_pow_bits`] for panic
    /// information.
    pub fn n_fold_pow_nonces(&self) -> usize {
        self.fold_rounds_pow_bits().into_iter().filter(|&bits| bits != 0).count()
    }
}

#[cfg(test)]
mod config_tests {
    use std_shims::vec;

    use super::{FriConfig, FriParams, FriVerificationError};

    #[test]
    fn test_security_bits() {
        let config = FriParams::new(42, 10, 10, 70, 1, 10);
        assert!(config.security_bits() == 10 * 70 + 42);
    }

    #[test]
    fn test_fold_steps() {
        // Degree ratio divisible by the fold step.
        assert_eq!(fri_config(10, 1, 3, 0).fold_steps().unwrap(), [3, 3, 3]);
        assert_eq!(fri_config(4, 0, 1, 0).fold_steps().unwrap(), [1, 1, 1, 1]);
        // A remainder shortens the last step.
        assert_eq!(fri_config(10, 2, 3, 0).fold_steps().unwrap(), [3, 3, 2]);
        // A ratio equal to the fold step gives a single round.
        assert_eq!(fri_config(6, 2, 4, 0).fold_steps().unwrap(), [4]);
    }

    #[test]
    fn test_fold_steps_errors() {
        let assert_is_invalid = |res| {
            assert!(
                matches!(res, Err(FriVerificationError::InvalidFriConfiguration)),
                "Got {:?}",
                res.err()
            );
        };
        // The last layer bound exceeds the trace size.
        assert_is_invalid(fri_config(2, 3, 1, 0).fold_steps());
        // No folding: the trace is already at the last layer bound.
        assert_is_invalid(fri_config(3, 3, 2, 0).fold_steps());
        // The first round cannot fold a full fold step.
        assert_is_invalid(fri_config(2, 0, 4, 0).fold_steps());
        // A zero fold step (only reachable by bypassing `FriParams::new`).
        let params = FriParams { fold_step: 0, ..FriParams::test_params() };
        assert_is_invalid(params.fold_steps(10));
    }

    #[test]
    fn test_fold_rounds_pow_bits_and_n_fold_pow_nonces() {
        // (trace_log_size, log_last_layer_degree_bound, fold_step, fold_pow_bits,
        //  expected bits per round, expected nonces).
        let cases = [
            // Steps [3, 3, 2], bits folded before each round [0, 3, 6]: every round grinds.
            (10, 2, 3, 7, vec![7, 4, 1], 3),
            // Same steps, the last round reaches zero and is skipped.
            (10, 2, 3, 5, vec![5, 2, 0], 2),
            // Steps [4, 4, 1]: the short last step still grinds.
            (9, 0, 4, 9, vec![9, 5, 1], 3),
            // Steps [1, 1, 1, 1].
            (4, 0, 1, 2, vec![2, 1, 0, 0], 2),
            // Disabled: no round grinds.
            (10, 2, 3, 0, vec![0, 0, 0], 0),
        ];
        for (trace_log_size, last_layer, fold_step, fold_pow_bits, bits, n_nonces) in cases {
            let config = fri_config(trace_log_size, last_layer, fold_step, fold_pow_bits);
            assert_eq!(config.fold_rounds_pow_bits(), bits, "{config:?}");
            assert_eq!(config.n_fold_pow_nonces(), n_nonces, "{config:?}");
        }
    }

    #[test]
    #[should_panic(expected = "fold_pow_bits is too large.")]
    fn test_fold_pow_bits_above_max_panics() {
        FriParams::new(0, 0, 1, 1, 1, FriParams::MAX_FOLD_POW_BITS + 1);
    }

    #[test]
    fn test_mix_into_word_layout() {
        use crate::core::channel::{Blake2sChannel, Channel};

        for fold_pow_bits in [0, 8] {
            let params = FriParams::new(26, 1, 2, 70, 3, fold_pow_bits);
            let mut mixed = Blake2sChannel::default();
            params.mix_into(&mut mixed);
            let mut expected = Blake2sChannel::default();
            expected.mix_u32s(&[26, 2, 70, 1, 3, fold_pow_bits]);
            assert_eq!(mixed.digest(), expected.digest());
        }
    }

    fn fri_config(
        trace_log_size: u32,
        log_last_layer_degree_bound: u32,
        fold_step: u32,
        fold_pow_bits: u32,
    ) -> FriConfig {
        let params = FriParams::new(0, log_last_layer_degree_bound, 1, 1, fold_step, fold_pow_bits);
        FriConfig { params, trace_log_size }
    }
}

pub struct FriVerifier<MC: MerkleChannel> {
    params: FriParams,
    // TODO(andrew): The first layer currently commits to all input polynomials. Consider allowing
    // flexibility to only commit to input polynomials on a per-log-size basis. This allows
    // flexibility for cases where committing to the first layer, for a specific log size, isn't
    // necessary. FRI would simply return more query positions for the "uncommitted" log sizes.
    first_layer: FriFirstLayerVerifier<MC::H>,
    inner_layers: Vec<FriInnerLayerVerifier<MC::H>>,
    last_layer_domain: LineDomain,
    last_layer_poly: LinePoly,
    proof_of_work: u64,
    /// The queries used for decommitment. Initialized when calling
    /// [`FriVerifier::sample_query_positions()`].
    queries: Option<Queries>,
}

impl<MC: MerkleChannel> FriVerifier<MC> {
    /// Verifies the commitment stage of FRI.
    ///
    /// `column_bound` should be the committed circle polynomial degree bound.
    ///
    /// # Errors
    ///
    /// An `Err` will be returned if:
    /// * The FRI configuration is invalid for the given trace size.
    /// * The proof contains an invalid number of FRI layers.
    /// * A folding round's proof of work is invalid, or the proof carries the wrong number of them.
    /// * The degree of the last layer polynomial is too high.
    pub fn commit(
        channel: &mut MC::C,
        params: FriParams,
        proof: FriProof<MC::H>,
        column_bound: CirclePolyDegreeBound,
    ) -> Result<Self, FriVerificationError> {
        MC::mix_hash(channel, proof.first_layer.commitment);

        let column_commitment_domain =
            CanonicCoset::new(column_bound.log_degree_bound + params.log_blowup_factor)
                .circle_domain();

        // The fold step of every round: the first layer's, then one per inner layer.
        let fold_steps = params.fold_steps(column_bound.log_degree_bound)?;
        let fold_pow_bits = params.fold_rounds_pow_bits(column_bound.log_degree_bound);
        let (&first_fold_step, inner_fold_steps) = fold_steps.split_first().unwrap();
        let (&first_pow_bits, inner_pow_bits) = fold_pow_bits.split_first().unwrap();
        let mut fold_proofs_of_work = proof.fold_proofs_of_work.into_iter();
        if proof.inner_layers.len() != inner_fold_steps.len() {
            return Err(FriVerificationError::InvalidNumFriLayers);
        }

        Self::verify_fold_proof_of_work(channel, first_pow_bits, 0, &mut fold_proofs_of_work)?;
        let first_layer = FriFirstLayerVerifier {
            column_commitment_domain,
            proof: proof.first_layer,
            folding_alpha: channel.draw_secure_felt(),
            fold_step: first_fold_step,
            pack_leaves: column_commitment_domain.log_size() >= LOG_PACKED_LEAF_SIZE
                && first_fold_step > 1,
        };

        let mut inner_layers = Vec::new();
        // `fold_steps` guarantees the first fold does not go below the last layer degree bound.
        let initial_line_log_degree = column_bound.log_degree_bound - first_fold_step;
        let mut layer_domain =
            LineDomain::new(Coset::half_odds(initial_line_log_degree + params.log_blowup_factor));

<<<<<<< HEAD
        let n_inner_layers = proof.inner_layers.len();
        for (layer_index, proof) in proof.inner_layers.into_iter().enumerate() {
            MC::mix_hash(channel, proof.commitment);
||||||| e0035ffc8
        let n_inner_layers = proof.inner_layers.len();
        for (layer_index, proof) in proof.inner_layers.into_iter().enumerate() {
            MC::mix_root(channel, proof.commitment);
=======
        for (layer_index, (proof, (&fold_step, &pow_bits))) in
            zip(proof.inner_layers, zip(inner_fold_steps, inner_pow_bits)).enumerate()
        {
            MC::mix_root(channel, proof.commitment);
>>>>>>> origin/sharp-8.0

            Self::verify_fold_proof_of_work(
                channel,
                pow_bits,
                layer_index + 1,
                &mut fold_proofs_of_work,
            )?;
            inner_layers.push(FriInnerLayerVerifier {
                domain: layer_domain,
                folding_alpha: channel.draw_secure_felt(),
                layer_index,
                proof,
                fold_step,
                pack_leaves: layer_domain.log_size() >= LOG_PACKED_LEAF_SIZE && fold_step > 1,
            });
            layer_domain = layer_domain.repeated_double(fold_step);
        }
        if fold_proofs_of_work.next().is_some() {
            return Err(FriVerificationError::InvalidNumFoldProofsOfWork);
        }
        let last_layer_domain = layer_domain;
        let last_layer_poly = proof.last_layer_poly;

        if last_layer_poly.len() > (1 << params.log_last_layer_degree_bound) {
            return Err(FriVerificationError::LastLayerDegreeInvalid);
        }

        channel.mix_felts(&last_layer_poly);

        Ok(Self {
            params,
            first_layer,
            inner_layers,
            last_layer_domain,
            last_layer_poly,
            proof_of_work: proof.proof_of_work,
            queries: None,
        })
    }

    /// Verifies the decommitment stage of FRI.
    ///
    /// The query evals need to be provided in the same order as their commitment.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// * The queries were not yet sampled.
    /// * The queries were sampled on the wrong domain size.
    /// * There aren't the same number of decommitted values as degree bounds.
    // TODO(andrew): Finish docs.
    pub fn decommit(
        mut self,
        first_layer_query_evals: Vec<SecureField>,
    ) -> Result<(), FriVerificationError> {
        let queries = self.queries.take().expect("queries not sampled");
        self.decommit_on_queries(&queries, first_layer_query_evals)
    }

    fn decommit_on_queries(
        self,
        queries: &Queries,
        first_layer_query_evals: Vec<SecureField>,
    ) -> Result<(), FriVerificationError> {
        let first_layer_sparse_eval =
            self.decommit_first_layer(queries, first_layer_query_evals)?;
        let inner_layer_queries = queries.fold(self.params.fold_step);
        let (last_layer_queries, last_layer_query_evals) =
            self.decommit_inner_layers(&inner_layer_queries, first_layer_sparse_eval)?;
        self.decommit_last_layer(last_layer_queries, last_layer_query_evals)
    }

    /// Verifies the first layer decommitment.
    ///
    /// Returns the queries and first layer folded column evaluations needed for
    /// verifying the remaining layers.
    fn decommit_first_layer(
        &self,
        queries: &Queries,
        first_layer_query_evals: Vec<SecureField>,
    ) -> Result<SparseEvaluation, FriVerificationError> {
        self.first_layer.verify(queries, first_layer_query_evals)
    }

    /// Verifies all inner layer decommitments.
    ///
    /// Returns the queries and query evaluations needed for verifying the last FRI layer.
    fn decommit_inner_layers(
        &self,
        queries: &Queries,
        first_layer_sparse_evals: SparseEvaluation,
    ) -> Result<(Queries, Vec<SecureField>), FriVerificationError> {
        let mut layer_queries = queries.clone();
        let first_layer_column_domain = self.first_layer.column_commitment_domain;

        // Fold the first layer.
        let mut layer_query_evals = first_layer_sparse_evals.fold_circle(
            self.first_layer.folding_alpha,
            first_layer_column_domain,
            self.params.fold_step,
        );

        for layer in self.inner_layers.iter() {
            // Verify the layer and fold it using the current layer's folding alpha.
            (layer_queries, layer_query_evals) =
                layer.verify_and_fold(layer_queries, layer_query_evals)?;
        }

        Ok((layer_queries, layer_query_evals))
    }

    /// Verifies the last layer.
    fn decommit_last_layer(
        self,
        queries: Queries,
        query_evals: Vec<SecureField>,
    ) -> Result<(), FriVerificationError> {
        let Self { last_layer_domain: domain, last_layer_poly, .. } = self;

        for (&query, query_eval) in zip(&*queries, query_evals) {
            let x = domain.at(bit_reverse_index(query, domain.log_size()));

            if query_eval != last_layer_poly.eval_at_point(x.into()) {
                return Err(FriVerificationError::LastLayerEvaluationsInvalid);
            }
        }

        Ok(())
    }

    /// Verifies the proof of work of a folding round and mixes its nonce into the channel, if the
    /// round grinds any bits (see [`FriParams::fold_rounds_pow_bits`]). A round that grinds no bits
    /// consumes no nonce and leaves the channel untouched.
    ///
    /// Must be called after the round's layer commitment is mixed and before its folding alpha is
    /// drawn.
    fn verify_fold_proof_of_work(
        channel: &mut MC::C,
        pow_bits: u32,
        round: usize,
        nonces: &mut impl Iterator<Item = u64>,
    ) -> Result<(), FriVerificationError> {
        if pow_bits == 0 {
            return Ok(());
        }
        let nonce = nonces.next().ok_or(FriVerificationError::InvalidNumFoldProofsOfWork)?;
        if !channel.verify_pow_nonce(pow_bits, nonce) {
            return Err(FriVerificationError::FoldProofOfWork { round });
        }
        channel.mix_u64(nonce);
        Ok(())
    }

    /// Verifies the query proof of work and mixes the nonce into the channel.
    ///
    /// Must be called before [`Self::sample_query_positions`]: the nonce gates the query
    /// positions drawn from the channel.
    pub fn verify_proof_of_work(&self, channel: &mut MC::C) -> Result<(), FriVerificationError> {
        if !channel.verify_pow_nonce(self.params.pow_bits, self.proof_of_work) {
            return Err(FriVerificationError::ProofOfWork);
        }
        channel.mix_u64(self.proof_of_work);
        Ok(())
    }

    /// Samples and returns query positions mapped by column log size.
    pub fn sample_query_positions(&mut self, channel: &mut MC::C) -> Vec<usize> {
        let first_layer_log_size = self.first_layer.column_commitment_domain.log_size();
        let unsorted_query_locations =
            draw_queries(channel, first_layer_log_size, self.params.n_queries);
        let queries = Queries::new(&unsorted_query_locations, first_layer_log_size);
        self.queries = Some(queries.clone());
        queries.positions
    }
}

#[derive(Clone, Copy, Debug, Error, Eq, PartialEq)]
pub enum FriVerificationError {
    #[error("proof contains an invalid number of FRI layers")]
    InvalidNumFriLayers,
    #[error("invalid combination of fold step, trace size and last layer size")]
    InvalidFriConfiguration,
    #[error("evaluations are invalid in the first layer")]
    FirstLayerEvaluationsInvalid,
    #[error("queries do not resolve to their commitment in the first layer")]
    FirstLayerCommitmentInvalid { error: MerkleVerificationError },
    #[error("queries do not resolve to their commitment in inner layer {inner_layer}")]
    InnerLayerCommitmentInvalid { inner_layer: usize, error: MerkleVerificationError },
    #[error("evaluations are invalid in inner layer {inner_layer}")]
    InnerLayerEvaluationsInvalid { inner_layer: usize },
    #[error("degree of last layer is invalid")]
    LastLayerDegreeInvalid,
    #[error("evaluations in the last layer are invalid")]
    LastLayerEvaluationsInvalid,
    #[error("proof of work is invalid")]
    ProofOfWork,
    #[error("proof of work of folding round {round} is invalid")]
    FoldProofOfWork { round: usize },
    #[error("proof contains the wrong number of folding round proofs of work")]
    InvalidNumFoldProofsOfWork,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CirclePolyDegreeBound {
    log_degree_bound: u32,
}

impl CirclePolyDegreeBound {
    pub const fn new(log_degree_bound: u32) -> Self {
        Self { log_degree_bound }
    }
}

/// A FRI proof.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FriProof<H: MerkleHasherLifted> {
    pub first_layer: FriLayerProof<H>,
    pub inner_layers: Vec<FriLayerProof<H>>,
    pub last_layer_poly: LinePoly,
    /// Nonce for the proof of work that gates the query phase.
    pub proof_of_work: u64,
    /// Nonces for the proofs of work that gate the folding alphas, in round order: one for each
    /// round with nonzero grinding, and none for rounds that grind no bits.
    pub fold_proofs_of_work: Vec<u64>,
}

/// Auxiliary data produced by the prover.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FriProofAux<H: MerkleHasherLifted> {
    pub first_layer: FriLayerProofAux<H>,
    pub inner_layers: Vec<FriLayerProofAux<H>>,
}

#[derive(Clone, Debug)]
pub struct ExtendedFriProof<H: MerkleHasherLifted> {
    pub proof: FriProof<H>,
    pub aux: FriProofAux<H>,
}

/// Proof of an individual FRI layer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FriLayerProof<H: MerkleHasherLifted> {
    /// Values that the verifier needs but cannot deduce from previous computations, in the
    /// order they are needed. This complements the values that were queried. These must be
    /// supplied directly to the verifier.
    pub fri_witness: Vec<SecureField>,
    pub decommitment: MerkleDecommitmentLifted<H>,
    pub commitment: H::Hash,
}

/// Auxiliary data for a single FRI layer.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FriLayerProofAux<H: MerkleHasherLifted> {
    /// For each column (of different size), the values of all nodes that participate in the
    /// decommitment.
    // TODO(lior): Remove the `Vec<>` once mixed-degree Merkle is removed.
    pub all_values: Vec<HashMap<usize, QM31>>,
    /// The auxiliary data for the merkle decommitment.
    pub decommitment: MerkleDecommitmentLiftedAux<H>,
}

#[derive(Clone, Debug)]
pub struct ExtendedFriLayerProof<H: MerkleHasherLifted> {
    pub proof: FriLayerProof<H>,
    pub aux: FriLayerProofAux<H>,
}

struct FriFirstLayerVerifier<H: MerkleHasherLifted> {
    /// The commitment domain all the circle polynomials in the first layer.
    column_commitment_domain: CircleDomain,
    folding_alpha: SecureField,
    proof: FriLayerProof<H>,
    fold_step: u32,
    pack_leaves: bool,
}

impl<H: MerkleHasherLifted> FriFirstLayerVerifier<H> {
    /// Verifies the first layer's merkle decommitment, and returns the evaluations needed to fold
    /// the committed column.
    ///
    /// # Errors
    ///
    /// An `Err` will be returned if:
    /// * The proof doesn't store enough evaluations.
    /// * The merkle decommitment is invalid.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// * The queries are sampled on the wrong domain.
    /// * There are an invalid number of provided column evals.
    fn verify(
        &self,
        queries: &Queries,
        column_query_evals: Vec<SecureField>,
    ) -> Result<SparseEvaluation, FriVerificationError> {
        let column_log_size = self.column_commitment_domain.log_size();
        assert_eq!(queries.log_domain_size, column_log_size);

        let mut fri_witness = self.proof.fri_witness.iter().copied();

        let (decommitment_positions, sparse_evaluation) =
            compute_decommitment_positions_and_rebuild_evals(
                queries,
                &column_query_evals,
                &mut fri_witness,
                self.fold_step,
            )
            .map_err(|InsufficientWitnessError| {
                FriVerificationError::FirstLayerEvaluationsInvalid
            })?;

        let leaf_log_size = if self.pack_leaves { LOG_PACKED_LEAF_SIZE } else { 0 };
        let (shifted_decommitment_positions, decommitted_values) = build_merkle_verification_inputs(
            &decommitment_positions,
            sparse_evaluation.subset_evals.iter().flatten().copied(),
            leaf_log_size,
        );

        // Check all proof evals have been consumed.
        if fri_witness.next().is_some() {
            return Err(FriVerificationError::FirstLayerEvaluationsInvalid);
        }

        let log_column_size = self.column_commitment_domain.log_size() - leaf_log_size;
        let merkle_verifier = MerkleVerifierLifted::new(
            self.proof.commitment,
            vec![log_column_size; SECURE_EXTENSION_DEGREE * (1 << leaf_log_size)],
            log_column_size,
        );

        merkle_verifier
            .verify(
                &shifted_decommitment_positions,
                decommitted_values,
                self.proof.decommitment.clone(),
            )
            .map_err(|error| FriVerificationError::FirstLayerCommitmentInvalid { error })?;

        Ok(sparse_evaluation)
    }
}

struct FriInnerLayerVerifier<H: MerkleHasherLifted> {
    domain: LineDomain,
    folding_alpha: SecureField,
    layer_index: usize,
    proof: FriLayerProof<H>,
    fold_step: u32,
    pack_leaves: bool,
}

impl<H: MerkleHasherLifted> FriInnerLayerVerifier<H> {
    /// Verifies the layer's merkle decommitment and returns the the folded queries and query evals.
    ///
    /// # Errors
    ///
    /// An `Err` will be returned if:
    /// * The proof doesn't store the correct number of evaluations.
    /// * The merkle decommitment is invalid.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// * The number of queries doesn't match the number of evals.
    /// * The queries are sampled on the wrong domain.
    fn verify_and_fold(
        &self,
        queries: Queries,
        evals_at_queries: Vec<SecureField>,
    ) -> Result<(Queries, Vec<SecureField>), FriVerificationError> {
        assert_eq!(queries.log_domain_size, self.domain.log_size());

        let mut fri_witness = self.proof.fri_witness.iter().copied();

        let (decommitment_positions, sparse_evaluation) =
            compute_decommitment_positions_and_rebuild_evals(
                &queries,
                &evals_at_queries,
                &mut fri_witness,
                self.fold_step,
            )
            .map_err(|InsufficientWitnessError| {
                FriVerificationError::InnerLayerEvaluationsInvalid { inner_layer: self.layer_index }
            })?;

        // Check all proof evals have been consumed.
        if fri_witness.next().is_some() {
            return Err(FriVerificationError::InnerLayerEvaluationsInvalid {
                inner_layer: self.layer_index,
            });
        }

        let leaf_log_size = if self.pack_leaves { LOG_PACKED_LEAF_SIZE } else { 0 };

        let (shifted_decommitment_positions, decommitted_values) = build_merkle_verification_inputs(
            &decommitment_positions,
            sparse_evaluation.subset_evals.iter().flatten().copied(),
            leaf_log_size,
        );

        let log_column_size = self.domain.log_size() - leaf_log_size;
        let merkle_verifier = MerkleVerifierLifted::new(
            self.proof.commitment,
            vec![log_column_size; SECURE_EXTENSION_DEGREE * (1 << leaf_log_size)],
            log_column_size,
        );

        merkle_verifier
            .verify(
                &shifted_decommitment_positions,
                decommitted_values,
                self.proof.decommitment.clone(),
            )
            .map_err(|e| FriVerificationError::InnerLayerCommitmentInvalid {
                inner_layer: self.layer_index,
                error: e,
            })?;

        let folded_queries = queries.fold(self.fold_step);
        let folded_evals =
            sparse_evaluation.fold_line(self.folding_alpha, self.domain, self.fold_step);

        Ok((folded_queries, folded_evals))
    }
}

/// Returns a column's merkle tree decommitment positions and re-builds the evaluations needed by
/// the verifier for folding and decommitment.
///
/// # Panics
///
/// Panics if the number of queries doesn't match the number of query evals.
fn compute_decommitment_positions_and_rebuild_evals(
    queries: &Queries,
    query_evals: &[QM31],
    mut witness_evals: impl Iterator<Item = QM31>,
    fold_step: u32,
) -> Result<(Vec<usize>, SparseEvaluation), InsufficientWitnessError> {
    let mut query_evals = query_evals.iter().copied();

    let mut decommitment_positions = Vec::new();
    let mut subset_evals = Vec::new();
    let mut subset_domain_index_initials = Vec::new();

    // Group queries by the subset they reside in.
    for subset_queries in queries.chunk_by(|a, b| a >> fold_step == b >> fold_step) {
        let subset_start = (subset_queries[0] >> fold_step) << fold_step;
        let subset_decommitment_positions = subset_start..subset_start + (1 << fold_step);
        decommitment_positions.extend(subset_decommitment_positions.clone());

        let mut subset_queries_iter = subset_queries.iter().copied().peekable();

        let subset_eval = subset_decommitment_positions
            .map(|position| match subset_queries_iter.next_if_eq(&position) {
                Some(_) => Ok(query_evals.next().unwrap()),
                None => witness_evals.next().ok_or(InsufficientWitnessError),
            })
            .collect::<Result<_, _>>()?;

        subset_evals.push(subset_eval);
        subset_domain_index_initials.push(bit_reverse_index(subset_start, queries.log_domain_size));
    }

    let sparse_evaluation =
        SparseEvaluation::new(subset_evals, subset_domain_index_initials, fold_step);

    Ok((decommitment_positions, sparse_evaluation))
}

/// Given a vector of decommitment positions and an iterator of values (both of the same length),
/// returns a possibly modified vector of positions and a vector of rows which are ready to be
/// passed to the `verify` method of the Merkle verifier. We divide the position indices by
/// 2^leaf_log_size and deduplicate them, and we reshape the values into rows of length
/// 2^leaf_log_size.
fn build_merkle_verification_inputs(
    decommitment_positions: &[usize],
    mut flattened_decommitment_values: impl Iterator<Item = SecureField>,
    leaf_log_size: u32,
) -> (Vec<usize>, Vec<Vec<BaseField>>) {
    let leaf_size = 1 << leaf_log_size;
    let merkle_positions =
        decommitment_positions.iter().map(|pos| pos >> leaf_log_size).dedup().collect_vec();
    let mut merkle_values =
        vec![Vec::with_capacity(decommitment_positions.len()); SECURE_EXTENSION_DEGREE * leaf_size];
    for _ in &merkle_positions {
        for offset in 0..leaf_size {
            let coords = flattened_decommitment_values.next().unwrap().to_m31_array();
            for (coord_index, value) in coords.into_iter().enumerate() {
                merkle_values[coord_index + offset * SECURE_EXTENSION_DEGREE].push(value);
            }
        }
    }

    (merkle_positions, merkle_values)
}

#[derive(Debug)]
struct InsufficientWitnessError;

/// Foldable subsets of evaluations on a [`CircleCoefficients`] or [`LinePoly`].
///
/// [`CircleCoefficients`]: crate::core::poly::circle::CircleCoefficients
struct SparseEvaluation {
    // TODO(andrew): Perhaps subset isn't the right word. Coset, Subgroup?
    subset_evals: Vec<Vec<SecureField>>,
    subset_domain_initial_indexes: Vec<usize>,
}

impl SparseEvaluation {
    /// # Panics
    ///
    /// Panics if a subset size doesn't equal `2^fold_step` or there aren't the same number of
    /// domain indexes as subsets.
    fn new(
        subset_evals: Vec<Vec<SecureField>>,
        subset_domain_initial_indexes: Vec<usize>,
        fold_step: u32,
    ) -> Self {
        assert!(subset_evals.iter().all(|e| e.len() == 1 << fold_step as usize));
        assert_eq!(subset_evals.len(), subset_domain_initial_indexes.len());
        Self { subset_evals, subset_domain_initial_indexes }
    }

    fn fold_line(
        self,
        fold_alpha: SecureField,
        source_domain: LineDomain,
        fold_step: u32,
    ) -> Vec<SecureField> {
        zip(self.subset_evals, self.subset_domain_initial_indexes)
            .map(|(eval, domain_initial_index)| {
                let fold_domain_initial = source_domain.coset().index_at(domain_initial_index);
                let fold_domain = LineDomain::new(Coset::new(fold_domain_initial, fold_step));
                fold_coset(eval, fold_domain, fold_alpha)
            })
            .collect()
    }

    fn fold_circle(
        self,
        fold_alpha: SecureField,
        source_domain: CircleDomain,
        fold_step: u32,
    ) -> Vec<SecureField> {
        assert!(fold_step >= 1);
        zip(self.subset_evals, self.subset_domain_initial_indexes)
            .map(|(eval, domain_initial_index)| {
                let fold_domain_initial = source_domain.index_at(domain_initial_index);
                let circle_fold_domain =
                    CircleDomain::new(Coset::new(fold_domain_initial, fold_step - 1));

                // First fold: circle -> line (reduces size by 1).
                let eval = eval.into_iter().collect_vec();
                let buffer = fold_circle_into_line(&eval, circle_fold_domain, fold_alpha);

                // Remaining folds: line -> point.
                if fold_step == 1 {
                    buffer[0]
                } else {
                    let fold_step = fold_step - 1;
                    let line_fold_domain =
                        LineDomain::new(Coset::new(fold_domain_initial, fold_step));
                    let alpha_sq = fold_alpha * fold_alpha;
                    fold_coset(buffer, line_fold_domain, alpha_sq)
                }
            })
            .collect()
    }
}

/// Folds the evaluations of a univariate polynomial on a coset of size `2^n` down to a single
/// value by applying `n` consecutive line folds, squaring `alpha` after each fold.
///
/// `eval` holds the evaluations of the polynomial on `domain` in bit-reversed order, so that
/// `eval[2i]` and `eval[2i + 1]` are the evaluations at `x` and `-x`. Each fold maps
/// `f(x) = f0(pi(x)) + x * f1(pi(x))` to `2 * (f0 + alpha * f1)(pi(x))`, where `pi` is the
/// x-coordinate doubling map. This is the multi-step version of
/// [`crate::prover::fri::FriOps::fold_line`].
pub fn fold_coset(
    mut eval: Vec<SecureField>,
    domain: LineDomain,
    alpha: SecureField,
) -> SecureField {
    let mut domain = domain;
    let n = domain.log_size();
    let mut folding_alpha = alpha;
    for i in 0..n {
        for j in (0..1 << (n - i)).step_by(2) {
            let x = domain.at(bit_reverse_index(j, domain.log_size()));
            let (mut f0, mut f1) = (eval[j], eval[j + 1]);
            ibutterfly(&mut f0, &mut f1, x.inverse());
            eval[j >> 1] = f0 + folding_alpha * f1
        }
        folding_alpha = folding_alpha * folding_alpha;
        domain = domain.double();
    }
    eval[0]
}

/// Folds a degree `d` circle polynomial into a degree `d/2` univariate
/// polynomial.
/// See [`crate::prover::fri::FriOps::fold_circle_into_line`].
pub fn fold_circle_into_line(
    src: &[SecureField],
    src_domain: CircleDomain,
    alpha: SecureField,
) -> Vec<SecureField> {
    // The output domain is the image of the source circle domain by the x-projection, hence
    // it's of half the size.
    let mut dst = vec![SecureField::zero(); src.len() >> 1];

    src.iter().tuples().enumerate().for_each(|(i, (&f_p, &f_neg_p))| {
        // TODO(andrew): Inefficient. Update when domain twiddles get stored in a buffer.
        let p = src_domain.at(bit_reverse_index(i << 1, src_domain.log_size()));

        // Calculate `f0(px)` and `f1(px)` such that `2f(p) = f0(px) + py * f1(px)`.
        let (mut f0_px, mut f1_px) = (f_p, f_neg_p);
        ibutterfly(&mut f0_px, &mut f1_px, p.y.inverse());
        let f_prime = alpha * f1_px + f0_px;

        dst[i] = f_prime;
    });
    dst
}

#[cfg(all(test, feature = "prover"))]
mod tests {
    use std::iter::zip;

    use itertools::Itertools;
    use num_traits::{One, Zero};
    use rand::rngs::SmallRng;
    use rand::{Rng, SeedableRng};

    use super::{FriVerificationError, SparseEvaluation};
    use crate::core::circle::{CirclePointIndex, Coset};
    use crate::core::fields::Field;
    use crate::core::fields::m31::BaseField;
    use crate::core::fields::qm31::SecureField;
<<<<<<< HEAD
    use crate::core::fri::{CirclePolyDegreeBound, FriParams, fold_circle_into_line, fold_coset};
||||||| e0035ffc8
    use crate::core::fri::{
        CirclePolyDegreeBound, FriParams, fold_circle_into_line, fold_coset, fold_line,
    };
=======
    use crate::core::fri::{
        CirclePolyDegreeBound, FriConfig, FriParams, fold_circle_into_line, fold_coset, fold_line,
    };
>>>>>>> origin/sharp-8.0
    use crate::core::poly::circle::CircleDomain;
    use crate::core::poly::line::{LineDomain, LinePoly};
    use crate::core::queries::Queries;
    use crate::core::test_utils::test_channel;
    use crate::core::utils::bit_reverse_index;
    use crate::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
    use crate::m31;
    use crate::prover::backend::cpu::{CpuCirclePoly, fold_line_cpu};
    use crate::prover::backend::{ColumnOps, CpuBackend};
    use crate::prover::line::LineEvaluation;
    use crate::prover::poly::BitReversedOrder;
    use crate::prover::poly::circle::{PolyOps, SecureEvaluation};

    /// Default blowup factor used for tests.
    const LOG_BLOWUP_FACTOR: u32 = 2;

    type FriProver<'a> = crate::prover::fri::FriProver<'a, CpuBackend, Blake2sMerkleChannel>;
    type FriVerifier = super::FriVerifier<Blake2sMerkleChannel>;

    #[test]
    fn fold_coset_works() {
        const LOG_SIZE: u32 = 3;
        // Coefficients are bit-reversed: the first half is the even part and the second half is
        // the odd part, recursively.
        let coeffs = (0..1 << LOG_SIZE)
            .map(|i| SecureField::from_m31(m31!(i + 1), m31!(2 * i + 3), m31!(5 * i), m31!(i * i)))
            .collect_vec();
        let poly = LinePoly::new(coeffs.clone());
        let alpha = SecureField::from_m31(m31!(9), m31!(8), m31!(7), m31!(6));
        let domain = LineDomain::new(Coset::new(CirclePointIndex::generator(), LOG_SIZE));
        let mut evals = domain.iter().map(|x| poly.eval_at_point(x.into())).collect_vec();
        CpuBackend::bit_reverse_column(&mut evals);

        let actual = fold_coset(evals, domain, alpha);

        // Each fold maps `f = f_e + x * f_o` to `2 * (f_e + alpha * f_o)`, then squares alpha.
        let mut folded_coeffs = coeffs;
        let mut folding_alpha = alpha;
        while folded_coeffs.len() > 1 {
            let (even, odd) = folded_coeffs.split_at(folded_coeffs.len() / 2);
            folded_coeffs =
                zip(even, odd).map(|(&f_e, &f_o)| (f_e + folding_alpha * f_o).double()).collect();
            folding_alpha = folding_alpha * folding_alpha;
        }
        let expected = folded_coeffs[0];

        assert_eq!(actual, expected);
    }

    #[test]
    fn fold_circle_to_line_works() {
        const LOG_DEGREE: u32 = 4;
        let circle_evaluation = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let alpha = SecureField::one();
        let folded_domain = LineDomain::new(circle_evaluation.domain.half_coset);

        let folded_evaluation = fold_circle_into_line(
            &circle_evaluation.values.into_iter().collect_vec(),
            circle_evaluation.domain,
            alpha,
        );
        let folded_evaluation =
            LineEvaluation::new(folded_domain, folded_evaluation.into_iter().collect());

        assert_eq!(log_degree_bound(folded_evaluation), LOG_DEGREE - 1);
    }

    #[test]
    fn valid_proof_passes_verification() -> Result<(), FriVerificationError> {
        const LOG_DEGREE: u32 = 4;
        let column = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);
        let queries = Queries::from_positions(vec![5], column.domain.log_size());
        let config = FriParams::new(0, 1, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let decommitment_value = query_polynomial(&column, &queries);
        let prover = FriProver::commit(&mut test_channel(), config, &column, &twiddles);
        let proof = prover.decommit_on_queries(&queries, 0).proof;
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        let verifier = FriVerifier::commit(&mut test_channel(), config, proof, bound).unwrap();

        verifier.decommit_on_queries(&queries, decommitment_value)
    }

    /// Proves a random polynomial of degree `2^LOG_FOLD_GRINDING_DEGREE` (last layer bound 0)
    /// with commit-phase grinding, returning everything needed to verify it.
    fn prove_with_fold_grinding(
        fold_step: u32,
        fold_pow_bits: u32,
    ) -> (
        FriParams,
        super::FriProof<<Blake2sMerkleChannel as crate::core::channel::MerkleChannel>::H>,
        Queries,
        Vec<SecureField>,
    ) {
        let column = polynomial_evaluation(LOG_FOLD_GRINDING_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);
        let queries = Queries::from_positions(vec![5], column.domain.log_size());
        let config =
            FriParams::new(0, 0, LOG_BLOWUP_FACTOR, queries.len(), fold_step, fold_pow_bits);
        let decommitment_value = query_polynomial(&column, &queries);
        let prover = FriProver::commit(&mut test_channel(), config, &column, &twiddles);
        let proof = prover.decommit_on_queries(&queries, 0).proof;
        (config, proof, queries, decommitment_value)
    }

    const LOG_FOLD_GRINDING_DEGREE: u32 = 8;

    /// Round-trips proofs with commit-phase grinding at each fold step. `(2, 5)` grinds 5, 3 and 1
    /// bits and then reaches zero, so its last round must be skipped (no nonce).
    #[test]
    fn proof_with_fold_grinding_passes_verification() {
        for (fold_step, fold_pow_bits) in [(1, 8), (2, 5), (3, 8), (4, 8)] {
            let (params, proof, queries, decommitment_value) =
                prove_with_fold_grinding(fold_step, fold_pow_bits);
            assert_eq!(
                proof.fold_proofs_of_work.len(),
                FriConfig { params, trace_log_size: LOG_FOLD_GRINDING_DEGREE }.n_fold_pow_nonces(),
                "fold_step={fold_step}, fold_pow_bits={fold_pow_bits}"
            );
            let bound = CirclePolyDegreeBound::new(LOG_FOLD_GRINDING_DEGREE);
            let verifier = FriVerifier::commit(&mut test_channel(), params, proof, bound).unwrap();
            verifier.decommit_on_queries(&queries, decommitment_value).unwrap();
        }
    }

    #[test]
    fn proof_without_fold_grinding_has_no_fold_nonces() {
        let (params, proof, ..) = prove_with_fold_grinding(3, 0);
        assert_eq!(params.fold_pow_bits, 0);
        assert!(proof.fold_proofs_of_work.is_empty());
    }

    #[test]
    fn proof_with_invalid_fold_nonce_fails_verification() {
        // Fold step 4 with 8 bits grinds in both rounds (8 then 4 bits).
        let (params, mut proof, ..) = prove_with_fold_grinding(4, 8);
        assert_eq!(proof.fold_proofs_of_work.len(), 2);
        proof.fold_proofs_of_work[1] += 1;
        let bound = CirclePolyDegreeBound::new(LOG_FOLD_GRINDING_DEGREE);

        let verifier = FriVerifier::commit(&mut test_channel(), params, proof, bound);

        assert!(
            matches!(verifier, Err(FriVerificationError::FoldProofOfWork { round: 1 })),
            "Got: {:?}",
            verifier.err()
        );
    }

    #[test]
    fn proof_with_missing_or_extra_fold_nonce_fails_verification() {
        let bound = CirclePolyDegreeBound::new(LOG_FOLD_GRINDING_DEGREE);
        let (params, proof, ..) = prove_with_fold_grinding(4, 8);

        let mut missing = proof.clone();
        missing.fold_proofs_of_work.pop();
        let verifier = FriVerifier::commit(&mut test_channel(), params, missing, bound);
        assert!(matches!(verifier, Err(FriVerificationError::InvalidNumFoldProofsOfWork)));

        let mut extra = proof;
        extra.fold_proofs_of_work.push(0);
        let verifier = FriVerifier::commit(&mut test_channel(), params, extra, bound);
        assert!(matches!(verifier, Err(FriVerificationError::InvalidNumFoldProofsOfWork)));
    }

    /// The verifier enforces its own config: a proof made without grinding is rejected by a
    /// verifier that expects it, and vice versa.
    #[test]
    fn fold_grinding_config_mismatch_fails_verification() {
        let bound = CirclePolyDegreeBound::new(LOG_FOLD_GRINDING_DEGREE);

        let (params, proof, ..) = prove_with_fold_grinding(4, 0);
        let verifier = FriVerifier::commit(
            &mut test_channel(),
            FriParams { fold_pow_bits: 8, ..params },
            proof,
            bound,
        );
        assert!(verifier.is_err());

        let (params, proof, ..) = prove_with_fold_grinding(4, 8);
        let verifier = FriVerifier::commit(
            &mut test_channel(),
            FriParams { fold_pow_bits: 0, ..params },
            proof,
            bound,
        );
        assert!(matches!(verifier, Err(FriVerificationError::InvalidNumFoldProofsOfWork)));
    }

    #[test]
    fn valid_proof_passes_verification_keccak256() -> Result<(), FriVerificationError> {
        use crate::core::channel::Keccak256Channel;
        use crate::core::vcs_lifted::keccak256_merkle::Keccak256MerkleChannel;

        const LOG_DEGREE: u32 = 4;
        let column = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);
        let queries = Queries::from_positions(vec![5], column.domain.log_size());
        let config = FriParams::new(0, 1, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let decommitment_value = query_polynomial(&column, &queries);
        let prover =
            crate::prover::fri::FriProver::<'_, CpuBackend, Keccak256MerkleChannel>::commit(
                &mut Keccak256Channel::default(),
                config,
                &column,
                &twiddles,
            );
        let proof = prover.decommit_on_queries(&queries, 0).proof;
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        let verifier = super::FriVerifier::<Keccak256MerkleChannel>::commit(
            &mut Keccak256Channel::default(),
            config,
            proof,
            bound,
        )
        .unwrap();

        verifier.decommit_on_queries(&queries, decommitment_value)
    }

    #[test]
    fn valid_proof_with_constant_last_layer_passes_verification() -> Result<(), FriVerificationError>
    {
        const LOG_DEGREE: u32 = 3;
        const LAST_LAYER_LOG_BOUND: u32 = 0;
        let column = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);
        let queries = Queries::from_positions(vec![5], column.domain.log_size());
        let config =
            FriParams::new(0, LAST_LAYER_LOG_BOUND, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let decommitment_value = query_polynomial(&column, &queries);
        let prover = FriProver::commit(&mut test_channel(), config, &column, &twiddles);
        let proof = prover.decommit_on_queries(&queries, 0).proof;
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        let verifier = FriVerifier::commit(&mut test_channel(), config, proof, bound).unwrap();

        verifier.decommit_on_queries(&queries, decommitment_value)
    }

    #[test]
    fn proof_with_removed_layer_fails_verification() {
        const LOG_DEGREE: u32 = 6;
        let evaluation = polynomial_evaluation(6, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(evaluation.domain.half_coset);
        let log_domain_size = evaluation.domain.log_size();
        let queries = Queries::from_positions(vec![1], log_domain_size);
        let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let prover = FriProver::commit(&mut test_channel(), config, &evaluation, &twiddles);
        let proof = prover.decommit_on_queries(&queries, 0).proof;
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        // Set verifier's config to expect one extra layer than prover config.
        let mut invalid_config = config;
        invalid_config.log_last_layer_degree_bound -= 1;

        let verifier = FriVerifier::commit(&mut test_channel(), invalid_config, proof, bound);

        assert!(
            matches!(verifier, Err(FriVerificationError::InvalidNumFriLayers)),
            "Got: {:?}",
            verifier.err()
        );
    }

    #[test]
    fn proof_with_added_layer_fails_verification() {
        const LOG_DEGREE: u32 = 6;
        let evaluation = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(evaluation.domain.half_coset);
        let log_domain_size = evaluation.domain.log_size();
        let queries = Queries::from_positions(vec![1], log_domain_size);
        let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let prover = FriProver::commit(&mut test_channel(), config, &evaluation, &twiddles);
        let proof = prover.decommit_on_queries(&queries, 0).proof;
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        // Set verifier's config to expect one less layer than prover config.
        let mut invalid_config = config;
        invalid_config.log_last_layer_degree_bound += 1;

        let verifier = FriVerifier::commit(&mut test_channel(), invalid_config, proof, bound);

        assert!(
            matches!(verifier, Err(FriVerificationError::InvalidNumFriLayers)),
            "Got: {:?}",
            verifier.err()
        );
    }

    #[test]
    fn proof_with_invalid_inner_layer_evaluation_fails_verification() {
        const LOG_DEGREE: u32 = 6;
        let evaluation = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(evaluation.domain.half_coset);
        let log_domain_size = evaluation.domain.log_size();
        let queries = Queries::from_positions(vec![5], log_domain_size);
        let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let decommitment_value = query_polynomial(&evaluation, &queries);
        let prover = FriProver::commit(&mut test_channel(), config, &evaluation, &twiddles);
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        let mut proof = prover.decommit_on_queries(&queries, 0).proof;
        // Remove an evaluation from the second layer's proof.
        proof.inner_layers[1].fri_witness.pop();
        let verifier = FriVerifier::commit(&mut test_channel(), config, proof, bound).unwrap();

        let verification_result = verifier.decommit_on_queries(&queries, decommitment_value);

        assert!(matches!(
            verification_result,
            Err(FriVerificationError::InnerLayerEvaluationsInvalid { inner_layer: 1 })
        ));
    }

    #[test]
    fn proof_with_invalid_inner_layer_decommitment_fails_verification() {
        const LOG_DEGREE: u32 = 6;
        let evaluation = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(evaluation.domain.half_coset);
        let log_domain_size = evaluation.domain.log_size();
        let queries = Queries::from_positions(vec![5], log_domain_size);
        let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let decommitment_value = query_polynomial(&evaluation, &queries);
        let prover = FriProver::commit(&mut test_channel(), config, &evaluation, &twiddles);
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        let mut proof = prover.decommit_on_queries(&queries, 0).proof;
        // Modify the committed values in the second layer.
        proof.inner_layers[1].fri_witness[0] += BaseField::one();
        let verifier = FriVerifier::commit(&mut test_channel(), config, proof, bound).unwrap();

        let verification_result = verifier.decommit_on_queries(&queries, decommitment_value);

        assert!(matches!(
            verification_result,
            Err(FriVerificationError::InnerLayerCommitmentInvalid { inner_layer: 1, .. })
        ));
    }

    #[test]
    fn proof_with_invalid_last_layer_degree_fails_verification() {
        const LOG_DEGREE: u32 = 6;
        const LOG_MAX_LAST_LAYER_DEGREE: u32 = 2;
        let evaluation = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(evaluation.domain.half_coset);
        let log_domain_size = evaluation.domain.log_size();
        let queries = Queries::from_positions(vec![1, 7, 8], log_domain_size);
        let config =
            FriParams::new(0, LOG_MAX_LAST_LAYER_DEGREE, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let prover = FriProver::commit(&mut test_channel(), config, &evaluation, &twiddles);
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        let mut proof = prover.decommit_on_queries(&queries, 0).proof;
        let bad_last_layer_coeffs = vec![One::one(); 1 << (LOG_MAX_LAST_LAYER_DEGREE + 1)];
        proof.last_layer_poly = LinePoly::new(bad_last_layer_coeffs);

        let verifier = FriVerifier::commit(&mut test_channel(), config, proof, bound);

        assert!(matches!(verifier, Err(FriVerificationError::LastLayerDegreeInvalid)));
    }

    #[test]
    fn proof_with_invalid_last_layer_fails_verification() {
        const LOG_DEGREE: u32 = 6;
        let evaluation = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(evaluation.domain.half_coset);
        let log_domain_size = evaluation.domain.log_size();
        let queries = Queries::from_positions(vec![1, 7, 8], log_domain_size);
        let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let decommitment_value = query_polynomial(&evaluation, &queries);
        let prover = FriProver::commit(&mut test_channel(), config, &evaluation, &twiddles);
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        let mut proof = prover.decommit_on_queries(&queries, 0).proof;
        // Compromise the last layer polynomial's first coefficient.
        proof.last_layer_poly[0] += BaseField::one();
        let verifier = FriVerifier::commit(&mut test_channel(), config, proof, bound).unwrap();

        let verification_result = verifier.decommit_on_queries(&queries, decommitment_value);

        assert!(matches!(
            verification_result,
            Err(FriVerificationError::LastLayerEvaluationsInvalid)
        ));
    }

    #[test]
    #[should_panic]
    fn decommit_queries_on_invalid_domain_fails_verification() {
        const LOG_DEGREE: u32 = 3;
        let evaluation = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(evaluation.domain.half_coset);
        let log_domain_size = evaluation.domain.log_size();
        let queries = Queries::from_positions(vec![5], log_domain_size);
        let config = FriParams::new(0, 1, LOG_BLOWUP_FACTOR, queries.len(), 1, 0);
        let decommitment_value = query_polynomial(&evaluation, &queries);
        let prover = FriProver::commit(&mut test_channel(), config, &evaluation, &twiddles);
        let proof = prover.decommit_on_queries(&queries, 0).proof;
        let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
        let verifier = FriVerifier::commit(&mut test_channel(), config, proof, bound).unwrap();
        // Simulate the verifier sampling queries on a smaller domain.
        let mut invalid_queries = queries.clone();
        invalid_queries.log_domain_size -= 1;

        let _ = verifier.decommit_on_queries(&invalid_queries, decommitment_value);
    }

    /// Returns an evaluation of a random polynomial with degree `2^log_degree`.
    ///
    /// The evaluation domain size is `2^(log_degree + log_blowup_factor)`.
    fn polynomial_evaluation(
        log_degree: u32,
        log_blowup_factor: u32,
    ) -> SecureEvaluation<CpuBackend, BitReversedOrder> {
        let mut rng = SmallRng::seed_from_u64(0);
        let coeffs = (0..1 << log_degree).map(|_| rng.random()).collect();
        let poly = CpuCirclePoly::new(coeffs);
        let coset = Coset::half_odds(log_degree + log_blowup_factor - 1);
        let domain = CircleDomain::new(coset);
        let values = poly.evaluate(domain);
        SecureEvaluation::new(domain, values.into_iter().map(SecureField::from).collect())
    }

    /// Returns the log degree bound of a polynomial.
    fn log_degree_bound(polynomial: LineEvaluation<CpuBackend>) -> u32 {
        let coeffs = polynomial.interpolate().into_ordered_coefficients();
        let degree = coeffs.into_iter().rposition(|c| !c.is_zero()).unwrap_or(0);
        (degree + 1).ilog2()
    }

    fn query_polynomial(
        polynomial: &SecureEvaluation<CpuBackend, BitReversedOrder>,
        queries: &Queries,
    ) -> Vec<SecureField> {
        let queries = queries.fold(queries.log_domain_size - polynomial.domain.log_size());
        query_polynomial_at_positions(polynomial, &queries.positions)
    }

    fn query_polynomial_at_positions(
        polynomial: &SecureEvaluation<CpuBackend, BitReversedOrder>,
        query_positions: &[usize],
    ) -> Vec<SecureField> {
        query_positions.iter().map(|p| polynomial.at(*p)).collect()
    }

    #[test]
    fn test_fold_coset_matches_prover_folds() {
        const N_FOLDS: usize = 3;
        let domain = LineDomain::new(Coset::new(CirclePointIndex::generator(), N_FOLDS as u32));
        let eval: Vec<_> = (0..1 << N_FOLDS)
            .map(|i| SecureField::from_m31(m31!(i), m31!(i), m31!(i), m31!(i)))
            .collect();
        let alpha = SecureField::from_m31(m31!(9), m31!(8), m31!(7), m31!(6));
        let actual_value = fold_coset(eval.clone(), domain, alpha);

        let mut eval = LineEvaluation::new(domain, eval.into_iter().collect());
        let mut random_pow = alpha;
        for _ in 0..N_FOLDS {
            eval = fold_line_cpu(&eval, random_pow);
            random_pow = random_pow * random_pow;
        }
        let expected_value = eval.values.at(0);
        assert_eq!(actual_value, expected_value);
    }

    #[test]
    fn sparse_evaluation_fold_line_matches_folded_polynomial() {
        const LOG_SIZE: u32 = 6;
        // Coefficients are bit-reversed: the first half is the even part and the second half is
        // the odd part, recursively.
        let coeffs = (0..1 << LOG_SIZE)
            .map(|i| SecureField::from_m31(m31!(i + 1), m31!(3 * i + 2), m31!(7 * i), m31!(i * i)))
            .collect_vec();
        let poly = LinePoly::new(coeffs.clone());
        let alpha = SecureField::from_m31(m31!(9), m31!(8), m31!(7), m31!(6));
        // An inner FRI layer domain, with the layer's evaluations in bit-reversed order (the
        // order in which the layer is committed and queried).
        let domain = LineDomain::new(Coset::half_odds(LOG_SIZE));
        let mut evals = domain.iter().map(|x| poly.eval_at_point(x.into())).collect_vec();
        CpuBackend::bit_reverse_column(&mut evals);
        // Query positions spread over different cosets and different offsets within a coset,
        // including the first and last positions and two queries sharing a coset.
        let queries = Queries::from_positions(vec![0, 3, 14, 37, 38, 63], LOG_SIZE);

        for fold_step in 1..=3 {
            // Build the sparse evaluation the way the verifier does from the decommitment.
            let (subset_evals, subset_domain_initial_indexes): (Vec<_>, Vec<_>) = queries
                .chunk_by(|a, b| a >> fold_step == b >> fold_step)
                .map(|subset_queries| {
                    let subset_start = (subset_queries[0] >> fold_step) << fold_step;
                    (
                        evals[subset_start..subset_start + (1 << fold_step)].to_vec(),
                        bit_reverse_index(subset_start, LOG_SIZE),
                    )
                })
                .unzip();
            let sparse_evaluation =
                SparseEvaluation::new(subset_evals, subset_domain_initial_indexes, fold_step);

            let actual = sparse_evaluation.fold_line(alpha, domain, fold_step);

            // The verifier compares the folded values against the next layer, which is the
            // polynomial folded `fold_step` times (see `fold_coset_works`), evaluated on the
            // `fold_step` times doubled domain at the folded query positions.
            let mut folded_coeffs = coeffs.clone();
            let mut folding_alpha = alpha;
            let mut folded_domain = domain;
            for _ in 0..fold_step {
                let (even, odd) = folded_coeffs.split_at(folded_coeffs.len() / 2);
                folded_coeffs = zip(even, odd)
                    .map(|(&f_e, &f_o)| (f_e + folding_alpha * f_o).double())
                    .collect();
                folding_alpha = folding_alpha * folding_alpha;
                folded_domain = folded_domain.double();
            }
            let folded_poly = LinePoly::new(folded_coeffs);
            let expected = queries
                .fold(fold_step)
                .iter()
                .map(|&query| {
                    let x = folded_domain.at(bit_reverse_index(query, folded_domain.log_size()));
                    folded_poly.eval_at_point(x.into())
                })
                .collect_vec();

            assert_eq!(actual, expected, "mismatch for fold_step {fold_step}");
        }
    }

    #[test]
    fn valid_proof_with_jumps_passes_verification() {
        for fold_step in 2..4 {
            for log_degree in 7..12 {
                let column = polynomial_evaluation(log_degree, LOG_BLOWUP_FACTOR);
                let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);
                let queries = Queries::from_positions(vec![5], column.domain.log_size());
                let config = FriParams::new(0, 1, LOG_BLOWUP_FACTOR, queries.len(), fold_step, 0);
                let decommitment_value = query_polynomial(&column, &queries);
                let prover = FriProver::commit(&mut test_channel(), config, &column, &twiddles);
                let proof = prover.decommit_on_queries(&queries, 0).proof;
                let bound = CirclePolyDegreeBound::new(log_degree);
                let verifier =
                    FriVerifier::commit(&mut test_channel(), config, proof, bound).unwrap();

                let res = verifier.decommit_on_queries(&queries, decommitment_value);
                assert!(
                    res.is_ok(),
                    "For degree {} and fold_step {}, got: {:?}.",
                    log_degree,
                    fold_step,
                    res.err()
                );
            }
        }
    }

    #[test]
    fn valid_proof_with_jumps_and_packed_leaves_passes_verification() {
        const LOG_DEGREE: u32 = 8;
        for fold_step in 1..4 {
            let column = polynomial_evaluation(LOG_DEGREE, LOG_BLOWUP_FACTOR);
            let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);
            let queries = Queries::from_positions(vec![5], column.domain.log_size());
            let config = FriParams::new(0, 1, LOG_BLOWUP_FACTOR, queries.len(), fold_step, 0);
            let decommitment_value = query_polynomial(&column, &queries);
            let prover = FriProver::commit(&mut test_channel(), config, &column, &twiddles);
            let proof = prover.decommit_on_queries(&queries, 0).proof;
            let bound = CirclePolyDegreeBound::new(LOG_DEGREE);
            let verifier = FriVerifier::commit(&mut test_channel(), config, proof, bound).unwrap();

            let res = verifier.decommit_on_queries(&queries, decommitment_value);
            assert!(res.is_ok(), "For fold_step {}, got: {:?}.", fold_step, res.err());
        }
    }
}
