use std::mem::MaybeUninit;
use std::sync::Arc;

use circuit_common::Qm31OpsTraceGenerator;
use circuit_common::preprocessed::PreProcessedTrace;
use circuit_verifier::circuit_claim::{
    CircuitClaim, CircuitInteractionClaim, CircuitInteractionElements,
};
use circuit_verifier::circuit_components::{ComponentId, N_COMPONENTS};
use circuit_verifier::component_log_sizes::ComponentLogSizes;
use circuits::context::OUTPUT_START;
use circuits::ivalue::IValue;
use itertools::zip_eq;
use rayon::scope;
use stwo::core::channel::MerkleChannel;
use stwo::core::fields::qm31::QM31;
use stwo::prover::TreeBuilder;
use stwo::prover::backend::BackendForChannel;
use stwo::prover::backend::simd::SimdBackend;
use stwo::prover::poly::circle::PolyOps;
use stwo::prover::poly::twiddles::TwiddleTree;

use crate::witness::components::{
    blake_g_gate, eq, m_31_to_u_32, qm_31_ops, range_check_16, sha256_rounds, sha256_schedule,
    triple_xor, u32_add, verify_bitwise_xor_4, verify_bitwise_xor_7, verify_bitwise_xor_8,
    verify_bitwise_xor_9, verify_bitwise_xor_12,
};

pub struct TraceGenerator {
    pub qm31_ops_trace_generator: Qm31OpsTraceGenerator,
}

