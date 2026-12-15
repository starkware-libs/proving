use hashbrown::HashMap;
use itertools::{Itertools, zip_eq};
use num_traits::Zero;
use tracing::{Level, instrument, span};

use crate::core::channel::{Channel, MerkleChannel};
use crate::core::fields::m31::BaseField;
use crate::core::fields::qm31::{QM31, SecureField};
use crate::core::fri::{
    ExtendedFriLayerProof, ExtendedFriProof, FriLayerProof, FriLayerProofAux, FriParams, FriProof,
    FriProofAux,
};
use crate::core::poly::line::LinePoly;
use crate::core::proof_of_work::GrindOps;
use crate::core::queries::{Queries, draw_queries};
use crate::core::vcs_lifted::merkle_hasher::MerkleHasherLifted;
use crate::core::vcs_lifted::verifier::LOG_PACKED_LEAF_SIZE;
use crate::prover::backend::{Col, ColumnOps};
use crate::prover::line::LineEvaluation;
use crate::prover::poly::BitReversedOrder;
use crate::prover::poly::circle::{PolyOps, SecureEvaluation};
use crate::prover::poly::twiddles::TwiddleTree;
use crate::prover::secure_column::SecureColumnByCoords;
use crate::prover::vcs_lifted::ops::MerkleOpsLifted;
use crate::prover::vcs_lifted::prover::MerkleProverLifted;

pub trait FriOps: ColumnOps<BaseField> + PolyOps + Sized + ColumnOps<SecureField> {
    /// Folds a degree `d` polynomial into a degree `d / 2^k` polynomial, where `k = alphas.len()`.
    ///
    /// For i ∈ [0, k), the i-th fold computes the evaluation of `f_{i+1} = f_{i,0} + alphas[i] *
    /// f_{i,1}` on `E_{i+1} = pi(E_i)`, where:
    /// * `f_i` is the folded polynomial at fold i (`f_0 = eval`), evaluated on line domain `E_i`
    ///   (`E_0 = eval.domain()`).
    /// * `pi(x) = 2x^2 - 1` is the doubling map.
    /// * `f_{i,0}` and `f_{i,1}` are the polynomials determined by the identity `2*f_i(x) =
    ///   f_{i,0}(pi(x)) + x * f_{i,1}(pi(x))`.
    ///
    /// # Panics
    ///
    /// Panics if `alphas` is empty.
    fn fold_line(
        eval: &LineEvaluation<Self>,
        alphas: &[SecureField],
        twiddles: &TwiddleTree<Self>,
    ) -> LineEvaluation<Self>;

    /// Folds and accumulates a degree `d` circle polynomial into a degree `d/2` univariate
    /// polynomial.
    ///
    /// Let `src` be the evaluation of a circle polynomial `f` on a
    /// [`CircleDomain`] `E`. This function computes evaluations of `f' = f0
    /// + alpha * f1` on the x-coordinates of `E` such that `2f(p) = f0(px) + py * f1(px)`. The
    /// evaluations of `f'` are accumulated into `dst` by the formula `dst = dst * alpha^2 + f'`.
    ///
    /// # Panics
    ///
    /// Panics if `src` is not double the length of `dst`.
    ///
    /// [`CircleDomain`]: crate::core::poly::circle::CircleDomain
    // TODO(andrew): Make folding factor generic.
    // TODO(andrew): Fold directly into FRI layer to prevent allocation.
    fn fold_circle_into_line(
        src: &SecureEvaluation<Self, BitReversedOrder>,
        alpha: SecureField,
        twiddles: &TwiddleTree<Self>,
    ) -> LineEvaluation<Self>;

