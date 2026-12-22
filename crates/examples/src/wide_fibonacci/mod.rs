use itertools::Itertools;
use stwo::core::ColumnVec;
use stwo::core::fields::FieldExpOps;
use stwo::core::fields::m31::BaseField;
use stwo::core::poly::circle::CanonicCoset;
use stwo::prover::backend::simd::SimdBackend;
use stwo::prover::backend::simd::m31::PackedBaseField;
use stwo::prover::backend::{Backend, Col, Column};
use stwo::prover::poly::BitReversedOrder;
use stwo::prover::poly::circle::CircleEvaluation;
use stwo_constraint_framework::{EvalAtRow, FrameworkComponent, FrameworkEval};

pub type WideFibonacciComponent<const N: usize> = FrameworkComponent<WideFibonacciEval<N>>;

mod fib_with_preprocessed;

pub struct FibInput {
    pub a: BaseField,
    pub b: BaseField,
}

pub struct FibInputSimd {
    a: PackedBaseField,
    b: PackedBaseField,
}

pub fn generate_trace<const N: usize, B: Backend>(
    inputs: &[FibInput],
) -> ColumnVec<CircleEvaluation<B, BaseField, BitReversedOrder>> {
    assert!(inputs.len().is_power_of_two());
    let log_size = inputs.len().ilog2();
    let mut trace = (0..N).map(|_| Col::<B, BaseField>::zeros(1 << log_size)).collect_vec();
    for (vec_index, input) in inputs.iter().enumerate() {
        let mut a = input.a;
        let mut b = input.b;
        trace[0].set(vec_index, a);
        trace[1].set(vec_index, b);
        trace.iter_mut().skip(2).for_each(|col| {
            (a, b) = (b, a.square() + b.square());
            col.set(vec_index, b);
        });
    }
    let domain = CanonicCoset::new(log_size).circle_domain();
    trace
        .into_iter()
        .map(|eval| CircleEvaluation::<B, _, BitReversedOrder>::new(domain, eval))
        .collect_vec()
}

/// Same as [`generate_trace`] but optimized for simd.
pub fn generate_trace_simd<const N: usize>(
    log_size: u32,
    inputs: &[FibInputSimd],
) -> ColumnVec<CircleEvaluation<SimdBackend, BaseField, BitReversedOrder>> {
    let mut trace =
        (0..N).map(|_| Col::<SimdBackend, BaseField>::zeros(1 << log_size)).collect_vec();
    for (vec_index, input) in inputs.iter().enumerate() {
        let mut a = input.a;
        let mut b = input.b;
        trace[0].data[vec_index] = a;
        trace[1].data[vec_index] = b;
        trace.iter_mut().skip(2).for_each(|col| {
            (a, b) = (b, a.square() + b.square());
            col.data[vec_index] = b;
        });
    }
    let domain = CanonicCoset::new(log_size).circle_domain();
    trace
        .into_iter()
        .map(|eval| CircleEvaluation::<SimdBackend, _, BitReversedOrder>::new(domain, eval))
        .collect_vec()
}

/// A component that enforces the Fibonacci sequence.
/// Each row contains a separate Fibonacci sequence of length `N`.
#[derive(Clone)]
pub struct WideFibonacciEval<const N: usize> {
    pub log_n_rows: u32,
}
impl<const N: usize> FrameworkEval for WideFibonacciEval<N> {
    fn log_size(&self) -> u32 {
        self.log_n_rows
    }
    fn max_constraint_log_degree_bound(&self) -> u32 {
        self.log_n_rows + 1
    }
    fn evaluate<E: EvalAtRow>(&self, mut eval: E) -> E {
        let mut a = eval.next_trace_mask();
        let mut b = eval.next_trace_mask();
        for _ in 2..N {
            let c = eval.next_trace_mask();
            eval.add_constraint(c.clone() - (a.square() + b.square()));
            a = b;
            b = c;
        }
        eval
    }
}

