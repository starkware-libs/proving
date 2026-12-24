use std::iter::repeat_n;

use circuits::context::{OUTPUT_START, U_VALUE, U_VAR_IDX};
use circuits::hash::{DIGEST_N_WORDS, HashValue};
use circuits::ivalue::NoValue;
use num_traits::Zero;
use stwo::core::channel::Channel;
use stwo::core::fields::FieldExpOps;
use stwo::core::fields::m31::M31;
use stwo::core::fields::qm31::QM31;
use stwo_constraint_framework::Relation;

use crate::component_log_sizes::ComponentLogSizes;
use crate::relations::{CommonLookupElements, GATE_RELATION_ID};

#[cfg(test)]
#[path = "circuit_claim_test.rs"]
mod test;

pub type ComponentLogSize = u32;
pub type ClaimedSum = QM31;

#[derive(Debug, PartialEq)]
pub struct CircuitClaim {
    /// The 256-bit digest the circuit outputs, one `u32` word per output wire (packed in a `QM31`
    /// as `(low_u16, high_u16, 0, 0)`).
    pub output_digest: [u32; DIGEST_N_WORDS],
}
impl CircuitClaim {
    pub fn mix_into(&self, channel: &mut impl Channel) {
        let Self { output_digest } = self;

        channel.mix_u32s(output_digest);
    }
}

/// Returns `[trace_log_sizes, interaction_log_sizes]` for `tree[1]` and `tree[2]`,
/// in `ComponentId` order. Each present component contributes its `log_size` repeated
/// by its number of trace and interaction columns respectively.
pub fn column_log_sizes_per_tree(component_log_sizes: &ComponentLogSizes) -> [Vec<u32>; 2] {
    let mut trace = Vec::new();
    let mut interaction = Vec::new();
    for (id, log_size) in component_log_sizes.iter() {
        let component = id.evaluator::<NoValue>();
        trace.extend(repeat_n(log_size, component.trace_columns()));
        interaction.extend(repeat_n(log_size, component.interaction_columns()));
    }
    [trace, interaction]
}

pub struct CircuitInteractionElements {
    pub common_lookup_elements: CommonLookupElements,
}
impl CircuitInteractionElements {
    pub fn draw(channel: &mut impl Channel) -> CircuitInteractionElements {
        CircuitInteractionElements { common_lookup_elements: CommonLookupElements::draw(channel) }
    }
}

#[derive(Debug, PartialEq)]
pub struct CircuitInteractionClaim {
    /// The claimed sum of each present component, parallel to the ids of the circuit's
    /// [`ComponentLogSizes`] (canonical order).
    pub claimed_sums: Vec<ClaimedSum>,
}
impl CircuitInteractionClaim {
    /// Mixes the claimed sums into the channel in their stored order. That order is `ComponentId`
    /// order, matching the order in which the verifier consumes them, only because of the
    /// `claimed_sums` invariant (parallel to the ids of the circuit's [`ComponentLogSizes`]);
    /// `mix_into` does not check it.
    pub fn mix_into(&self, channel: &mut impl Channel) {
        let Self { claimed_sums } = self;
        channel.mix_felts(claimed_sums);
    }
}

pub fn logup_sum(
    claim: &CircuitClaim,
    interaction_claim: &CircuitInteractionClaim,
    interaction_elements: &CircuitInteractionElements,
) -> QM31 {
    let CircuitInteractionClaim { claimed_sums } = interaction_claim;
    let component_sum: QM31 = claimed_sums.iter().sum();

    // Compute the public logup sum from output gates.
    let mut output_sum = QM31::zero();
    let gate_relation_id = GATE_RELATION_ID;
    let output_digest: HashValue<QM31> = claim.output_digest.into();
    for (i, word) in output_digest.into_iter().enumerate() {
        let value = *word.raw();
        let values = [
            gate_relation_id,
            M31::from((OUTPUT_START + i) as u32),
            value.0.0,
            value.0.1,
            value.1.0,
            value.1.1,
        ];
        let denom: QM31 = interaction_elements.common_lookup_elements.combine(&values);
        output_sum += denom.inverse();
    }
    let u_lookup_term = [
        gate_relation_id,
        M31::from(U_VAR_IDX),
        U_VALUE.0.0,
        U_VALUE.0.1,
        U_VALUE.1.0,
        U_VALUE.1.1,
    ];
    let denom: QM31 = interaction_elements.common_lookup_elements.combine(&u_lookup_term);
    output_sum += denom.inverse();

    component_sum + output_sum
}