    /// Decomposes a FRI-space polynomial into a polynomial inside the fft-space and the
    /// remainder term.
    /// FRI-space: polynomials of total degree n/2.
    /// Based on lemma #12 from the CircleStark paper: f(P) = g(P)+ lambda * alternating(P),
    /// where lambda is the cosset diff of eval, and g is a polynomial in the fft-space.
    fn decompose(
        eval: &SecureEvaluation<Self, BitReversedOrder>,
    ) -> (SecureEvaluation<Self, BitReversedOrder>, SecureField);
}

/// Computes `len` folding alphas derived by repeated squaring: `[alpha, alpha^2, alpha^4, ...]`.
pub fn squared_alpha_powers(alpha: SecureField, len: u32) -> Vec<SecureField> {
    let mut alphas = Vec::with_capacity(len as usize);
    let mut alpha = alpha;
    for _ in 0..len {
        alphas.push(alpha);
        alpha = alpha * alpha;
    }
    alphas
}

pub struct FriDecommitResult<H: MerkleHasherLifted> {
    pub fri_proof: ExtendedFriProof<H>,
    pub query_positions: Vec<usize>,
    pub unsorted_query_locations: Vec<usize>,
}

/// A FRI prover that applies the FRI protocol to prove a set of polynomials are of low degree.
pub struct FriProver<'a, B: FriOps + MerkleOpsLifted<MC::H>, MC: MerkleChannel> {
    params: FriParams,
    first_layer: FriFirstLayerProver<'a, B, MC::H>,
    inner_layers: Vec<FriInnerLayerProver<B, MC::H>>,
    last_layer_poly: LinePoly,
    fold_proofs_of_work: Vec<u64>,
}
impl<'a, B: FriOps + MerkleOpsLifted<MC::H> + GrindOps<MC::C>, MC: MerkleChannel>
    FriProver<'a, B, MC>
{
    /// Runs the commitment phase of FRI on one circle evaluation over a canonic circle domain.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// * The evaluation is not from a sufficiently low degree circle polynomial.
    /// * The evaluation domain is not a canonic circle domain.
    /// * The FRI configuration is invalid (e.g. the blowup factor or fold step are too large for
    ///   the evaluation domain).
    #[instrument(skip_all)]
    pub fn commit(
        channel: &mut MC::C,
        params: FriParams,
        column: &'a SecureEvaluation<B, BitReversedOrder>,
        twiddles: &TwiddleTree<B>,
    ) -> Self {
        assert!(column.domain.is_canonic(), "not canonic");
        let first_layer = Self::commit_first_layer(channel, params.fold_step, column);
        let (inner_layers, last_layer_evaluation, fold_proofs_of_work) =
            Self::commit_inner_layers(channel, params, column, twiddles);
        let last_layer_poly = Self::commit_last_layer(channel, params, last_layer_evaluation);

        Self { params, first_layer, inner_layers, last_layer_poly, fold_proofs_of_work }
    }

    /// Commits to the first FRI layer.
    fn commit_first_layer(
        channel: &mut MC::C,
        fold_step: u32,
        column: &'a SecureEvaluation<B, BitReversedOrder>,
    ) -> FriFirstLayerProver<'a, B, MC::H> {
<<<<<<< HEAD
        // The circle-to-line fold is always equal to `params.fold_step`.
        // TODO(Leo): consider support for smaller steps.
        let layer = FriFirstLayerProver::new(column, params.fold_step);
        MC::mix_hash(channel, layer.merkle_tree.root());
||||||| e0035ffc8
        // The circle-to-line fold is always equal to `params.fold_step`.
        // TODO(Leo): consider support for smaller steps.
        let layer = FriFirstLayerProver::new(column, params.fold_step);
        MC::mix_root(channel, layer.merkle_tree.root());
=======
        let layer = FriFirstLayerProver::new(column, fold_step);
        MC::mix_root(channel, layer.merkle_tree.root());
>>>>>>> origin/sharp-8.0
        layer
    }

    /// Builds and commits to the inner FRI layers (all layers except the first and last).
    ///
    /// Returns all inner layers, the evaluation of the last layer and the nonces of the folding
    /// rounds' proofs of work.
    #[expect(clippy::type_complexity)]
    fn commit_inner_layers(
        channel: &mut MC::C,
        params: FriParams,
        column: &SecureEvaluation<B, BitReversedOrder>,
        twiddles: &TwiddleTree<B>,
    ) -> (Vec<FriInnerLayerProver<B, MC::H>>, LineEvaluation<B>, Vec<u64>) {
        let mut fold_proofs_of_work = Vec::new();
        let trace_log_size = column
            .domain
            .log_size()
            .checked_sub(params.log_blowup_factor)
            .expect("The evaluation domain is smaller than the blowup factor.");
        let fold_steps = params.fold_steps(trace_log_size).expect("Invalid FRI configuration.");
        let rounds_pow_bits = params.fold_rounds_pow_bits(trace_log_size);
        let (&first_fold_step, inner_fold_steps) = fold_steps.split_first().unwrap();
        let (&first_pow_bits, inner_pow_bits) = rounds_pow_bits.split_first().unwrap();

        Self::grind_fold_proof_of_work(channel, first_pow_bits, &mut fold_proofs_of_work);
        let folding_alpha = channel.draw_secure_felt();
        let mut layer_evaluation = B::fold_circle_into_line(column, folding_alpha, twiddles);

        // Apply any additional line folds requested for the first stage.
        if first_fold_step > 1 {
            let extra_line_folds = first_fold_step - 1;
            let alpha_sq_powers =
                squared_alpha_powers(folding_alpha * folding_alpha, extra_line_folds);
            layer_evaluation = B::fold_line(&layer_evaluation, &alpha_sq_powers, twiddles);
        }

<<<<<<< HEAD
        let last_layer_log_domain_size = params.last_layer_domain_size().ilog2();
        assert!(
            line_log_size >= last_layer_log_domain_size,
            "The circle-to-line fold results in a smaller line domain than the last layer."
        );
        // If we're already at the last layer, there are no inner layers to compute.
        if line_log_size == last_layer_log_domain_size {
            return (layers, layer_evaluation);
        }
        // While we can, skip `params.fold_step` layers.
        while line_log_size > last_layer_log_domain_size + params.fold_step {
            let layer = FriInnerLayerProver::new(layer_evaluation, params.fold_step);
            MC::mix_hash(channel, layer.merkle_tree.root());
||||||| e0035ffc8
        let last_layer_log_domain_size = params.last_layer_domain_size().ilog2();
        assert!(
            line_log_size >= last_layer_log_domain_size,
            "The circle-to-line fold results in a smaller line domain than the last layer."
        );
        // If we're already at the last layer, there are no inner layers to compute.
        if line_log_size == last_layer_log_domain_size {
            return (layers, layer_evaluation);
        }
        // While we can, skip `params.fold_step` layers.
        while line_log_size > last_layer_log_domain_size + params.fold_step {
            let layer = FriInnerLayerProver::new(layer_evaluation, params.fold_step);
            MC::mix_root(channel, layer.merkle_tree.root());
=======
        let mut layers = Vec::with_capacity(fold_steps.len() - 1);
        for (&fold_step, &pow_bits) in zip_eq(inner_fold_steps, inner_pow_bits) {
            let layer = FriInnerLayerProver::new(layer_evaluation, fold_step);
            MC::mix_root(channel, layer.merkle_tree.root());
            Self::grind_fold_proof_of_work(channel, pow_bits, &mut fold_proofs_of_work);
>>>>>>> origin/sharp-8.0
            let folding_alpha = channel.draw_secure_felt();
            let alpha_sq_powers = squared_alpha_powers(folding_alpha, fold_step);
            layer_evaluation = B::fold_line(&layer.evaluation, &alpha_sq_powers, twiddles);
            layers.push(layer);
        }

<<<<<<< HEAD
        // Do one last fold (of size 0 < k <= params.fold_step) to reach the correct size.
        let last_fold_step = line_log_size - last_layer_log_domain_size;
        let layer = FriInnerLayerProver::new(layer_evaluation, last_fold_step);
        MC::mix_hash(channel, layer.merkle_tree.root());
        let folding_alpha = channel.draw_secure_felt();
        let alpha_sq_powers = squared_alpha_powers(folding_alpha, last_fold_step);
        layer_evaluation = B::fold_line(&layer.evaluation, &alpha_sq_powers, twiddles);
        layers.push(layer);
||||||| e0035ffc8
        // Do one last fold (of size 0 < k <= params.fold_step) to reach the correct size.
        let last_fold_step = line_log_size - last_layer_log_domain_size;
        let layer = FriInnerLayerProver::new(layer_evaluation, last_fold_step);
        MC::mix_root(channel, layer.merkle_tree.root());
        let folding_alpha = channel.draw_secure_felt();
        let alpha_sq_powers = squared_alpha_powers(folding_alpha, last_fold_step);
        layer_evaluation = B::fold_line(&layer.evaluation, &alpha_sq_powers, twiddles);
        layers.push(layer);
=======
        (layers, layer_evaluation, fold_proofs_of_work)
    }
>>>>>>> origin/sharp-8.0

    /// Grinds `pow_bits` bits of proof of work for a folding round and mixes the nonce into the
    /// channel, if `pow_bits` is nonzero. A round that grinds no bits produces no nonce and leaves
    /// the channel untouched.
    ///
    /// Must be called after the round's layer commitment is mixed and before its folding alpha is
    /// drawn.
    fn grind_fold_proof_of_work(
        channel: &mut MC::C,
        pow_bits: u32,
        fold_proofs_of_work: &mut Vec<u64>,
    ) {
        if pow_bits == 0 {
            return;
        }
        let _span = span!(Level::INFO, "Grind", class = "Fold POW").entered();
        let nonce = B::grind(channel, pow_bits);
        channel.mix_u64(nonce);
        fold_proofs_of_work.push(nonce);
    }

    /// Builds and commits to the last layer.
    ///
    /// The layer is committed to by sending the verifier all the coefficients of the remaining
    /// polynomial.
    ///
    /// # Panics
    ///
    /// Panics if:
    /// * The evaluation domain size exceeds the maximum last layer domain size.
    /// * The evaluation is not of sufficiently low degree.
    fn commit_last_layer(
        channel: &mut MC::C,
        params: FriParams,
        evaluation: LineEvaluation<B>,
    ) -> LinePoly {
        assert_eq!(evaluation.len(), params.last_layer_domain_size());

        let evaluation = evaluation.to_cpu();
        let mut coeffs = evaluation.interpolate().into_ordered_coefficients();

        let last_layer_degree_bound = 1 << params.log_last_layer_degree_bound;
        let zeros = coeffs.split_off(last_layer_degree_bound);
        assert!(zeros.iter().all(SecureField::is_zero), "invalid degree");

        let last_layer_poly = LinePoly::from_ordered_coefficients(coeffs);
        channel.mix_felts(&last_layer_poly);

        last_layer_poly
    }

    /// Returns a FRI proof and the query positions.
    pub fn decommit(self, channel: &mut MC::C, pow_bits: u32) -> FriDecommitResult<MC::H> {
        let first_layer_log_size = self.first_layer.column.domain.log_size();

        // Proof of work.
        let span1 = span!(Level::INFO, "Grind", class = "Queries POW").entered();
        let proof_of_work = B::grind(channel, pow_bits);
        span1.exit();
        channel.mix_u64(proof_of_work);
        let unsorted_query_locations =
            draw_queries(channel, first_layer_log_size, self.params.n_queries);
        let queries = Queries::new(&unsorted_query_locations, first_layer_log_size);

        let fri_proof = self.decommit_on_queries(&queries, proof_of_work);
        FriDecommitResult {
            fri_proof,
            query_positions: queries.positions,
            unsorted_query_locations,
        }
    }

    /// # Panics
    ///
    /// Panics if the queries were sampled on the wrong domain size.
    pub fn decommit_on_queries(
        self,
        queries: &Queries,
        proof_of_work: u64,
    ) -> ExtendedFriProof<MC::H> {
        let Self { params, first_layer, inner_layers, last_layer_poly, fold_proofs_of_work } = self;

        let first_layer_proof = first_layer.decommit(queries, params.fold_step);

        let inner_layer_proofs = inner_layers
            .into_iter()
            .scan(queries.fold(params.fold_step), |layer_queries, layer| {
                let fold_step = layer.fold_step;
                let layer_proof = layer.decommit(layer_queries);
                *layer_queries = layer_queries.fold(fold_step);
                Some(layer_proof)
            })
            .collect_vec();

        let (inner_proofs, inner_layers_aux): (Vec<_>, Vec<_>) =
            inner_layer_proofs.into_iter().map(|p| (p.proof, p.aux)).unzip();

        ExtendedFriProof {
            proof: FriProof {
                first_layer: first_layer_proof.proof,
                inner_layers: inner_proofs,
                last_layer_poly,
                proof_of_work,
                fold_proofs_of_work,
            },
            aux: FriProofAux { first_layer: first_layer_proof.aux, inner_layers: inner_layers_aux },
        }
    }
}

/// Commitment to the first FRI layer.
struct FriFirstLayerProver<'a, B: FriOps + MerkleOpsLifted<H>, H: MerkleHasherLifted> {
    column: &'a SecureEvaluation<B, BitReversedOrder>,
    merkle_tree: MerkleProverLifted<B, H>,
    pack_leaves: bool,
}