#[cfg(test)]
mod tests {
    use itertools::Itertools;
    use num_traits::{One, Zero};
    use stwo::core::air::Component;
    use stwo::core::channel::Blake2sChannel;
    #[cfg(not(target_arch = "wasm32"))]
    use stwo::core::channel::Poseidon252Channel;
    use stwo::core::fields::m31::BaseField;
    use stwo::core::fields::qm31::SecureField;
    use stwo::core::fri::FriParams;
    use stwo::core::pcs::{CommitmentSchemeVerifier, PcsConfig, TreeVec};
    use stwo::core::poly::circle::CanonicCoset;
    use stwo::core::proof::StarkProof;
    use stwo::core::vcs_lifted::blake2_merkle::{Blake2sMerkleChannel, Blake2sMerkleHasher};
    #[cfg(not(target_arch = "wasm32"))]
    use stwo::core::vcs_lifted::poseidon252_merkle::Poseidon252MerkleChannel;
    use stwo::core::vcs_lifted::verifier::MerkleVerificationError;
    use stwo::core::verifier::{VerificationError, verify};
    use stwo::prover::backend::simd::SimdBackend;
    use stwo::prover::backend::{Column, CpuBackend};
    use stwo::prover::poly::circle::PolyOps;
    use stwo::prover::{CommitmentSchemeProver, prove};
    use stwo_constraint_framework::{
        AssertEvaluator, FrameworkEval, TraceLocationAllocator, assert_constraints_on_polys,
    };

    use super::WideFibonacciEval;
    use crate::wide_fibonacci::{FibInput, WideFibonacciComponent, generate_trace};

    const FIB_SEQUENCE_LENGTH: usize = 100;

    fn generate_test_inputs(log_n_instances: u32) -> Vec<FibInput> {
        (0..1 << log_n_instances)
            .map(|i| FibInput { a: BaseField::one(), b: BaseField::from_u32_unchecked(i as u32) })
            .collect_vec()
    }

    fn fibonacci_constraint_evaluator<const N: u32>(eval: AssertEvaluator<'_>) {
        WideFibonacciEval::<FIB_SEQUENCE_LENGTH> { log_n_rows: N }.evaluate(eval);
    }

    #[test]
    fn test_wide_fibonacci_constraints() {
        const LOG_N_INSTANCES: u32 = 6;
        let traces = TreeVec::new(vec![
            vec![],
            generate_trace::<FIB_SEQUENCE_LENGTH, SimdBackend>(&generate_test_inputs(
                LOG_N_INSTANCES,
            )),
        ]);
        let trace_polys =
            traces.map(|trace| trace.into_iter().map(|c| c.interpolate()).collect_vec());

        assert_constraints_on_polys(
            &trace_polys,
            CanonicCoset::new(LOG_N_INSTANCES),
            fibonacci_constraint_evaluator::<LOG_N_INSTANCES>,
            SecureField::zero(),
        );
    }

    #[test]
    #[should_panic]
    fn test_wide_fibonacci_constraints_fails() {
        const LOG_N_INSTANCES: u32 = 6;

        let mut trace = generate_trace::<FIB_SEQUENCE_LENGTH, SimdBackend>(&generate_test_inputs(
            LOG_N_INSTANCES,
        ));
        // Modify the trace such that a constraint fail.
        trace[17].values.set(2, BaseField::one());
        let traces = TreeVec::new(vec![vec![], trace]);
        let trace_polys =
            traces.map(|trace| trace.into_iter().map(|c| c.interpolate()).collect_vec());

        assert_constraints_on_polys(
            &trace_polys,
            CanonicCoset::new(LOG_N_INSTANCES),
            fibonacci_constraint_evaluator::<LOG_N_INSTANCES>,
            SecureField::zero(),
        );
    }

