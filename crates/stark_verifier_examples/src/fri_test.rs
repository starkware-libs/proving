use circuits::context::TraceContext;
use circuits::extract_bits::extract_bits;
use circuits::ops::Guess;
use circuits::simd::Simd;
use circuits::test_utils::simd_from_u32s;
use circuits_stark_verifier::channel::pow_nonce_words;
use circuits_stark_verifier::fri::fri_decommit;
use circuits_stark_verifier::fri_proof::{FriCommitProof, FriProof, FriWitness};
use circuits_stark_verifier::merkle::{AuthPath, AuthPaths};
use circuits_stark_verifier::proof::ProofConfig;
use circuits_stark_verifier::select_queries::{Queries as CircuitQueries, select_queries};
use itertools::{chain, zip_eq};
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use rstest::rstest;
use stwo::core::channel::{Blake2sChannel, Channel, MerkleChannel};
use stwo::core::circle::Coset;
use stwo::core::fields::qm31::{QM31, SecureField};
use stwo::core::fri::{ExtendedFriProof, FriConfig, FriParams};
use stwo::core::poly::circle::CircleDomain;
use stwo::core::queries::Queries;
use stwo::core::vcs_lifted::blake2_merkle::{Blake2sMerkleChannel, Blake2sMerkleHasher};
use stwo::core::vcs_lifted::verifier::LOG_PACKED_LEAF_SIZE;
use stwo::prover::backend::CpuBackend;
use stwo::prover::backend::cpu::CpuCirclePoly;
use stwo::prover::fri::FriProver;
use stwo::prover::poly::BitReversedOrder;
use stwo::prover::poly::circle::{PolyOps, SecureEvaluation};