impl<'a, B: FriOps + MerkleOpsLifted<H>, H: MerkleHasherLifted> FriFirstLayerProver<'a, B, H> {
    fn new(first_layer_column: &'a SecureEvaluation<B, BitReversedOrder>, fold_step: u32) -> Self {
        let pack_leaves =
            first_layer_column.values.len().ilog2() >= LOG_PACKED_LEAF_SIZE && fold_step > 1;
        let log_rows_per_leaf = if pack_leaves { LOG_PACKED_LEAF_SIZE } else { 0 };
        let log_column_size = first_layer_column.values.len().ilog2() - log_rows_per_leaf;
        let merkle_tree = MerkleProverLifted::commit(
            first_layer_column.values.columns.iter().collect_vec(),
            log_column_size,
            log_rows_per_leaf,
        );

        FriFirstLayerProver { column: first_layer_column, merkle_tree, pack_leaves }
    }

    fn decommit(self, queries: &Queries, fold_step: u32) -> ExtendedFriLayerProof<H> {
        assert_eq!(queries.log_domain_size, self.column.domain.log_size());

        let (decommitment_positions, column_witness, value_map) =
            compute_decommitment_positions_and_witness_evals(
                self.column,
                &queries.positions,
                fold_step,
            );

        let decommitment_positions = if self.pack_leaves {
            decommitment_positions
                .iter()
                .map(|position| position >> LOG_PACKED_LEAF_SIZE)
                .dedup()
                .collect_vec()
        } else {
            decommitment_positions
        };
        // We can pass an empty vector to the merkle decommit because we don't use its returned
        // opened values.
        // TODO(Leo): consider adding a method to merkle prover to decommit only the auth paths.
        let (_, decommitment) =
            self.merkle_tree.decommit(&decommitment_positions, Vec::<&Col<B, BaseField>>::new());
        let commitment = self.merkle_tree.root();

        ExtendedFriLayerProof {
            proof: FriLayerProof {
                fri_witness: column_witness,
                decommitment: decommitment.decommitment,
                commitment,
            },
            aux: FriLayerProofAux { all_values: vec![value_map], decommitment: decommitment.aux },
        }
    }
}