/// Writes the trace of every component of the circuit's declared component set
/// `component_log_sizes` and commits it to `tree_builder`, in canonical order. Returns the claim
/// and the interaction claim generator.
///
/// Panics if the trace's size of a component sized by the circuit (`Eq`, `Qm31Ops`, `TripleXor`,
/// `M31ToU32`, `BlakeGGate`) differs from its declared log size. The table components are written
/// at their fixed sizes; their declared sizes are not compared here.
pub(crate) fn write_trace<MC: MerkleChannel>(
    context_values: &[QM31],
    preprocessed_trace: Arc<PreProcessedTrace>,
    tree_builder: &mut TreeBuilder<'_, '_, SimdBackend, MC>,
    trace_generator: &TraceGenerator,
    twiddles: &TwiddleTree<SimdBackend>,
    component_log_sizes: &ComponentLogSizes,
) -> (CircuitClaim, CircuitInteractionClaimGenerator)
where
    SimdBackend: BackendForChannel<MC>,
{
    let preprocessed_trace_ref = preprocessed_trace.as_ref();

    // Parent scope: eq/qm31_ops traces run as spawns alongside everything else. The slots of the
    // optional (SHA-256) components stay `None` when they are absent.
    let mut eq_result = MaybeUninit::uninit();
    let mut qm31_ops_result = MaybeUninit::uninit();
    let mut verify_bitwise_xor_8_state = MaybeUninit::uninit();
    let mut verify_bitwise_xor_12_state = MaybeUninit::uninit();
    let mut verify_bitwise_xor_4_state = MaybeUninit::uninit();
    let mut verify_bitwise_xor_7_state = MaybeUninit::uninit();
    let mut verify_bitwise_xor_9_state = MaybeUninit::uninit();
    let mut range_check_16_state = MaybeUninit::uninit();
    let mut verify_bitwise_xor_8_result = MaybeUninit::uninit();
    let mut verify_bitwise_xor_12_result = MaybeUninit::uninit();
    let mut verify_bitwise_xor_4_result = MaybeUninit::uninit();
    let mut verify_bitwise_xor_7_result = MaybeUninit::uninit();
    let mut verify_bitwise_xor_9_result = MaybeUninit::uninit();
    let mut range_check_16_result = MaybeUninit::uninit();
    let mut triple_xor_trace_data = MaybeUninit::uninit();
    let mut triple_xor_claim_icg = MaybeUninit::uninit();
    let mut triple_xor_polys_result = MaybeUninit::uninit();
    let mut blake_g_gate_trace_data = MaybeUninit::uninit();
    let mut blake_g_gate_claim_icg = MaybeUninit::uninit();
    let mut blake_g_gate_polys_result = MaybeUninit::uninit();
    let mut m_31_to_u_32_trace_data = MaybeUninit::uninit();
    let mut m_31_to_u_32_claim_icg = MaybeUninit::uninit();
    let mut m_31_to_u_32_polys_result = MaybeUninit::uninit();
    let mut u_32_add_trace_data = None;
    let mut u_32_add_claim_icg = None;
    let mut u_32_add_polys_result = None;
    let mut sha_256_schedule_trace_data = None;
    let mut sha_256_schedule_claim_icg = None;
    let mut sha_256_schedule_polys_result = None;
    let mut sha_256_rounds_trace_data = None;
    let mut sha_256_rounds_claim_icg = None;
    let mut sha_256_rounds_polys_result = None;
    scope(|s| {
        // Eq and qm31_ops traces run for the full duration of the parent scope.
        s.spawn(|_| {
            let (trace, log_size, lookup_data) = qm_31_ops::write_trace(
                context_values,
                preprocessed_trace_ref,
                &trace_generator.qm31_ops_trace_generator,
            );
            let polys = SimdBackend::interpolate_columns(trace.to_evals(), twiddles);
            qm31_ops_result.write((polys, log_size, lookup_data));
        });
        s.spawn(|_| {
            let (trace, log_size, lookup_data) =
                eq::write_trace(context_values, preprocessed_trace_ref);
            let polys = SimdBackend::interpolate_columns(trace.to_evals(), twiddles);
            eq_result.write((polys, log_size, lookup_data));
        });

        // Initialize claim generators in a subscope.
        scope(|s| {
            s.spawn(|_| {
                verify_bitwise_xor_8_state
                    .write(verify_bitwise_xor_8::ClaimGenerator::new(preprocessed_trace.clone()));
            });
            s.spawn(|_| {
                verify_bitwise_xor_12_state
                    .write(verify_bitwise_xor_12::ClaimGenerator::new(preprocessed_trace.clone()));
            });
            s.spawn(|_| {
                verify_bitwise_xor_4_state
                    .write(verify_bitwise_xor_4::ClaimGenerator::new(preprocessed_trace.clone()));
            });
            s.spawn(|_| {
                verify_bitwise_xor_7_state
                    .write(verify_bitwise_xor_7::ClaimGenerator::new(preprocessed_trace.clone()));
            });
            s.spawn(|_| {
                verify_bitwise_xor_9_state
                    .write(verify_bitwise_xor_9::ClaimGenerator::new(preprocessed_trace.clone()));
            });
            s.spawn(|_| {
                range_check_16_state
                    .write(range_check_16::ClaimGenerator::new(preprocessed_trace.clone()));
            });
        });

        // SAFETY: Claim generators were initialized by the subscope above.
        // Move xor/range-check states out of MaybeUninit into owned locals so we can
        // borrow them for blake_gate/blake_g/triple_xor_32, then move them into spawns.
        let verify_bitwise_xor_8_state = unsafe { verify_bitwise_xor_8_state.assume_init() };
        let verify_bitwise_xor_12_state = unsafe { verify_bitwise_xor_12_state.assume_init() };
        let verify_bitwise_xor_4_state = unsafe { verify_bitwise_xor_4_state.assume_init() };
        let verify_bitwise_xor_7_state = unsafe { verify_bitwise_xor_7_state.assume_init() };
        let verify_bitwise_xor_9_state = unsafe { verify_bitwise_xor_9_state.assume_init() };
        let range_check_16_state = unsafe { range_check_16_state.assume_init() };

        // Writes the trace of the optional component `$id` with its witness generator `$generator`
        // when the circuit has the component, into the slots `$trace` and `$claim_icg` (which stay
        // `None` otherwise).
        macro_rules! write_optional_trace {
            ($s:ident, $id:expr, $generator:ident, $trace:ident, $claim_icg:ident) => {
                if component_log_sizes.contains($id) {
                    $s.spawn(|_| {
                        let (trace, claim, icg) = $generator::write_trace(
                            context_values,
                            preprocessed_trace_ref,
                            &range_check_16_state,
                        );
                        $trace = Some(trace);
                        $claim_icg = Some((claim, icg));
                    });
                }
            };
        }
        // Interpolates the trace in the slot `$trace` of an optional component into the slot
        // `$polys`, when the component is present.
        macro_rules! interpolate_optional_trace {
            ($s:ident, $trace:ident, $polys:ident) => {
                if let Some(trace) = $trace.take() {
                    $s.spawn(|_| {
                        $polys = Some(SimdBackend::interpolate_columns(trace.to_evals(), twiddles));
                    });
                }
            };
        }

        // triple_xor gate, m31_to_u32, and blake_g_gate mutate
        // xor/range-check states through shared refs, so they must complete before those
        // states are consumed.
        scope(|s| {
            s.spawn(|_| {
                let (trace, claim, icg) = triple_xor::write_trace(
                    context_values,
                    preprocessed_trace_ref,
                    &verify_bitwise_xor_8_state,
                );
                triple_xor_trace_data.write(trace);
                triple_xor_claim_icg.write((claim, icg));
            });
            s.spawn(|_| {
                let (trace, claim, icg) = m_31_to_u_32::write_trace(
                    context_values,
                    preprocessed_trace_ref,
                    &range_check_16_state,
                );
                m_31_to_u_32_trace_data.write(trace);
                m_31_to_u_32_claim_icg.write((claim, icg));
            });
            s.spawn(|_| {
                let (trace, claim, icg) = blake_g_gate::write_trace(
                    context_values,
                    preprocessed_trace_ref,
                    &verify_bitwise_xor_8_state,
                    &verify_bitwise_xor_12_state,
                    &verify_bitwise_xor_4_state,
                    &verify_bitwise_xor_9_state,
                    &verify_bitwise_xor_7_state,
                );
                blake_g_gate_trace_data.write(trace);
                blake_g_gate_claim_icg.write((claim, icg));
            });
            write_optional_trace!(
                s,
                ComponentId::U32Add,
                u32_add,
                u_32_add_trace_data,
                u_32_add_claim_icg
            );
            write_optional_trace!(
                s,
                ComponentId::Sha256Schedule,
                sha256_schedule,
                sha_256_schedule_trace_data,
                sha_256_schedule_claim_icg
            );
            write_optional_trace!(
                s,
                ComponentId::Sha256Rounds,
                sha256_rounds,
                sha_256_rounds_trace_data,
                sha_256_rounds_claim_icg
            );
        });

        // SAFETY: The subscope above guarantees triple_xor, m_31_to_u_32, blake_g_gate and the
        // SHA-256 components have finished mutating xor/range-check states. Interpolations and
        // xor/range-check write_trace calls can now run in parallel.
        s.spawn(|_| {
            let trace = unsafe { triple_xor_trace_data.assume_init() };
            triple_xor_polys_result
                .write(SimdBackend::interpolate_columns(trace.to_evals(), twiddles));
        });
        s.spawn(|_| {
            let trace = unsafe { m_31_to_u_32_trace_data.assume_init() };
            m_31_to_u_32_polys_result
                .write(SimdBackend::interpolate_columns(trace.to_evals(), twiddles));
        });
        s.spawn(|_| {
            let trace = unsafe { blake_g_gate_trace_data.assume_init() };
            blake_g_gate_polys_result
                .write(SimdBackend::interpolate_columns(trace.to_evals(), twiddles));
        });
        interpolate_optional_trace!(s, u_32_add_trace_data, u_32_add_polys_result);
        interpolate_optional_trace!(s, sha_256_schedule_trace_data, sha_256_schedule_polys_result);
        interpolate_optional_trace!(s, sha_256_rounds_trace_data, sha_256_rounds_polys_result);
        s.spawn(|_| {
            let (trace, _claim, interaction_claim_gen) = verify_bitwise_xor_8_state.write_trace();
            let polys = SimdBackend::interpolate_columns(trace.to_evals(), twiddles);
            verify_bitwise_xor_8_result.write((polys, interaction_claim_gen));
        });
        s.spawn(|_| {
            let (trace, _claim, interaction_claim_gen) = verify_bitwise_xor_12_state.write_trace();
            // verify_bitwise_xor_12 returns Vec<CircleEvaluation> directly, not ComponentTrace.
            let polys = SimdBackend::interpolate_columns(trace, twiddles);
            verify_bitwise_xor_12_result.write((polys, interaction_claim_gen));
        });
        s.spawn(|_| {
            let (trace, _claim, interaction_claim_gen) = verify_bitwise_xor_4_state.write_trace();
            let polys = SimdBackend::interpolate_columns(trace.to_evals(), twiddles);
            verify_bitwise_xor_4_result.write((polys, interaction_claim_gen));
        });
        s.spawn(|_| {
            let (trace, _claim, interaction_claim_gen) = verify_bitwise_xor_7_state.write_trace();
            let polys = SimdBackend::interpolate_columns(trace.to_evals(), twiddles);
            verify_bitwise_xor_7_result.write((polys, interaction_claim_gen));
        });
        s.spawn(|_| {
            let (trace, _claim, interaction_claim_gen) = verify_bitwise_xor_9_state.write_trace();
            let polys = SimdBackend::interpolate_columns(trace.to_evals(), twiddles);
            verify_bitwise_xor_9_result.write((polys, interaction_claim_gen));
        });
        s.spawn(|_| {
            let (trace, _claim, interaction_claim_gen) = range_check_16_state.write_trace();
            let polys = SimdBackend::interpolate_columns(trace.to_evals(), twiddles);
            range_check_16_result.write((polys, interaction_claim_gen));
        });
    });

    // SAFETY: All MaybeUninit values were initialized by the scope above.
    let (
        (eq_polys, eq_log_size, eq_lookup_data),
        (qm31_ops_polys, qm31_ops_log_size, qm31_ops_lookup_data),
        triple_xor_polys,
        (triple_xor_claim, triple_xor_interaction_claim_gen),
        m_31_to_u_32_polys,
        (m_31_to_u_32_claim, m_31_to_u_32_interaction_claim_gen),
        blake_g_gate_polys,
        (blake_g_gate_claim, blake_g_gate_interaction_claim_gen),
        (verify_bitwise_xor_8_polys, verify_bitwise_xor_8_interaction_claim_gen),
        (verify_bitwise_xor_12_polys, verify_bitwise_xor_12_interaction_claim_gen),
        (verify_bitwise_xor_4_polys, verify_bitwise_xor_4_interaction_claim_gen),
        (verify_bitwise_xor_7_polys, verify_bitwise_xor_7_interaction_claim_gen),
        (verify_bitwise_xor_9_polys, verify_bitwise_xor_9_interaction_claim_gen),
        (range_check_16_polys, range_check_16_interaction_claim_gen),
    ) = unsafe {
        (
            eq_result.assume_init(),
            qm31_ops_result.assume_init(),
            triple_xor_polys_result.assume_init(),
            triple_xor_claim_icg.assume_init(),
            m_31_to_u_32_polys_result.assume_init(),
            m_31_to_u_32_claim_icg.assume_init(),
            blake_g_gate_polys_result.assume_init(),
            blake_g_gate_claim_icg.assume_init(),
            verify_bitwise_xor_8_result.assume_init(),
            verify_bitwise_xor_12_result.assume_init(),
            verify_bitwise_xor_4_result.assume_init(),
            verify_bitwise_xor_7_result.assume_init(),
            verify_bitwise_xor_9_result.assume_init(),
            range_check_16_result.assume_init(),
        )
    };

    let (u_32_add_claim, u_32_add_interaction_claim_gen) = u_32_add_claim_icg.unzip();
    let (sha_256_schedule_claim, sha_256_schedule_interaction_claim_gen) =
        sha_256_schedule_claim_icg.unzip();
    let (sha_256_rounds_claim, sha_256_rounds_interaction_claim_gen) =
        sha_256_rounds_claim_icg.unzip();

    // The components sized by the circuit have the declared sizes, and an absent optional component
    // has no trace. The table components have the fixed sizes of their generated provers, which
    // equal `ComponentId::fixed_log_size` (checked by the circuit components' tests).
    for (id, log_size) in [
        (ComponentId::Eq, Some(eq_log_size)),
        (ComponentId::Qm31Ops, Some(qm31_ops_log_size)),
        (ComponentId::TripleXor, Some(triple_xor_claim.log_size)),
        (ComponentId::M31ToU32, Some(m_31_to_u_32_claim.log_size)),
        (ComponentId::BlakeGGate, Some(blake_g_gate_claim.log_size)),
        (ComponentId::U32Add, u_32_add_claim.map(|claim| claim.log_size)),
        (ComponentId::Sha256Schedule, sha_256_schedule_claim.map(|claim| claim.log_size)),
        (ComponentId::Sha256Rounds, sha_256_rounds_claim.map(|claim| claim.log_size)),
    ] {
        assert_eq!(
            log_size,
            component_log_sizes.get(id),
            "the trace's log size of component {} differs from the circuit's config",
            id.name()
        );
    }

    let component_trace_polys = [
        eq_polys,
        qm31_ops_polys,
        triple_xor_polys,
        m_31_to_u_32_polys,
        blake_g_gate_polys,
        verify_bitwise_xor_8_polys,
        verify_bitwise_xor_12_polys,
        verify_bitwise_xor_4_polys,
        verify_bitwise_xor_7_polys,
        verify_bitwise_xor_9_polys,
        range_check_16_polys,
    ];
    for polys in component_trace_polys {
        tree_builder.extend_polys(polys);
    }
    // The present optional components' columns, in canonical order.
    for polys in [u_32_add_polys_result, sha_256_schedule_polys_result, sha_256_rounds_polys_result]
        .into_iter()
        .flatten()
    {
        tree_builder.extend_polys(polys);
    }

    let output_digest = std::array::from_fn(|i| context_values[OUTPUT_START + i].unpack_u32());

    (
        CircuitClaim { output_digest },
        CircuitInteractionClaimGenerator {
            eq_lookup_data,
            qm31_ops_lookup_data,
            triple_xor: triple_xor_interaction_claim_gen,
            m_31_to_u_32: m_31_to_u_32_interaction_claim_gen,
            blake_g_gate: blake_g_gate_interaction_claim_gen,
            verify_bitwise_xor_8: verify_bitwise_xor_8_interaction_claim_gen,
            verify_bitwise_xor_12: verify_bitwise_xor_12_interaction_claim_gen,
            verify_bitwise_xor_4: verify_bitwise_xor_4_interaction_claim_gen,
            verify_bitwise_xor_7: verify_bitwise_xor_7_interaction_claim_gen,
            verify_bitwise_xor_9: verify_bitwise_xor_9_interaction_claim_gen,
            range_check_16: range_check_16_interaction_claim_gen,
            u_32_add: u_32_add_interaction_claim_gen,
            sha_256_schedule: sha_256_schedule_interaction_claim_gen,
            sha_256_rounds: sha_256_rounds_interaction_claim_gen,
        },
    )
}

