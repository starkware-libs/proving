use circuits::context::{Context, Var};
use circuits::eval;
use circuits::hash::HashValue;
use circuits::ivalue::IValue;
use circuits::ops::{eq, mul};
use circuits::simd::Simd;
use circuits::utils::select_by_index;
use circuits::wrappers::U32Wrapper;
use itertools::{Itertools, zip_eq};
use stwo::core::circle::CirclePoint;
use stwo::core::fri::{FriConfig, FriParams};
use stwo::core::vcs_lifted::verifier::{LOG_PACKED_LEAF_SIZE, PACKED_LEAF_SIZE};

use crate::channel::Channel;
use crate::circle::{
    compute_half_coset_points, double_x, generator_point_simd, repeated_double_point_simd,
    sub_points_simd,
};
use crate::fri_proof::{FriCommitProof, FriProof, FriWitness};
use crate::merkle::{hash_leaf_qm31, hash_node, hash_packed_leaf_qm31s, verify_merkle_path};
use crate::select_queries::Queries;

#[cfg(test)]
#[path = "fri_test.rs"]
pub mod test;

/// Mixes the FRI config into the channel.
pub fn mix_fri_config<Value: IValue>(
    context: &mut Context<Value>,
    channel: &mut Channel,
    config: &FriConfig,
) {
    // The stwo protocol does not mix the trace log size (see `stwo::core::pcs::PcsConfig`).
    let FriConfig { params, trace_log_size: _ } = config;
    let FriParams {
        pow_bits,
        log_blowup_factor,
        n_queries,
        log_last_layer_degree_bound,
        fold_step,
        fold_pow_bits,
    } = params;
    let words = [
        *pow_bits,
        *log_blowup_factor,
        (*n_queries).try_into().unwrap(),
        *log_last_layer_degree_bound,
        *fold_step,
        *fold_pow_bits,
    ]
    .map(|value| U32Wrapper::const_u32(context, value));
    channel.mix_u32s(context, words.into_iter());
}

/// Commits to the FRI layers, verifies the folding proofs-of-work, and returns the random alphas.
///
/// Proof of work is only verified for rounds with positive proof of work bits. Whether a round
/// grinds depends only on the config, so rounds that do not grind add no gates.
pub fn fri_commit(
    context: &mut Context<impl IValue>,
    channel: &mut Channel,
    proof: &FriCommitProof<Var>,
    rounds_pow_bits: &[u32],
) -> Vec<Var> {
    let mut fold_pow_nonces = proof.fold_pow_nonces.iter();

    let mut alphas = Vec::new();
    for (root, &pow_bits) in zip_eq(&proof.layer_commitments, rounds_pow_bits) {
        channel.mix_commitment(context, root);
        if pow_bits != 0 {
            let nonce = *fold_pow_nonces.next().expect("missing folding proof of work nonce");
            channel.pow(context, pow_bits, nonce);
        }
        alphas.push(channel.draw_qm31(context));
    }
    assert!(fold_pow_nonces.next().is_none(), "unused folding proof of work nonce");
    channel.mix_qm31s(context, proof.last_layer_coefs.iter().cloned());

    alphas
}