    #[test_log::test]
    fn test_wide_fib_prove_with_blake() {
        for log_n_instances in 4..=8 {
            let fri_params = FriParams::test_params();
            let config = PcsConfig {
                fri_params,
                trace_lifting_log_size: log_n_instances + fri_params.log_blowup_factor,
                // The preprocessed tree is empty, so it is not lifted.
                preprocessed_lifting_log_size: 0,
            };
            // Precompute twiddles.
            let twiddles = SimdBackend::precompute_twiddles(
                CanonicCoset::new(log_n_instances + 1 + config.fri_params.log_blowup_factor)
                    .circle_domain()
                    .half_coset,
            );

            // Setup protocol.
            let prover_channel = &mut Blake2sChannel::default();
            let mut commitment_scheme =
                CommitmentSchemeProver::<SimdBackend, Blake2sMerkleChannel>::new(config, &twiddles);

            // Preprocessed trace
            let mut tree_builder = commitment_scheme.tree_builder();
            tree_builder.extend_evals(vec![]);
            tree_builder.commit(prover_channel);

            // Trace.
            let trace =
                generate_trace::<FIB_SEQUENCE_LENGTH, _>(&generate_test_inputs(log_n_instances));
            let mut tree_builder = commitment_scheme.tree_builder();
            tree_builder.extend_evals(trace);
            tree_builder.commit(prover_channel);

            // Prove constraints.
            let component = WideFibonacciComponent::new(
                &mut TraceLocationAllocator::default(),
                WideFibonacciEval::<FIB_SEQUENCE_LENGTH> { log_n_rows: log_n_instances },
                SecureField::zero(),
            );

            let proof = prove::<SimdBackend, Blake2sMerkleChannel>(
                &[&component],
                prover_channel,
                commitment_scheme,
            )
            .unwrap();

            // Verify.
            let verifier_channel = &mut Blake2sChannel::default();
            let commitment_scheme =
                &mut CommitmentSchemeVerifier::<Blake2sMerkleChannel>::new(config);

            // Retrieve the expected column sizes in each commitment interaction, from the AIR.
            let sizes = component.trace_log_degree_bounds();
            commitment_scheme.commit(proof.commitments[0], &sizes[0], verifier_channel);
            commitment_scheme.commit(proof.commitments[1], &sizes[1], verifier_channel);
            verify(&[&component], verifier_channel, commitment_scheme, proof).unwrap();
        }
    }

    /// A bad OODS proof of work nonce must be rejected by the grind check (`ProofOfWork`): the
    /// nonce is verified before the OODS point is drawn.
    #[test]
    fn test_wide_fib_bad_oods_pow_nonce_rejected() {
        let log_n_instances = 6;
        let fri_params = FriParams::test_params();
        let config = PcsConfig {
            fri_params,
            trace_lifting_log_size: log_n_instances + fri_params.log_blowup_factor,
            // The preprocessed tree is empty, so it is not lifted.
            preprocessed_lifting_log_size: 0,
        };
        let twiddles = SimdBackend::precompute_twiddles(
            CanonicCoset::new(log_n_instances + 1 + config.fri_params.log_blowup_factor)
                .circle_domain()
                .half_coset,
        );

        let prover_channel = &mut Blake2sChannel::default();
        let mut commitment_scheme =
            CommitmentSchemeProver::<SimdBackend, Blake2sMerkleChannel>::new(config, &twiddles);

        let mut tree_builder = commitment_scheme.tree_builder();
        tree_builder.extend_evals(vec![]);
        tree_builder.commit(prover_channel);

        let trace =
            generate_trace::<FIB_SEQUENCE_LENGTH, _>(&generate_test_inputs(log_n_instances));
        let mut tree_builder = commitment_scheme.tree_builder();
        tree_builder.extend_evals(trace);
        tree_builder.commit(prover_channel);

        let component = WideFibonacciComponent::new(
            &mut TraceLocationAllocator::default(),
            WideFibonacciEval::<FIB_SEQUENCE_LENGTH> { log_n_rows: log_n_instances },
            SecureField::zero(),
        );

        let proof = prove::<SimdBackend, Blake2sMerkleChannel>(
            &[&component],
            prover_channel,
            commitment_scheme,
        )
        .unwrap();

        let sizes = component.trace_log_degree_bounds();
        let verify_with_oods_nonce = |nonce: u64| {
            let mut proof = proof.clone();
            proof.0.oods_proof_of_work = nonce;
            let channel = &mut Blake2sChannel::default();
            let scheme = &mut CommitmentSchemeVerifier::<Blake2sMerkleChannel>::new(config);
            scheme.commit(proof.commitments[0], &sizes[0], channel);
            scheme.commit(proof.commitments[1], &sizes[1], channel);
            verify(&[&component], channel, scheme, proof)
        };

        // A bad nonce is rejected by the proof of work check, before the OODS point is drawn.
        let valid_nonce = proof.oods_proof_of_work;
        assert!(matches!(
            verify_with_oods_nonce(valid_nonce ^ 1),
            Err(VerificationError::OodsProofOfWork)
        ));

        // The genuine nonce still verifies, so the rejection above is due to the nonce alone and
        // `verify_with_oods_nonce` leaves no channel state behind.
        verify_with_oods_nonce(valid_nonce).unwrap();
    }