pub struct CircuitInteractionClaimGenerator {
    pub eq_lookup_data: eq::LookupData,
    pub qm31_ops_lookup_data: qm_31_ops::LookupData,
    pub triple_xor: triple_xor::InteractionClaimGenerator,
    pub m_31_to_u_32: m_31_to_u_32::InteractionClaimGenerator,
    pub blake_g_gate: blake_g_gate::InteractionClaimGenerator,
    pub verify_bitwise_xor_8: verify_bitwise_xor_8::InteractionClaimGenerator,
    pub verify_bitwise_xor_12: verify_bitwise_xor_12::InteractionClaimGenerator,
    pub verify_bitwise_xor_4: verify_bitwise_xor_4::InteractionClaimGenerator,
    pub verify_bitwise_xor_7: verify_bitwise_xor_7::InteractionClaimGenerator,
    pub verify_bitwise_xor_9: verify_bitwise_xor_9::InteractionClaimGenerator,
    pub range_check_16: range_check_16::InteractionClaimGenerator,
    /// `None` when the component is absent.
    pub u_32_add: Option<u32_add::InteractionClaimGenerator>,
    /// `None` when the component is absent.
    pub sha_256_schedule: Option<sha256_schedule::InteractionClaimGenerator>,
    /// `None` when the component is absent.
    pub sha_256_rounds: Option<sha256_rounds::InteractionClaimGenerator>,
}

