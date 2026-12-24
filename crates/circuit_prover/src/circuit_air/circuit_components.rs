use circuit_verifier::circuit_claim::{
    CircuitInteractionClaim, CircuitInteractionElements, ClaimedSum,
};
use circuit_verifier::circuit_components::{ComponentId, PerComponent};
use circuit_verifier::relations::CommonLookupElements;
use stwo::core::air::Component;
use stwo::prover::ComponentProver;
use stwo::prover::backend::simd::SimdBackend;
use stwo_constraint_framework::TraceLocationAllocator;
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;

use crate::circuit_air::components::{
    blake_g_gate, eq, m_31_to_u_32, qm_31_ops, range_check_16, triple_xor, verify_bitwise_xor_4,
    verify_bitwise_xor_7, verify_bitwise_xor_8, verify_bitwise_xor_9, verify_bitwise_xor_12,
};

/// Builds the prover of component `id`, allocating its committed columns from `tsp`. `log_size`
/// is ignored by the components of fixed size (see [`ComponentId::fixed_log_size`]).
pub fn component_prover(
    id: ComponentId,
    tsp: &mut TraceLocationAllocator,
    log_size: u32,
    claimed_sum: ClaimedSum,
    lookup_elements: &CommonLookupElements,
) -> Box<dyn ComponentProver<SimdBackend>> {
    let common_lookup_elements = lookup_elements.clone();
    match id {
        ComponentId::Eq => Box::new(eq::Component::new(
            tsp,
            eq::Eval { log_size, common_lookup_elements },
            claimed_sum,
        )),
        ComponentId::Qm31Ops => Box::new(qm_31_ops::Component::new(
            tsp,
            qm_31_ops::Eval { claim: qm_31_ops::Claim { log_size }, common_lookup_elements },
            claimed_sum,
        )),
        ComponentId::TripleXor => Box::new(triple_xor::Component::new(
            tsp,
            triple_xor::Eval { claim: triple_xor::Claim { log_size }, common_lookup_elements },
            claimed_sum,
        )),
        ComponentId::M31ToU32 => Box::new(m_31_to_u_32::Component::new(
            tsp,
            m_31_to_u_32::Eval { claim: m_31_to_u_32::Claim { log_size }, common_lookup_elements },
            claimed_sum,
        )),
        ComponentId::BlakeGGate => Box::new(blake_g_gate::Component::new(
            tsp,
            blake_g_gate::Eval { claim: blake_g_gate::Claim { log_size }, common_lookup_elements },
            claimed_sum,
        )),
        ComponentId::VerifyBitwiseXor8 => Box::new(verify_bitwise_xor_8::Component::new(
            tsp,
            verify_bitwise_xor_8::Eval {
                claim: verify_bitwise_xor_8::Claim {},
                common_lookup_elements,
            },
            claimed_sum,
        )),
        ComponentId::VerifyBitwiseXor12 => Box::new(verify_bitwise_xor_12::Component::new(
            tsp,
            verify_bitwise_xor_12::Eval {
                claim: verify_bitwise_xor_12::Claim {},
                common_lookup_elements,
            },
            claimed_sum,
        )),
        ComponentId::VerifyBitwiseXor4 => Box::new(verify_bitwise_xor_4::Component::new(
            tsp,
            verify_bitwise_xor_4::Eval {
                claim: verify_bitwise_xor_4::Claim {},
                common_lookup_elements,
            },
            claimed_sum,
        )),
        ComponentId::VerifyBitwiseXor7 => Box::new(verify_bitwise_xor_7::Component::new(
            tsp,
            verify_bitwise_xor_7::Eval {
                claim: verify_bitwise_xor_7::Claim {},
                common_lookup_elements,
            },
            claimed_sum,
        )),
        ComponentId::VerifyBitwiseXor9 => Box::new(verify_bitwise_xor_9::Component::new(
            tsp,
            verify_bitwise_xor_9::Eval {
                claim: verify_bitwise_xor_9::Claim {},
                common_lookup_elements,
            },
            claimed_sum,
        )),
        ComponentId::RangeCheck16 => Box::new(range_check_16::Component::new(
            tsp,
            range_check_16::Eval { claim: range_check_16::Claim {}, common_lookup_elements },
            claimed_sum,
        )),
    }
}

pub struct CircuitComponents {
    /// The component provers, in `ComponentId` order.
    components: Vec<Box<dyn ComponentProver<SimdBackend>>>,
}
impl CircuitComponents {
    pub fn new(
        interaction_elements: &CircuitInteractionElements,
        interaction_claim: &CircuitInteractionClaim,
        component_log_sizes: &PerComponent<u32>,
        // Describes the structure of the preprocessed trace. Sensitive to order.
        preprocessed_column_ids: &[PreProcessedColumnId],
    ) -> Self {
        let tree_span_provider =
            &mut TraceLocationAllocator::new_with_preprocessed_columns(preprocessed_column_ids);

        let lookup_elements = &interaction_elements.common_lookup_elements;
        let log_sizes = component_log_sizes.into_array();
        let claimed_sums = interaction_claim.claimed_sums.into_array();

        // The `TraceLocationAllocator` assigns each component its committed columns in
        // construction order, so the components are constructed in `ComponentId` order.
        let components = ComponentId::ALL
            .into_iter()
            .map(|id| {
                component_prover(
                    id,
                    tree_span_provider,
                    log_sizes[id.idx()],
                    claimed_sums[id.idx()],
                    lookup_elements,
                )
            })
            .collect();

        Self { components }
    }

    pub fn component_provers(&self) -> Vec<&dyn ComponentProver<SimdBackend>> {
        self.components.iter().map(|c| c.as_ref()).collect()
    }

    pub fn components(&self) -> Vec<&dyn Component> {
        self.components.iter().map(|c| c.as_ref() as &dyn Component).collect()
    }
}