/// A FRI layer comprises of a merkle tree that commits to evaluations of a polynomial.
///
/// If `pack_leaves` is set, each Merkle leaf commits to the values on a FRI coset of size
/// `2^LOG_PACKED_LEAF_SIZE`; otherwise, each leaf commits to a single QM31 value.
struct FriInnerLayerProver<B: FriOps + MerkleOpsLifted<H>, H: MerkleHasherLifted> {
    evaluation: LineEvaluation<B>,
    merkle_tree: MerkleProverLifted<B, H>,
    fold_step: u32,
    pack_leaves: bool,
}

impl<B: FriOps + MerkleOpsLifted<H>, H: MerkleHasherLifted> FriInnerLayerProver<B, H> {
    fn new(evaluation: LineEvaluation<B>, fold_step: u32) -> Self {
        let pack_leaves = evaluation.values.len().ilog2() >= LOG_PACKED_LEAF_SIZE && fold_step > 1;
        let log_rows_per_leaf = if pack_leaves { LOG_PACKED_LEAF_SIZE } else { 0 };
        let log_column_size = evaluation.values.len().ilog2() - log_rows_per_leaf;
        let merkle_tree = MerkleProverLifted::commit(
            evaluation.values.columns.iter().collect_vec(),
            log_column_size,
            log_rows_per_leaf,
        );

        FriInnerLayerProver { evaluation, merkle_tree, fold_step, pack_leaves }
    }