pub fn write_interaction_trace<MC: MerkleChannel>(
    component_log_sizes: &ComponentLogSizes,
    circuit_interaction_claim_generator: CircuitInteractionClaimGenerator,
    tree_builder: &mut TreeBuilder<'_, '_, SimdBackend, MC>,
    interaction_elements: &CircuitInteractionElements,
    twiddles: &TwiddleTree<SimdBackend>,
) -> CircuitInteractionClaim
where
    SimdBackend: BackendForChannel<MC>,
{
    // Extract log sizes before parallel section.
    let eq_log_size = component_log_sizes.get(ComponentId::Eq).expect("eq is mandatory");
    let qm31_ops_log_size =
        component_log_sizes.get(ComponentId::Qm31Ops).expect("qm_31_ops is mandatory");

    // Write all interaction traces in parallel, including interpolation. Each spawned task writes
    // its component's interpolated columns and claimed sum into its own slot of `results`, which
    // are in canonical order. Destructuring `circuit_interaction_claim_generator` below forces
    // every task to run, so every slot of a present component is filled.
    let mut results: [Option<_>; N_COMPONENTS] = std::array::from_fn(|_| None);
    let [
        eq_result,
        qm_31_ops_result,
        triple_xor_result,
        m_31_to_u_32_result,
        blake_g_gate_result,
        verify_bitwise_xor_8_result,
        verify_bitwise_xor_12_result,
        verify_bitwise_xor_4_result,
        verify_bitwise_xor_7_result,
        verify_bitwise_xor_9_result,
        range_check_16_result,
        u_32_add_result,
        sha_256_schedule_result,
        sha_256_rounds_result,
    ] = results.each_mut();
    scope(|s| {
        let CircuitInteractionClaimGenerator {
            eq_lookup_data,
            qm31_ops_lookup_data,
            triple_xor,
            m_31_to_u_32,
            blake_g_gate,
            verify_bitwise_xor_8,
            verify_bitwise_xor_12,
            verify_bitwise_xor_4,
            verify_bitwise_xor_7,
            verify_bitwise_xor_9,
            range_check_16,
            u_32_add,
            sha_256_schedule,
            sha_256_rounds,
        } = circuit_interaction_claim_generator;

        s.spawn(|_| {
            let (trace, claimed_sum) = eq::write_interaction_trace(
                eq_log_size,
                eq_lookup_data,
                &interaction_elements.common_lookup_elements,
            );
            *eq_result = Some((SimdBackend::interpolate_columns(trace, twiddles), claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claimed_sum) = qm_31_ops::write_interaction_trace(
                qm31_ops_log_size,
                qm31_ops_lookup_data,
                &interaction_elements.common_lookup_elements,
            );
            *qm_31_ops_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) =
                triple_xor.write_interaction_trace(&interaction_elements.common_lookup_elements);
            *triple_xor_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) =
                m_31_to_u_32.write_interaction_trace(&interaction_elements.common_lookup_elements);
            *m_31_to_u_32_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) =
                blake_g_gate.write_interaction_trace(&interaction_elements.common_lookup_elements);
            *blake_g_gate_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) = verify_bitwise_xor_8
                .write_interaction_trace(&interaction_elements.common_lookup_elements);
            *verify_bitwise_xor_8_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) = verify_bitwise_xor_12
                .write_interaction_trace(&interaction_elements.common_lookup_elements);
            *verify_bitwise_xor_12_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) = verify_bitwise_xor_4
                .write_interaction_trace(&interaction_elements.common_lookup_elements);
            *verify_bitwise_xor_4_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) = verify_bitwise_xor_7
                .write_interaction_trace(&interaction_elements.common_lookup_elements);
            *verify_bitwise_xor_7_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) = verify_bitwise_xor_9
                .write_interaction_trace(&interaction_elements.common_lookup_elements);
            *verify_bitwise_xor_9_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        s.spawn(|_| {
            let (trace, claim) = range_check_16
                .write_interaction_trace(&interaction_elements.common_lookup_elements);
            *range_check_16_result =
                Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
        });
        if let Some(u_32_add) = u_32_add {
            s.spawn(|_| {
                let (trace, claim) =
                    u_32_add.write_interaction_trace(&interaction_elements.common_lookup_elements);
                *u_32_add_result =
                    Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
            });
        }
        if let Some(sha_256_schedule) = sha_256_schedule {
            s.spawn(|_| {
                let (trace, claim) = sha_256_schedule
                    .write_interaction_trace(&interaction_elements.common_lookup_elements);
                *sha_256_schedule_result =
                    Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
            });
        }
        if let Some(sha_256_rounds) = sha_256_rounds {
            s.spawn(|_| {
                let (trace, claim) = sha_256_rounds
                    .write_interaction_trace(&interaction_elements.common_lookup_elements);
                *sha_256_rounds_result =
                    Some((SimdBackend::interpolate_columns(trace, twiddles), claim.claimed_sum));
            });
        }
    });

    // Commit the interaction columns and collect the claimed sums, in canonical order.
    // An absent component's slot stays `None`.
    let mut claimed_sums = Vec::with_capacity(component_log_sizes.len());
    for (id, result) in zip_eq(ComponentId::ALL, results) {
        if !component_log_sizes.contains(id) {
            assert!(result.is_none(), "absent component {} has an interaction trace", id.name());
            continue;
        }
        let (polys, claimed_sum) = result.expect("every interaction trace is written");
        tree_builder.extend_polys(polys);
        claimed_sums.push(claimed_sum);
    }

    CircuitInteractionClaim { claimed_sums }
}