    /// A proof whose decommitments or queried values have the wrong shape must be rejected with an
    /// error, not crash the verifier: those parts of the proof are prover-supplied.
    #[test]
    fn test_wide_fib_malformed_pcs_proof_rejected() {
        let log_n_instances = 6;
        let fri_params = FriParams::test_params();
        let config = PcsConfig {
            fri_params,
            trace_lifting_log_size: log_n_instances + fri_params.log_blowup_factor,
            // The preprocessed tree is empty, so it is not lifted.
            preprocessed_lifting_log_size: 0,
        };
        let twiddles = SimdBackend::precompute_twiddles(
            CanonicCoset::new(log_n_instances + 1 + config.fri_params.log_blowup_factor)
                .circle_domain()
                .half_coset,
        );

        let prover_channel = &mut Blake2sChannel::default();
        let mut commitment_scheme =
            CommitmentSchemeProver::<SimdBackend, Blake2sMerkleChannel>::new(config, &twiddles);

        let mut tree_builder = commitment_scheme.tree_builder();
        tree_builder.extend_evals(vec![]);
        tree_builder.commit(prover_channel);

        let trace =
            generate_trace::<FIB_SEQUENCE_LENGTH, _>(&generate_test_inputs(log_n_instances));
        let mut tree_builder = commitment_scheme.tree_builder();
        tree_builder.extend_evals(trace);
        tree_builder.commit(prover_channel);

        let component = WideFibonacciComponent::new(
            &mut TraceLocationAllocator::default(),
            WideFibonacciEval::<FIB_SEQUENCE_LENGTH> { log_n_rows: log_n_instances },
            SecureField::zero(),
        );

        let proof = prove::<SimdBackend, Blake2sMerkleChannel>(
            &[&component],
            prover_channel,
            commitment_scheme,
        )
        .unwrap();

        let sizes = component.trace_log_degree_bounds();
        let verify_tampered = |tamper: &dyn Fn(&mut StarkProof<Blake2sMerkleHasher>)| {
            let mut proof = proof.clone();
            tamper(&mut proof);
            let channel = &mut Blake2sChannel::default();
            let scheme = &mut CommitmentSchemeVerifier::<Blake2sMerkleChannel>::new(config);
            scheme.commit(proof.commitments[0], &sizes[0], channel);
            scheme.commit(proof.commitments[1], &sizes[1], channel);
            verify(&[&component], channel, scheme, proof)
        };

        // Untouched, the proof verifies.
        verify_tampered(&|_| {}).unwrap();

        // Wrong number of tree decommitments or trees of queried values: caught by the PCS
        // verifier's structure check.
        let structure_tampers: [&dyn Fn(&mut StarkProof<Blake2sMerkleHasher>); 4] = [
            &|p| _ = p.0.decommitments.0.pop(),
            &|p| p.0.decommitments.0.push(p.0.decommitments[0].clone()),
            &|p| _ = p.0.queried_values.0.pop(),
            &|p| p.0.queried_values.0.push(vec![]),
        ];
        for (i, tamper) in structure_tampers.into_iter().enumerate() {
            let result = verify_tampered(tamper);
            assert!(
                matches!(result, Err(VerificationError::InvalidStructure(_))),
                "tamper {i}: expected InvalidStructure, got {result:?}",
            );
        }

        // A queried column missing a value, or a missing queried column, in the trace tree: caught
        // by the Merkle verifier.
        let result = verify_tampered(&|p| _ = p.0.queried_values[1][0].pop());
        assert!(
            matches!(
                result,
                Err(VerificationError::Merkle(MerkleVerificationError::QueriedValuesCountMismatch))
            ),
            "expected QueriedValuesCountMismatch, got {result:?}",
        );
        let result = verify_tampered(&|p| _ = p.0.queried_values[1].pop());
        assert!(
            matches!(
                result,
                Err(VerificationError::Merkle(MerkleVerificationError::ColumnCountMismatch))
            ),
            "expected ColumnCountMismatch, got {result:?}",
        );
    }