    fn decommit(self, queries: &Queries) -> ExtendedFriLayerProof<H> {
        let (decommitment_positions, fri_witness, value_map) =
            compute_decommitment_positions_and_witness_evals(
                &self.evaluation.values,
                queries,
                self.fold_step,
            );

        let decommitment_positions = if self.pack_leaves {
            decommitment_positions
                .iter()
                .map(|position| position >> LOG_PACKED_LEAF_SIZE)
                .dedup()
                .collect_vec()
        } else {
            decommitment_positions
        };
        // We can pass an empty vector to the merkle decommit because we don't use its returned
        // opened values.
        let (_, decommitment) =
            self.merkle_tree.decommit(&decommitment_positions, Vec::<&Col<B, BaseField>>::new());
        let commitment = self.merkle_tree.root();

        ExtendedFriLayerProof {
            proof: FriLayerProof {
                fri_witness,
                decommitment: decommitment.decommitment,
                commitment,
            },
            aux: FriLayerProofAux { all_values: vec![value_map], decommitment: decommitment.aux },
        }
    }
}

/// Returns a column's merkle tree decommitment positions and the evals the verifier can't
/// deduce from previous computations but requires for decommitment and folding.
///
/// Returns a map from leaf index to its value.
fn compute_decommitment_positions_and_witness_evals(
    column: &SecureColumnByCoords<impl PolyOps>,
    query_positions: &[usize],
    fold_step: u32,
) -> (Vec<usize>, Vec<QM31>, HashMap<usize, QM31>) {
    let mut decommitment_positions = Vec::new();
    let mut witness_evals = Vec::new();
    let mut value_map = HashMap::new();

    // Group queries by the folding coset they reside in.
    for subset_queries in query_positions.chunk_by(|a, b| a >> fold_step == b >> fold_step) {
        let subset_start = (subset_queries[0] >> fold_step) << fold_step;
        let subset_decommitment_positions = subset_start..subset_start + (1 << fold_step);
        let mut subset_queries_iter = subset_queries.iter().peekable();

        for position in subset_decommitment_positions {
            // Add decommitment position.
            decommitment_positions.push(position);

            let eval = column.at(position);
            value_map.insert(position, eval);

            // Only add evals the verifier can't calculate.
            if subset_queries_iter.next_if_eq(&&position).is_none() {
                witness_evals.push(eval);
            }
        }
    }

    (decommitment_positions, witness_evals, value_map)
}