#[rstest]
<<<<<<< HEAD
#[case::fold_step_1(8, 2, 1, 7, 0)]
#[case::fold_step_2(8, 2, 2, 7, 0)]
#[case::fold_step_3(8, 2, 3, 7, 0)]
#[case::fold_step_4(8, 2, 4, 7, 0)]
#[case::fold_step_4_blowup_3(8, 3, 4, 7, 0)]
#[case::last_layer_1_fold_step_1(8, 2, 1, 7, 1)]
#[case::last_layer_1_fold_step_3(8, 2, 3, 7, 1)]
#[case::last_layer_2_fold_step_3(8, 2, 3, 7, 2)]
#[case::last_layer_3_fold_step_3(8, 2, 3, 7, 3)]
#[case::last_layer_3_fold_step_4(8, 2, 4, 7, 3)]
#[case::fold_directly_to_last_layer(8, 2, 4, 7, 4)]
||||||| e0035ffc8
#[case::fold_step_1(8, 2, 1, 7)]
#[case::fold_step_2(8, 2, 2, 7)]
#[case::fold_step_3(8, 2, 3, 7)]
#[case::fold_step_4(8, 2, 4, 7)]
#[case::fold_step_4_blowup_3(8, 3, 4, 7)]
=======
#[case::fold_step_1(8, 2, 1, 7, 0)]
#[case::fold_step_2(8, 2, 2, 7, 0)]
#[case::fold_step_3(8, 2, 3, 7, 0)]
#[case::fold_step_4(8, 2, 4, 7, 0)]
#[case::fold_step_4_blowup_3(8, 3, 4, 7, 0)]
#[case::grinding_some_rounds_fold_step_1(8, 2, 1, 7, 3)]
#[case::grinding_all_rounds_fold_step_2(8, 2, 2, 7, 8)]
#[case::grinding_some_rounds_fold_step_3(8, 2, 3, 7, 4)]
#[case::grinding_fold_directly_to_last_layer(4, 2, 4, 7, 6)]
>>>>>>> origin/sharp-8.0
fn test_fri_decommit_with_jumps(
    #[case] trace_log_size: u32,
    #[case] log_blowup_factor: u32,
    #[case] fold_step: u32,
    #[case] n_queries: usize,
<<<<<<< HEAD
    #[case] log_last_layer_degree_bound: u32,
||||||| e0035ffc8
=======
    #[case] fold_pow_bits: u32,
>>>>>>> origin/sharp-8.0
) {
    let log_evaluation_domain_size = trace_log_size + log_blowup_factor;
    let query_indices = generate_query_indices(n_queries, log_evaluation_domain_size);
<<<<<<< HEAD
    let fri_proof = create_fri_proof(
        trace_log_size,
        log_blowup_factor,
        fold_step,
        n_queries,
        log_last_layer_degree_bound,
        &query_indices,
    );
||||||| e0035ffc8
    let fri_proof =
        create_fri_proof(trace_log_size, log_blowup_factor, fold_step, n_queries, &query_indices);
=======
    let fri_proof = create_fri_proof(
        trace_log_size,
        log_blowup_factor,
        fold_step,
        n_queries,
        fold_pow_bits,
        &query_indices,
    );
>>>>>>> origin/sharp-8.0

    let mut context = TraceContext::default();
    // Make a dummy config.
    let config = ProofConfig {
        n_interaction_pow_bits: 0,
        n_preprocessed_columns: 0,
        n_trace_columns: 0,
        n_interaction_columns: 0,
        component_shapes: vec![],
        cumulative_sum_columns: vec![],
        fri: FriConfig {
<<<<<<< HEAD
            params: FriParams::new(
                0,
                log_last_layer_degree_bound,
                log_blowup_factor,
                n_queries,
                fold_step,
            ),
||||||| e0035ffc8
            params: FriParams::new(0, 0, log_blowup_factor, n_queries, fold_step),
=======
            params: FriParams::new(0, 0, log_blowup_factor, n_queries, fold_step, fold_pow_bits),
>>>>>>> origin/sharp-8.0
            trace_log_size,
        },
    };

    // Compute FRI input.
    let input = simd_from_u32s(&mut context, query_indices.iter().map(|x| *x as u32).collect());
    let bits = extract_bits(&mut context, &input, log_evaluation_domain_size);
    let points = select_queries(&mut context, &bits);
    let fri_input: Vec<_> = query_indices
        .iter()
        .map(|query| context.constant(fri_proof.aux.first_layer.all_values[0][query]))
        .collect();
    let unpacked_bits: Vec<Vec<_>> =
        bits.iter().map(|simd| Simd::unpack(&mut context, simd)).collect();
    let queries = CircuitQueries { bits, points };

    // Compute the circuit FriProof.
<<<<<<< HEAD
    let all_fold_steps =
        compute_all_fold_steps(trace_log_size - log_last_layer_degree_bound, fold_step);
||||||| e0035ffc8
    let all_fold_steps = compute_all_fold_steps(trace_log_size, fold_step);
=======
    let all_fold_steps = config.fri.fold_steps().unwrap();
>>>>>>> origin/sharp-8.0
    let witness = test_construct_fri_witness(&fri_proof, &all_fold_steps, &query_indices);
    let auth_paths =
        test_construct_fri_auth_paths(&fri_proof, &config, &query_indices, &all_fold_steps);
<<<<<<< HEAD
    let last_layer_coefficients = fri_proof.proof.last_layer_poly.to_vec();
||||||| e0035ffc8
    let last_layer_coefficients = fri_proof.proof.last_layer_poly.into_ordered_coefficients();
=======
    let last_layer_coefficients = fri_proof.proof.last_layer_poly.into_ordered_coefficients();

    fn qm31_from_u64(n: u64) -> QM31 {
        let low = (n & 0xFFFFFFFF) as u32;
        let high = (n >> 32) as u32;
        QM31::from_u32_unchecked(low, high, 0, 0)
    }
>>>>>>> origin/sharp-8.0
    let circuit_fri_proof = FriProof {
        commit: FriCommitProof {
            layer_commitments: chain!(
                [fri_proof.proof.first_layer.commitment.into()],
                fri_proof.proof.inner_layers.iter().map(|layer| layer.commitment.into()),
            )
            .collect(),
            fold_pow_nonces: fri_proof
                .proof
                .fold_proofs_of_work
                .iter()
                .map(|&nonce| qm31_from_u64(nonce))
                .collect(),
            last_layer_coefs: last_layer_coefficients.clone(),
        },
        pow_nonce: pow_nonce_words(0),
        auth_paths,
        witness,
    };
    let circuit_fri_proof = circuit_fri_proof.guess(&mut context);

    // Compute the folding alphas by replaying the commit phase, including the proof of work nonce
    // of each round that grinds.
    let rounds_pow_bits = config.fri.fold_rounds_pow_bits();
    assert_eq!(fri_proof.proof.fold_proofs_of_work.len(), config.fri.n_fold_pow_nonces());
    let mut fold_pow_nonces = fri_proof.proof.fold_proofs_of_work.iter();
    let mut channel = Blake2sChannel::default();
    let proof_layer_commitments = chain!(
        [fri_proof.proof.first_layer.commitment],
        fri_proof.proof.inner_layers.iter().map(|layer| layer.commitment),
    );
<<<<<<< HEAD
    let alpha_values: Vec<_> = proof_layer_commitments
        .map(|commitment| {
            Blake2sMerkleChannel::mix_hash(&mut channel, commitment);
||||||| e0035ffc8
    let alpha_values: Vec<_> = proof_layer_commitments
        .map(|commitment| {
            Blake2sMerkleChannel::mix_root(&mut channel, commitment);
=======
    let alpha_values: Vec<_> = zip_eq(proof_layer_commitments, rounds_pow_bits)
        .map(|(commitment, pow_bits)| {
            Blake2sMerkleChannel::mix_root(&mut channel, commitment);
            if pow_bits != 0 {
                let nonce = *fold_pow_nonces.next().unwrap();
                assert!(channel.verify_pow_nonce(pow_bits, nonce));
                channel.mix_u64(nonce);
            }
>>>>>>> origin/sharp-8.0
            channel.draw_secure_felt()
        })
        .collect();
    assert!(fold_pow_nonces.next().is_none());
    channel.mix_felts(&last_layer_coefficients);
    let alphas: Vec<_> = alpha_values.iter().map(|x| context.constant(*x)).collect();

    fri_decommit(
        &mut context,
        &circuit_fri_proof,
        &config.fri,
        fri_input,
        &unpacked_bits,
        queries,
        &alphas,
    );
    context.validate_circuit();
    println!("Stats: {:?}", context.stats);
}
/// Returns an evaluation of a random polynomial with degree `2^log_degree`.
///
/// The evaluation domain size is `2^(log_degree + log_blowup_factor)`.
/// Copied from [`stwo::core::fri::tests::polynomial_evaluation`].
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

fn create_fri_proof(
    trace_log_size: u32,
    log_blowup_factor: u32,
    fold_step: u32,
    n_queries: usize,
<<<<<<< HEAD
    log_last_layer_degree_bound: u32,
||||||| e0035ffc8
=======
    fold_pow_bits: u32,
>>>>>>> origin/sharp-8.0
    query_indices: &[usize],
) -> ExtendedFriProof<Blake2sMerkleHasher> {
<<<<<<< HEAD
    let config =
        FriParams::new(0, log_last_layer_degree_bound, log_blowup_factor, n_queries, fold_step);
||||||| e0035ffc8
    let config = FriParams::new(0, 0, log_blowup_factor, n_queries, fold_step);
=======
    let config = FriParams::new(0, 0, log_blowup_factor, n_queries, fold_step, fold_pow_bits);
>>>>>>> origin/sharp-8.0
    let column = polynomial_evaluation(trace_log_size, log_blowup_factor);
    let twiddles = CpuBackend::precompute_twiddles(column.domain.half_coset);
    let prover = FriProver::<CpuBackend, Blake2sMerkleChannel>::commit(
        &mut Blake2sChannel::default(),
        config,
        &column,
        &twiddles,
    );
    let queries = Queries::new(query_indices, trace_log_size + log_blowup_factor);
    prover.decommit_on_queries(&queries, 0)
}

fn generate_query_indices(n_queries: usize, log_evaluation_domain_size: u32) -> Vec<usize> {
    let domain_size = 1 << log_evaluation_domain_size;
    let step = domain_size / (n_queries + 1);
    (1..=n_queries).map(|i| i * step).collect()
}

/// Constructs the witnesses for the FRI decommitment phase with the values from the given proof
/// ([ExtendedFriProof]).
fn test_construct_fri_witness(
    proof: &ExtendedFriProof<Blake2sMerkleHasher>,
    all_fold_steps: &[u32],
    query_locations: &[usize],
) -> FriWitness<QM31> {
    let all_layers = [
        &[&proof.aux.first_layer][..],
        proof.aux.inner_layers.iter().collect::<Vec<_>>().as_slice(),
    ]
    .concat();
    let mut witness_per_query_per_tree = vec![vec![]; all_fold_steps.len()];
    for query in query_locations {
        let mut pos = *query;
        for (tree_idx, (layer, step)) in zip_eq(&all_layers, all_fold_steps).enumerate() {
            let start = (pos >> step) << step;
            let witness: Vec<_> =
                (start..start + (1 << step)).map(|i| layer.all_values[0][&i]).collect();
            witness_per_query_per_tree[tree_idx].push(witness);
            pos >>= step;
        }
    }
    FriWitness(witness_per_query_per_tree)
}

/// Constructs [AuthPaths] for the FRI trees with the values from the given proof
/// ([ExtendedFriProof]).
fn test_construct_fri_auth_paths(
    proof: &ExtendedFriProof<Blake2sMerkleHasher>,
    config: &ProofConfig,
    query_locations: &[usize],
    all_fold_steps: &[u32],
) -> AuthPaths<QM31> {
    let unsorted_query_locations = &query_locations;
    let layers = chain!([&proof.aux.first_layer], &proof.aux.inner_layers);
    let mut log_layer_size = config.log_evaluation_domain_size();
    let mut fold_sum = 0;
    let mut res = vec![];

    for (layer_proof, step) in zip_eq(layers, all_fold_steps) {
        let pack_leaves = log_layer_size >= LOG_PACKED_LEAF_SIZE && *step > 1;
        let pack_shift = if pack_leaves { LOG_PACKED_LEAF_SIZE } else { 0 };
        // The auth path covers the tree layers from `step` up to `log_layer_size`; packed leaves
        // shift the layer indices down by `pack_shift`.
        let first_layer: usize = (step - pack_shift).try_into().unwrap();
        let last_layer: usize = (log_layer_size - pack_shift).try_into().unwrap();
        res.push(
            unsorted_query_locations
                .iter()
                .map(|query| {
                    let mut pos = *query >> (fold_sum + step);
                    let mut auth_path: AuthPath<QM31> = AuthPath(vec![]);
                    for node_values in
                        &layer_proof.decommitment.all_node_values[first_layer..last_layer]
                    {
                        let hash = node_values[&(pos ^ 1)];
                        auth_path.0.push(hash.into());
                        pos >>= 1;
                    }
                    auth_path
                })
                .collect(),
        );
        log_layer_size -= step;
        fold_sum += step;
    }

    AuthPaths { data: res }
}