    /// Tests the subdomain evaluation path (log_expansion > 0) by using log_blowup_factor = 2
    /// with constraint degree 1, so the committed domain is larger than the eval domain.
    #[test_log::test]
    fn test_wide_fib_prove_with_larger_blowup() {
        for log_n_instances in 4..=7 {
            let fri_params = FriParams::new(10, 0, 2, 3, 1, 6);
            let config = PcsConfig {
                fri_params,
                trace_lifting_log_size: log_n_instances + fri_params.log_blowup_factor,
                // The preprocessed tree is empty, so it is not lifted.
                preprocessed_lifting_log_size: 0,
            };
            // Precompute twiddles for the larger committed domain.
            let twiddles = SimdBackend::precompute_twiddles(
                CanonicCoset::new(log_n_instances + 1 + config.fri_params.log_blowup_factor)
                    .circle_domain()
                    .half_coset,
            );

            let prover_channel = &mut Blake2sChannel::default();
            let mut commitment_scheme =
                CommitmentSchemeProver::<SimdBackend, Blake2sMerkleChannel>::new(config, &twiddles);

            // Preprocessed trace.
            let mut tree_builder = commitment_scheme.tree_builder();
            tree_builder.extend_evals(vec![]);
            tree_builder.commit(prover_channel);

            // Trace.
            let trace =
                generate_trace::<FIB_SEQUENCE_LENGTH, _>(&generate_test_inputs(log_n_instances));
            let mut tree_builder = commitment_scheme.tree_builder();
            tree_builder.extend_evals(trace);
            tree_builder.commit(prover_channel);

            let component = WideFibonacciComponent::new(
                &mut TraceLocationAllocator::default(),
                WideFibonacciEval::<FIB_SEQUENCE_LENGTH> { log_n_rows: log_n_instances },
                SecureField::zero(),
            );

            let proof = prove::<SimdBackend, Blake2sMerkleChannel>(
                &[&component],
                prover_channel,
                commitment_scheme,
            )
            .unwrap();

            // Verify.
            let verifier_channel = &mut Blake2sChannel::default();
            let commitment_scheme =
                &mut CommitmentSchemeVerifier::<Blake2sMerkleChannel>::new(config);
            let sizes = component.trace_log_degree_bounds();
            commitment_scheme.commit(proof.commitments[0], &sizes[0], verifier_channel);
            commitment_scheme.commit(proof.commitments[1], &sizes[1], verifier_channel);
            verify(&[&component], verifier_channel, commitment_scheme, proof).unwrap();
        }
    }