#[cfg(test)]
mod tests {

    use num_traits::One;
    use rand::rngs::SmallRng;
    use rand::{Rng, SeedableRng};

    use crate::core::circle::{CirclePointIndex, Coset};
    use crate::core::fields::m31::BaseField;
    use crate::core::fields::qm31::{SECURE_EXTENSION_DEGREE, SecureField};
    use crate::core::fri::FriParams;
    use crate::core::poly::circle::CircleDomain;
    use crate::core::queries::Queries;
    use crate::core::test_utils::test_channel;
    use crate::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
    use crate::core::vcs_lifted::verifier::PACKED_LEAF_SIZE;
    use crate::prover::backend::cpu::CpuCirclePoly;
    use crate::prover::backend::simd::SimdBackend;
    use crate::prover::backend::{Col, Column, CpuBackend};
    use crate::prover::poly::BitReversedOrder;
    use crate::prover::poly::circle::{PolyOps, SecureEvaluation};
    use crate::prover::secure_column::SecureColumnByCoords;
    use crate::prover::vcs_lifted::ops::PackLeavesOps;

    /// Default blowup factor used for tests.
    const LOG_BLOWUP_FACTOR: u32 = 2;

    type FriProver<'a> = super::FriProver<'a, CpuBackend, Blake2sMerkleChannel>;

