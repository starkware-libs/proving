use circuit_verifier::circuit_claim::{
    CircuitInteractionClaim, CircuitInteractionElements, ClaimedSum,
};
use circuit_verifier::circuit_components::ComponentId;
use circuit_verifier::component_log_sizes::ComponentLogSizes;
use circuit_verifier::relations::CommonLookupElements;
use itertools::zip_eq;
use stwo::core::air::Component;
use stwo::prover::ComponentProver;
use stwo::prover::backend::simd::SimdBackend;
use stwo_constraint_framework::TraceLocationAllocator;
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;

use crate::circuit_air::components::{
    blake_g_gate, eq, m_31_to_u_32, qm_31_ops, range_check_16, sha_256_rounds, sha_256_schedule,
    triple_xor, u_32_add, verify_bitwise_xor_4, verify_bitwise_xor_7, verify_bitwise_xor_8,
    verify_bitwise_xor_9, verify_bitwise_xor_12,
};

#[cfg(test)]
#[path = "circuit_components_test.rs"]
mod test;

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
    // A component's evaluator has one of three shapes: `eq` holds its log size, a component sized
    // by the circuit holds it in its claim, and a table component's claim is empty.
    macro_rules! prover {
        (eq) => {
            Box::new(eq::Component::new(
                tsp,
                eq::Eval { log_size, common_lookup_elements },
                claimed_sum,
            ))
        };
        (sized $component:ident) => {
            Box::new($component::Component::new(
                tsp,
                $component::Eval { claim: $component::Claim { log_size }, common_lookup_elements },
                claimed_sum,
            ))
        };
        (table $component:ident) => {
            Box::new($component::Component::new(
                tsp,
                $component::Eval { claim: $component::Claim {}, common_lookup_elements },
                claimed_sum,
            ))
        };
    }
    match id {
        ComponentId::Eq => prover!(eq),
        ComponentId::Qm31Ops => prover!(sized qm_31_ops),
        ComponentId::TripleXor => prover!(sized triple_xor),
        ComponentId::M31ToU32 => prover!(sized m_31_to_u_32),
        ComponentId::BlakeGGate => prover!(sized blake_g_gate),
        ComponentId::VerifyBitwiseXor8 => prover!(table verify_bitwise_xor_8),
        ComponentId::VerifyBitwiseXor12 => prover!(table verify_bitwise_xor_12),
        ComponentId::VerifyBitwiseXor4 => prover!(table verify_bitwise_xor_4),
        ComponentId::VerifyBitwiseXor7 => prover!(table verify_bitwise_xor_7),
        ComponentId::VerifyBitwiseXor9 => prover!(table verify_bitwise_xor_9),
        ComponentId::RangeCheck16 => prover!(table range_check_16),
        ComponentId::U32Add => prover!(sized u_32_add),
        ComponentId::Sha256Schedule => prover!(sized sha_256_schedule),
        ComponentId::Sha256Rounds => prover!(sized sha_256_rounds),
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
        component_log_sizes: &ComponentLogSizes,
        // Describes the structure of the preprocessed trace. Sensitive to order.
        preprocessed_column_ids: &[PreProcessedColumnId],
    ) -> Self {
        let tree_span_provider =
            &mut TraceLocationAllocator::new_with_preprocessed_columns(preprocessed_column_ids);

        let lookup_elements = &interaction_elements.common_lookup_elements;
        // The `TraceLocationAllocator` assigns each component its committed columns in
        // construction order, so the components are constructed in `ComponentId` order.
        let components = zip_eq(component_log_sizes.iter(), &interaction_claim.claimed_sums)
            .map(|((id, log_size), claimed_sum)| {
                component_prover(id, tree_span_provider, log_size, *claimed_sum, lookup_elements)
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