    /// Same as [test_wide_fib_prove_with_blake] but with FRI fold step > 1.
    #[test]
    fn test_wide_fib_prove_with_blake_with_fri_jumps() {
        for log_n_instances in 4..=8 {
            // Test different steps.
            let fold_step = if (4..6).contains(&log_n_instances) { 2 } else { 3 };
            let fri_params = FriParams { fold_step, ..FriParams::test_params() };
            let config = PcsConfig {
                fri_params,
                trace_lifting_log_size: log_n_instances + fri_params.log_blowup_factor,
                // The preprocessed tree is empty, so it is not lifted.
                preprocessed_lifting_log_size: 0,
            };
            // Precompute twiddles.
            let twiddles = SimdBackend::precompute_twiddles(
                CanonicCoset::new(log_n_instances + 1 + config.fri_params.log_blowup_factor)
                    .circle_domain()
                    .half_coset,
            );

            // Setup protocol.
            let prover_channel = &mut Blake2sChannel::default();
            let mut commitment_scheme =
                CommitmentSchemeProver::<SimdBackend, Blake2sMerkleChannel>::new(config, &twiddles);

            // Preprocessed trace
            let mut tree_builder = commitment_scheme.tree_builder();
            tree_builder.extend_evals(vec![]);
            tree_builder.commit(prover_channel);

            // Trace.
            let trace =
                generate_trace::<FIB_SEQUENCE_LENGTH, _>(&generate_test_inputs(log_n_instances));
            let mut tree_builder = commitment_scheme.tree_builder();
            tree_builder.extend_evals(trace);
            tree_builder.commit(prover_channel);

            // Prove constraints.
            let component = WideFibonacciComponent::new(
                &mut TraceLocationAllocator::default(),
                WideFibonacciEval::<FIB_SEQUENCE_LENGTH> { log_n_rows: log_n_instances },
                SecureField::zero(),
            );

            let proof = prove::<SimdBackend, Blake2sMerkleChannel>(
                &[&component],
                prover_channel,
                commitment_scheme,
            )
            .unwrap();

            // Verify.
            let verifier_channel = &mut Blake2sChannel::default();
            let commitment_scheme =
                &mut CommitmentSchemeVerifier::<Blake2sMerkleChannel>::new(config);

            // Retrieve the expected column sizes in each commitment interaction, from the AIR.
            let sizes = component.trace_log_degree_bounds();
            commitment_scheme.commit(proof.commitments[0], &sizes[0], verifier_channel);
            commitment_scheme.commit(proof.commitments[1], &sizes[1], verifier_channel);
            verify(&[&component], verifier_channel, commitment_scheme, proof).unwrap();
        }
    }

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn test_wide_fib_prove_with_poseidon() {
        const LOG_N_INSTANCES: u32 = 6;
        let fri_params = FriParams::test_params();
        let config = PcsConfig {
            fri_params,
            trace_lifting_log_size: LOG_N_INSTANCES + fri_params.log_blowup_factor,
            // The preprocessed tree is empty, so it is not lifted.
            preprocessed_lifting_log_size: 0,
        };
        // Precompute twiddles.
        let twiddles = SimdBackend::precompute_twiddles(
            CanonicCoset::new(LOG_N_INSTANCES + 1 + config.fri_params.log_blowup_factor)
                .circle_domain()
                .half_coset,
        );

        // Setup protocol.
        let prover_channel = &mut Poseidon252Channel::default();
        let mut commitment_scheme =
            CommitmentSchemeProver::<SimdBackend, Poseidon252MerkleChannel>::new(config, &twiddles);

        // TODO(ilya): remove the following once preprocessed columns are not mandatory.
        // Preprocessed trace
        let mut tree_builder = commitment_scheme.tree_builder();
        tree_builder.extend_evals(vec![]);
        tree_builder.commit(prover_channel);

        // Trace.
        let trace =
            generate_trace::<FIB_SEQUENCE_LENGTH, _>(&generate_test_inputs(LOG_N_INSTANCES));
        let mut tree_builder = commitment_scheme.tree_builder();
        tree_builder.extend_evals(trace);
        tree_builder.commit(prover_channel);

        // Prove constraints.
        let component = WideFibonacciComponent::new(
            &mut TraceLocationAllocator::default(),
            WideFibonacciEval::<FIB_SEQUENCE_LENGTH> { log_n_rows: LOG_N_INSTANCES },
            SecureField::zero(),
        );
        let proof = prove::<SimdBackend, Poseidon252MerkleChannel>(
            &[&component],
            prover_channel,
            commitment_scheme,
        )
        .unwrap();

        // Verify.
        let verifier_channel = &mut Poseidon252Channel::default();
        let commitment_scheme =
            &mut CommitmentSchemeVerifier::<Poseidon252MerkleChannel>::new(proof.config);

        // Retrieve the expected column sizes in each commitment interaction, from the AIR.
        let sizes = component.trace_log_degree_bounds();
        commitment_scheme.commit(proof.commitments[0], &sizes[0], verifier_channel);
        commitment_scheme.commit(proof.commitments[1], &sizes[1], verifier_channel);
        verify(&[&component], verifier_channel, commitment_scheme, proof).unwrap();
    }