    #[test]
    #[should_panic = "invalid degree"]
    fn committing_high_degree_polynomial_fails() {
        const LOG_EXPECTED_BLOWUP_FACTOR: u32 = LOG_BLOWUP_FACTOR;
        const LOG_INVALID_BLOWUP_FACTOR: u32 = LOG_BLOWUP_FACTOR - 1;
        let config = FriParams::new(0, 2, LOG_EXPECTED_BLOWUP_FACTOR, 3, 1, 0);
        let column = polynomial_evaluation(6, LOG_INVALID_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);

        FriProver::commit(&mut test_channel(), config, &column, &twiddles);
    }

    #[test]
    #[should_panic = "not canonic"]
    fn committing_column_from_invalid_domain_fails() {
        let invalid_domain = CircleDomain::new(Coset::new(CirclePointIndex::generator(), 3));
        assert!(!invalid_domain.is_canonic(), "must be an invalid domain");
        let config = FriParams::new(0, 2, 2, 3, 1, 0);
        let column = SecureEvaluation::new(
            invalid_domain,
            [SecureField::one(); 1 << 4].into_iter().collect(),
        );
        let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);

        FriProver::commit(&mut test_channel(), config, &column, &twiddles);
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

    #[test]
    fn test_fri_commit_decommit_with_jumps() {
        let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, 3, 2, 0);
        let column = polynomial_evaluation(6, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);