/// Validates that the values in `fri_input` are consistent with the FRI commitment.
#[allow(clippy::too_many_arguments)]
pub fn fri_decommit<Value: IValue>(
    context: &mut Context<Value>,
    proof: &FriProof<Var>,
    config: &FriConfig,
    fri_input: Vec<Var>,
    mut bits: &[Vec<Var>],
    queries: Queries,
    alphas: &[Var],
) {
    let FriProof {
        commit: FriCommitProof { layer_commitments, fold_pow_nonces: _, last_layer_coefs },
        pow_nonce: _,
        auth_paths,
        witness: FriWitness(witness_per_query_per_tree),
    } = proof;

    let mut layer_values = fri_input;
    let mut base_point = queries.points.clone();
    let mut packed_bits = queries.bits.as_slice();

<<<<<<< HEAD
    let log_last_layer_degree_bound = config.params.log_last_layer_degree_bound;
    let mut log_degree_bound = config.trace_log_size;
    let mut step = config.params.fold_step;
    assert!(log_degree_bound >= log_last_layer_degree_bound + step);
||||||| e0035ffc8
    let mut log_degree_bound = config.trace_log_size;
    let mut step = config.params.fold_step;
    assert!(log_degree_bound >= step);
    assert_eq!(config.params.log_last_layer_degree_bound, 0);
=======
    assert_eq!(config.params.log_last_layer_degree_bound, 0);
    let mut fold_steps = config.fold_steps().expect("Invalid FRI configuration.").into_iter();
    let mut step = fold_steps.next().unwrap();
>>>>>>> origin/sharp-8.0

    // Translate base_point to the base of the current circle domain.
    let mut packed_lowest_bits = packed_bits.split_off(..usize::try_from(step).unwrap()).unwrap();
    base_point = circle_translate_to_base_point(context, base_point, packed_lowest_bits);
    // Compute twiddles.
    let mut twiddles_per_fold = circle_compute_twiddles_from_base_point(context, &base_point, step);
    // Number of times to double the base point.
    // Since the first fold is circle-to-line, we double the base point step - 1 times.
    let mut n_doubles = step - 1;

    for (tree_idx, (root, witness_per_query)) in
        zip_eq(layer_commitments, witness_per_query_per_tree).enumerate()
    {
        let log_layer_size: u32 = bits.len().try_into().unwrap();

        // Validate that the fri query is in the correct position inside the guessed
        // `witness_per_query`.
        validate_query_position_in_coset(
            context,
            witness_per_query,
            &layer_values,
            bits.split_off(..usize::try_from(step).unwrap()).unwrap(),
        );

        // Check merkle decommitment.
        for (query_idx, witness) in witness_per_query.iter().enumerate() {
            let pack_leaves = log_layer_size >= LOG_PACKED_LEAF_SIZE && step > 1;
            // Compute the leaves.
            let (mut leaves, n_folds): (Vec<HashValue<Var>>, u32) = if pack_leaves {
                (
                    witness
                        .chunks(PACKED_LEAF_SIZE)
                        .map(|chunk| hash_packed_leaf_qm31s(context, chunk.try_into().unwrap()))
                        .collect(),
                    step - LOG_PACKED_LEAF_SIZE,
                )
            } else {
                (witness.iter().map(|val| hash_leaf_qm31(context, *val)).collect(), step)
            };

            // Compute the merkle root of the witness values. Each fold halves the active prefix
            // of `leaves`, leaving the root at index 0.
            let witness_root = {
                for fold in 0..n_folds {
                    for i in 0..1 << (n_folds - fold - 1) {
                        leaves[i] = hash_node(context, &leaves[2 * i], &leaves[2 * i + 1]);
                    }
                }
                leaves[0].clone()
            };
            // Verify the rest of the authentication path.
            let auth_path = auth_paths.at(tree_idx, query_idx);
            let bits_for_query = bits.iter().map(|b| b[query_idx]).collect_vec();
            verify_merkle_path(context, witness_root, &bits_for_query, root, auth_path);
        }

        // Compute alpha, alpha^2, ..., alpha^(2^(step - 1));
        let mut alpha_powers = Vec::with_capacity(step.try_into().unwrap());
        let mut alpha_pow = alphas[tree_idx];
        alpha_powers.push(alpha_pow);
        for _ in 0..step - 1 {
            alpha_pow = mul(context, alpha_pow, alpha_pow);
            alpha_powers.push(alpha_pow);
        }

        // Unpack twiddles from [fold][twiddle_packed] to per-query [fold][twiddle].
        let twiddles_per_query: Vec<Vec<Vec<Var>>> = (0..config.params.n_queries)
            .map(|q| {
                twiddles_per_fold
                    .iter()
                    .map(|twiddles_at_layer| {
                        twiddles_at_layer
                            .iter()
                            .map(|simd| *Simd::unpack_idx(context, simd, q).raw())
                            .collect()
                    })
                    .collect()
            })
            .collect();

        // Compute the next layer.
        layer_values = zip_eq(witness_per_query, twiddles_per_query)
            .map(|(witness, twiddles_per_fold)| {
                fold_coset(context, witness, &twiddles_per_fold, &alpha_powers)
            })
            .collect();

<<<<<<< HEAD
        log_degree_bound = log_degree_bound.saturating_sub(step);
        if log_degree_bound == log_last_layer_degree_bound {
||||||| e0035ffc8
        log_degree_bound = log_degree_bound.saturating_sub(step);
        if log_degree_bound == 0 {
=======
        if tree_idx == layer_commitments.len() - 1 {
>>>>>>> origin/sharp-8.0
            break;
        }
        // Double the base point to get the query domain point corresponding to `layer_values` for
        // the next step. This is done after the early exit check because the query domain
        // points are not needed after we exit the loop.
        let query_domain_point = repeated_double_point_simd(context, &base_point, n_doubles);
<<<<<<< HEAD

        // Advance step for the next iteration, then set `n_doubles` to the new step.
        step = std::cmp::min(step, log_degree_bound - log_last_layer_degree_bound);
||||||| e0035ffc8

        // Update the number of times to double the base point for the next step.
=======
        step = fold_steps.next().unwrap();
>>>>>>> origin/sharp-8.0
        n_doubles = step;

        packed_lowest_bits = packed_bits.split_off(..usize::try_from(step).unwrap()).unwrap();

        // Translate query_domain_point to the base of the current coset.
        base_point = translate_to_base_point(context, query_domain_point, packed_lowest_bits);

        // Compute twiddles for the next step.
        twiddles_per_fold = compute_twiddles_from_base_point(context, &base_point, step);
    }
<<<<<<< HEAD
||||||| e0035ffc8
    // The last fri layer log size is equal to the log blowup factor.
=======
    assert!(fold_steps.next().is_none());
    // The last fri layer log size is equal to the log blowup factor.
>>>>>>> origin/sharp-8.0
    let log_blowup_factor: usize = config.params.log_blowup_factor.try_into().unwrap();
    let log_last_layer_degree_bound: usize = log_last_layer_degree_bound.try_into().unwrap();
    let log_last_layer_domain_size = log_blowup_factor + log_last_layer_degree_bound;
    assert_eq!(bits.len(), log_last_layer_domain_size);
    assert_eq!(packed_bits.len(), log_last_layer_domain_size);

    // The last base point's y-coords hasn't been used by `compute_twiddles_from_base_point` if the
    // last step was = 1.
    if step == 1 {
        Simd::mark_partly_used(context, &base_point.y);
    }

    check_last_layer(
        context,
        last_layer_coefs,
        &layer_values,
        &base_point.x,
        n_doubles,
        log_last_layer_degree_bound,
    );
}

/// Checks that each `layer_values[q]` equals the last-layer polynomial evaluated at the query's
/// x-coordinate on the last-layer domain.
///
/// `last_layer_coefs` holds the polynomial coefficients in bit-reversed order (see
/// [stwo::core::poly::line::LinePoly]).
///
/// # Arguments
///
/// - `base_point_x`: packed x-coordinate of each query's final-coset base point.
/// - `n_doubles`: number of `double_x` applications that map `base_point_x` to the query's
///   x-coordinate on the last-layer domain.
fn check_last_layer<Value: IValue>(
    context: &mut Context<Value>,
    last_layer_coefs: &[Var],
    layer_values: &[Var],
    base_point_x: &Simd,
    n_doubles: u32,
    log_last_layer_degree_bound: usize,
) {
    assert_eq!(last_layer_coefs.len(), 1 << log_last_layer_degree_bound);

    if log_last_layer_degree_bound == 0 {
        // The polynomial is a constant; every query value must equal that constant.
        let last_layer_val = last_layer_coefs[0];
        for value in layer_values {
            eq(context, *value, last_layer_val);
        }
        return;
    }

    // Compute the per-query x-coordinate on the last-layer domain and all its needed doublings.
    // First advances the base_point to the last layer's domain by doubling it `n_doubles` times,
    // then doubles it `log_last_layer_degree_bound - 1` times more and saves the last
    // `log_last_layer_degree_bound` doublings in `doublings_simd`, with `doublings_simd[0]`
    // being the value after `n_doubles` doublings.
    let mut cur_x = base_point_x.clone();
    for _ in 0..n_doubles {
        cur_x = double_x(context, &cur_x);
    }
    let mut doublings_simd = Vec::with_capacity(log_last_layer_degree_bound);
    for _ in 1..log_last_layer_degree_bound {
        doublings_simd.push(cur_x.clone());
        cur_x = double_x(context, &cur_x);
    }
    doublings_simd.push(cur_x);

    // TODO(DanC): Consider evaluating the polynomials using the queries SIMD, unpacking
    // last_layer_coefs into 4 M31s instead. This could be more efficient for high query
    // counts and low degree bounds.
    for (q, value) in layer_values.iter().enumerate() {
        let query_doublings: Vec<Var> =
            doublings_simd.iter().map(|s| *Simd::unpack_idx(context, s, q).raw()).collect();
        let expected = eval_line_poly(context, last_layer_coefs, &query_doublings);
        eq(context, *value, expected);
    }
}

/// Evaluates a line polynomial given by bit-reversed `coeffs` using the precomputed
/// `[x, double_x(x), double_x^2(x), ..., double_x^(log_size - 1)(x)]`.
fn eval_line_poly<Value: IValue>(
    context: &mut Context<Value>,
    coeffs: &[Var],
    doublings: &[Var],
) -> Var {
    let mut values = coeffs.to_vec();
    let mut next_len = values.len();
    assert_eq!(next_len, 1 << doublings.len());
    // Each round halves `values`, combining pairs via the innermost doubling first. Matches
    // the recursive split in `stwo::core::poly::utils::fold`.
    for &factor in doublings {
        next_len /= 2;
        for i in 0..next_len {
            let lhs = values[i];
            let rhs = values[next_len + i];
            values[i] = eval!(context, (lhs) + ((rhs) * (factor)));
        }
    }
    values[0]
}

/// Folds a coset of log size n to a point using the folding coefficients `alphas`.
/// `twiddles_per_fold[i]` contains the twiddles needed at fold i, and has length 2^(n - 1 - i).
fn fold_coset<Value: IValue>(
    context: &mut Context<Value>,
    coset_values: &[Var],
    twiddles_per_fold: &[Vec<Var>],
    alphas: &[Var],
) -> Var {
    assert_eq!(coset_values.len(), 1 << twiddles_per_fold.len());
    let mut values = coset_values.to_vec();

    for (alpha, twiddles) in zip_eq(alphas, twiddles_per_fold) {
        for (j, t) in twiddles.iter().enumerate() {
            let (even, odd) = (values[2 * j], values[2 * j + 1]);
            let g = eval!(context, (even) + (odd));
            let h = eval!(context, ((even) - (odd)) * (*t));
            values[j] = eval!(context, (g) + ((*alpha) * (h)));
        }
    }
    values[0]
}

/// Verifies that the query value is in the correct position among the guessed coset values.
///
/// # Arguments
///
/// - `context`: the circuit's context.
/// - `witness_per_query`: for each query, the values of the layer's polynomial on the coset (in the
///   case of the circle-to-line fold, it's a circle domain) containing the query point. The domain
///   log size is equal to this layer's fri fold step.
/// - `layer_values`: the query values.
/// - `bits`: for each query, the coset log size-many lowest significant bits of the query position.
fn validate_query_position_in_coset<Value: IValue>(
    context: &mut Context<Value>,
    witness_per_query: &[Vec<Var>],
    layer_values: &[Var],
    bits: &[Vec<Var>],
) {
    for (query_idx, (query_value, coset)) in zip_eq(layer_values, witness_per_query).enumerate() {
        let bits: Vec<Var> = bits.iter().map(|b| b[query_idx]).collect();
        let expected_query_value = select_by_index(context, coset, &bits);
        eq(context, *query_value, expected_query_value);
    }
}

/// Computes the twiddles needed for a circle-to-line FRI fold step.
///
/// Prepends y-coordinate twiddles for the first circle-to-line fold, then delegates to
/// [compute_x_twiddles] for the remaining x-coordinate folds.
fn circle_compute_twiddles_from_base_point<Value: IValue>(
    context: &mut Context<Value>,
    base_point: &CirclePoint<Simd>,
    fold_step: u32,
) -> Vec<Vec<Simd>> {
    assert!(fold_step > 0);

    if fold_step == 1 {
        return vec![vec![base_point.y.inv(context)]];
    }

    // For circle-to-line, the witness domain is a circle domain with half-coset of size
    // `fold_step - 1`.
    let coset_points = compute_half_coset_points(context, base_point, fold_step - 1);
    if let Some(last_pt) = coset_points.iter().skip(1).last() {
        Simd::mark_partly_used(context, &last_pt.y);
    }

    // The first fold uses y-coordinate twiddles (one per pair of conjugate points).
    let y_coords_inv: Vec<Simd> = coset_points.iter().map(|p| p.y.inv(context)).collect();
    let mut twiddles_per_fold: Vec<Vec<Simd>> = vec![
        y_coords_inv
            .into_iter()
            .flat_map(|y_inv| [y_inv.clone(), eval!(context, -(y_inv))])
            .collect(),
    ];

    // The remaining folds use x-coordinate twiddles, reusing the same coset points.
    let x_coords: Vec<Simd> = coset_points.into_iter().map(|p| p.x).collect();
    twiddles_per_fold.extend(compute_x_twiddles(context, x_coords, fold_step - 1));
    twiddles_per_fold
}

/// Computes x-coordinate twiddles from pre-computed coset x-coordinates.
///
/// Performs `num_folds` rounds: each round inverts the current x-coordinates, then squashes them
/// via `double_x` for the next round.
fn compute_x_twiddles<Value: IValue>(
    context: &mut Context<Value>,
    mut x_coords: Vec<Simd>,
    num_folds: u32,
) -> Vec<Vec<Simd>> {
    let mut twiddles_per_fold: Vec<Vec<Simd>> = vec![];
    for fold_idx in 0..num_folds {
        twiddles_per_fold.push(x_coords.iter().map(|x| x.inv(context)).collect());
        // Don't add unused gates in the last iteration.
        if fold_idx != num_folds - 1 {
            x_coords = x_coords.iter().step_by(2).map(|x| double_x(context, x)).collect();
        }
    }
    twiddles_per_fold
}

/// Computes the twiddles needed for a single line-to-line FRI fold step.
///
/// Returns a `Vec<Vec<Simd>>` indexed as `[fold_idx][twiddle_within_fold]`, where each twiddle is
/// SIMD-packed across queries. All twiddles are inverse x-coordinates.
///
/// # Arguments
///
/// - `context`: the circuit's context.
/// - `base_point`: for each query, the first point of the coset of log size `fold_step` that
///   contains the query. More precisely, if the query index has a little-endian bit decomposition
///   a₁a₂a₃a₄...aₙ then its base point is the circle point with index 0...0a_{step + 1}...aₙ. So,
///   for example, for a query with index 101110 and step = 2, its base point has index 001110.
/// - `fold_step`: the folding step for the current FRI fold.
fn compute_twiddles_from_base_point<Value: IValue>(
    context: &mut Context<Value>,
    base_point: &CirclePoint<Simd>,
    fold_step: u32,
) -> Vec<Vec<Simd>> {
    assert!(fold_step > 0);

    let coset_points = compute_half_coset_points(context, base_point, fold_step);
    // The y-coordinate of the last point of half_coset is not necessarily used. In the special case
    // where half_coset consists only of the base point, we don't enter this code path (this special
    // case happens if and only if fold step = 1).
    if let Some(last_pt) = coset_points.iter().skip(1).last() {
        Simd::mark_partly_used(context, &last_pt.y);
    }

    let x_coords: Vec<Simd> = coset_points.into_iter().map(|p| p.x).collect();
    compute_x_twiddles(context, x_coords, fold_step)
}

/// Translates each packed query point to the base point of its local circle domain for the
/// circle-to-line fold.
///
/// Wraps [translate_to_base_point] by first handling the circle-specific bit (negating y).
fn circle_translate_to_base_point<Value: IValue>(
    context: &mut Context<Value>,
    mut base_point: CirclePoint<Simd>,
    packed_bits: &[Simd],
) -> CirclePoint<Simd> {
    let minus_y_coord = eval!(context, -(base_point.y));
    // Select between `point` and `point - g_0` (implemented by negating `y`).
    base_point = CirclePoint {
        x: base_point.x.clone(),
        y: Simd::select(context, &packed_bits[0], &base_point.y, &minus_y_coord),
    };
    translate_to_base_point(context, base_point, &packed_bits[1..])
}

/// Translates each packed query point to the base point of its local FRI coset.
///
/// For each SIMD lane `j`, when the corresponding bit is `1`, the function subtracts the circle
/// generator corresponding to this bit position; when it is `0`, it leaves the point unchanged.
///
/// Applying this for all provided bits clears the least significant `step`-many bits of each query.
///
/// # Arguments
///
/// - `context`: the circuit context.
/// - `base_point`: packed query points to translate.
/// - `packed_bits`: the least significant `step`-many bits of the current queries (where `step` is
///   the fold_step of the current FRI fold).
fn translate_to_base_point<Value: IValue>(
    context: &mut Context<Value>,
    mut base_point: CirclePoint<Simd>,
    packed_bits: &[Simd],
) -> CirclePoint<Simd> {
    let n_queries = base_point.x.len();

    for (i, bit) in (1..).zip(packed_bits) {
        // The group inverse of the generator of the subgroup of size 2^i.
        let cur_gen_pt = generator_point_simd(context, i, n_queries);
        // Select between `point` and `point - cur_gen_pt`.
        let point_if_bit = sub_points_simd(context, &base_point, &cur_gen_pt);
        base_point = CirclePoint {
            x: Simd::select(context, bit, &base_point.x, &point_if_bit.x),
            y: Simd::select(context, bit, &base_point.y, &point_if_bit.y),
        };
    }
    base_point
}