    #[test]
    fn test_e2e_lifted_fib_prove() {
        const LOG_SIZE_SHORT: u32 = 3;
        const LOG_SIZE_LONG: u32 = 9;

        const N_COLS_LONG_COMPONENT: usize = 4;
        const N_COLS_SHORT_COMPONENT: usize = 5;

        let fri_params = FriParams::test_params();
        let config = PcsConfig {
            fri_params,
            trace_lifting_log_size: LOG_SIZE_LONG + fri_params.log_blowup_factor,
            // The preprocessed tree is empty, so it is not lifted.
            preprocessed_lifting_log_size: 0,
        };
        // Precompute twiddles.
        let twiddles = CpuBackend::precompute_twiddles(
            CanonicCoset::new(LOG_SIZE_LONG + config.fri_params.log_blowup_factor)
                .circle_domain()
                .half_coset,
        );

        // Setup protocol.
        let prover_channel = &mut Blake2sChannel::default();
        let mut commitment_scheme =
            CommitmentSchemeProver::<CpuBackend, Blake2sMerkleChannel>::new(config, &twiddles);
        commitment_scheme.set_store_polynomials_coefficients();
        // Preprocessed trace
        let mut tree_builder = commitment_scheme.tree_builder();
        tree_builder.extend_evals(vec![]);
        tree_builder.commit(prover_channel);

        // Trace.
        let trace = [
            generate_trace::<N_COLS_LONG_COMPONENT, _>(&generate_test_inputs(LOG_SIZE_LONG)),
            generate_trace::<N_COLS_SHORT_COMPONENT, _>(&generate_test_inputs(LOG_SIZE_SHORT)),
        ]
        .concat();

        let mut tree_builder = commitment_scheme.tree_builder();
        tree_builder.extend_evals(trace);
        tree_builder.commit(prover_channel);

        // Generate components.
        let mut trace_alloc = TraceLocationAllocator::default();
        let component0 = WideFibonacciComponent::new(
            &mut trace_alloc,
            WideFibonacciEval::<N_COLS_LONG_COMPONENT> { log_n_rows: LOG_SIZE_LONG },
            SecureField::zero(),
        );
        let component1 = WideFibonacciComponent::new(
            &mut trace_alloc,
            WideFibonacciEval::<N_COLS_SHORT_COMPONENT> { log_n_rows: LOG_SIZE_SHORT },
            SecureField::zero(),
        );

        // Prove.
        let proof = prove::<CpuBackend, Blake2sMerkleChannel>(
            &[&component0, &component1],
            prover_channel,
            commitment_scheme,
        )
        .unwrap();

        // Verify.
        let verifier_channel = &mut Blake2sChannel::default();
        let commitment_scheme = &mut CommitmentSchemeVerifier::<Blake2sMerkleChannel>::new(config);

        let trace_sizes = [
            vec![LOG_SIZE_LONG; N_COLS_LONG_COMPONENT],
            vec![LOG_SIZE_SHORT; N_COLS_SHORT_COMPONENT],
        ]
        .concat();
        // Retrieve the expected column sizes in each commitment interaction, from the AIR.
        let sizes = TreeVec::new(vec![vec![], trace_sizes]);
        commitment_scheme.commit(proof.commitments[0], &sizes[0], verifier_channel);
        commitment_scheme.commit(proof.commitments[1], &sizes[1], verifier_channel);

        assert!(
            verify(&[&component0, &component1], verifier_channel, commitment_scheme, proof,)
                .is_ok()
        );
    }
}