        let prover = FriProver::commit(&mut test_channel(), config, &column, &twiddles);
        let queries = Queries::from_positions(vec![0, 3], 6 + LOG_BLOWUP_FACTOR);
        prover.decommit_on_queries(&queries, 0);
    }

    #[test]
    fn test_fri_commit_decommit_with_packed_leaves() {
        for fold_step in 2..=4 {
            let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, 3, fold_step, 0);
            let column = polynomial_evaluation(8, LOG_BLOWUP_FACTOR);
            let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);

            let prover = FriProver::commit(&mut test_channel(), config, &column, &twiddles);
            let queries = Queries::from_positions(vec![1, 6, 11], 8 + LOG_BLOWUP_FACTOR);
            prover.decommit_on_queries(&queries, 0);
        }
    }

    #[test]
    fn test_fri_commit_decommit_with_packed_leaves_simd() {
        for fold_step in 2..=4 {
            let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, 3, fold_step, 0);
            let cpu_eval = polynomial_evaluation(8, LOG_BLOWUP_FACTOR);
            let column = SecureEvaluation::new(
                cpu_eval.domain,
                cpu_eval.values.to_vec().into_iter().collect(),
            );
            let twiddles = SimdBackend::precompute_twiddles(column.domain.half_coset);
            let prover = super::FriProver::<'_, SimdBackend, Blake2sMerkleChannel>::commit(
                &mut test_channel(),
                config,
                &column,
                &twiddles,
            );
            let queries = Queries::from_positions(vec![1, 6, 11], 8 + LOG_BLOWUP_FACTOR);
            prover.decommit_on_queries(&queries, 0);
        }
    }

    #[test]
    fn test_fri_commit_decommit_keccak256_cpu() {
        use crate::core::channel::Keccak256Channel;
        use crate::core::vcs_lifted::keccak256_merkle::Keccak256MerkleChannel;

        let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, 3, 2, 0);
        let column = polynomial_evaluation(6, LOG_BLOWUP_FACTOR);
        let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);

        let prover = super::FriProver::<'_, CpuBackend, Keccak256MerkleChannel>::commit(
            &mut Keccak256Channel::default(),
            config,
            &column,
            &twiddles,
        );
        let queries = Queries::from_positions(vec![0, 3], 6 + LOG_BLOWUP_FACTOR);
        prover.decommit_on_queries(&queries, 0);
    }

    #[test]
    fn test_fri_commit_decommit_keccak256_simd() {
        use crate::core::channel::Keccak256Channel;
        use crate::core::vcs_lifted::keccak256_merkle::Keccak256MerkleChannel;

        let config = FriParams::new(0, 2, LOG_BLOWUP_FACTOR, 3, 2, 0);
        let cpu_eval = polynomial_evaluation(8, LOG_BLOWUP_FACTOR);
        let column =
            SecureEvaluation::new(cpu_eval.domain, cpu_eval.values.to_vec().into_iter().collect());
        let twiddles = SimdBackend::precompute_twiddles(column.domain.half_coset);
        let prover = super::FriProver::<'_, SimdBackend, Keccak256MerkleChannel>::commit(
            &mut Keccak256Channel::default(),
            config,
            &column,
            &twiddles,
        );
        let queries = Queries::from_positions(vec![1, 6, 11], 8 + LOG_BLOWUP_FACTOR);
        prover.decommit_on_queries(&queries, 0);
    }

    #[test]
    fn test_pack_leaves_input_simd_matches_cpu() {
        for log_size in 2..8 {
            let values = (0..1 << log_size).map(|i| {
                SecureField::from_m31_array(core::array::from_fn(|coord| {
                    BaseField::from_u32_unchecked((i * SECURE_EXTENSION_DEGREE + coord) as u32)
                }))
            });
            let values = SecureColumnByCoords::<SimdBackend>::from_iter(values);

            let cpu_values = values.to_cpu();
            let cpu_cols: [&Col<CpuBackend, BaseField>; SECURE_EXTENSION_DEGREE] =
                core::array::from_fn(|i| &cpu_values.columns[i]);
            let generic: [Col<CpuBackend, BaseField>; SECURE_EXTENSION_DEGREE * PACKED_LEAF_SIZE] =
                <CpuBackend as PackLeavesOps>::pack_leaves_input(&cpu_cols);
            let simd_cols: [&Col<SimdBackend, BaseField>; SECURE_EXTENSION_DEGREE] =
                core::array::from_fn(|i| &values.columns[i]);
            let simd: [Col<SimdBackend, BaseField>; SECURE_EXTENSION_DEGREE * PACKED_LEAF_SIZE] =
                <SimdBackend as PackLeavesOps>::pack_leaves_input(&simd_cols);

            for col in 0..SECURE_EXTENSION_DEGREE * PACKED_LEAF_SIZE {
                assert_eq!(
                    generic[col].to_cpu(),
                    simd[col].to_cpu(),
                    "mismatch at log_size={log_size}, col={col}"
                );
            }
        }
    }
}
