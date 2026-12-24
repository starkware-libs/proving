use circuit_common::finalize::ComponentSizes;
use circuit_common::preprocessed::layout_from_component_sizes;
use circuits::context::FinalizedContext;
use circuits::hash::HashValue;
use circuits::ivalue::IValue;
use circuits_stark_verifier::order_hash_map::OrderedHashMap;
use circuits_stark_verifier::proof::{Proof, ProofConfig};
use itertools::Itertools;
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::{FriConfig, FriParams};
use stwo::core::pcs::PcsConfig;
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;

use crate::component_log_sizes::ComponentLogSizes;
use crate::multiverifier::{CircuitVerifierInput, build_multiverifier_circuit, shared_config};
use crate::statement::INTERACTION_POW_BITS;

pub struct CircuitPublicData<Value: IValue> {
    /// The verified circuit's output: the unreduced 256-bit digest held at its
    /// eight reserved output wires. The output gate of the `u` constant
    /// (at address [`circuits::context::U_VAR_IDX`]) is appended by the verifier and is not part
    /// of this.
    pub output_digest: HashValue<Value>,
}

/// The configuration a circuit is proven with: the FRI parameters and the declared component set
/// with each component's log size. Everything else about the proof's shape (the PCS config, the
/// preprocessed-trace layout, the proof config) is derived from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CircuitConfig {
    pub fri_params: FriParams,
    pub component_log_sizes: ComponentLogSizes,
}
impl CircuitConfig {
    /// The config of a circuit whose components are padded to `padded_sizes`, proven under
    /// `fri_params`; see [`ComponentLogSizes::from_padded_sizes`].
    pub fn padded_to(fri_params: FriParams, padded_sizes: &ComponentSizes) -> Self {
        Self { fri_params, component_log_sizes: ComponentLogSizes::from_padded_sizes(padded_sizes) }
    }

    /// The PCS config: `fri_params` over the circuit's trace, whose log size is the largest
    /// component log size.
    pub fn pcs_config(&self) -> PcsConfig {
        PcsConfig::from_fri_config(FriConfig {
            params: self.fri_params,
            trace_log_size: self.component_log_sizes.max_log_size(),
        })
    }

    /// The preprocessed-trace layout (column ids and log sizes, in commitment order) of a circuit
    /// with these component sizes.
    pub fn preprocessed_column_log_sizes(&self) -> OrderedHashMap<PreProcessedColumnId, u32> {
        layout_from_component_sizes(&self.component_log_sizes.to_padded_sizes())
    }

    /// The [`ProofConfig`] of proofs of a circuit with this config, with the components in the
    /// order of [`CircuitStatement`]'s [`Statement::get_components`].
    ///
    /// [`CircuitStatement`]: crate::statement::CircuitStatement
    /// [`Statement::get_components`]: circuits_stark_verifier::statement::Statement::get_components
    pub fn proof_config(&self) -> ProofConfig {
        let components =
            self.component_log_sizes.ids().map(|id| id.evaluator::<QM31>()).collect_vec();
        ProofConfig::new(
            &components.iter().map(Box::as_ref).collect_vec(),
            self.preprocessed_column_log_sizes().len(),
            &self.pcs_config(),
            INTERACTION_POW_BITS,
        )
    }
}

/// Verifies a 1-1 (privacy) circuit proof.
pub fn verify_circuit(
    circuit_config: CircuitConfig,
    preprocessed_root: HashValue<QM31>,
    proof: Proof<QM31>,
    public_data: CircuitPublicData<QM31>,
) -> Result<FinalizedContext<QM31>, String> {
    let shared = shared_config(circuit_config);
    let input =
        CircuitVerifierInput { proof, preprocessed_root, output_digest: public_data.output_digest };
    let context = build_multiverifier_circuit(vec![input], &shared);
    #[cfg(test)]
    context.check_vars_used();

    if !context.is_circuit_valid() {
        return Err("Verification failed".to_string());
    }
    Ok(context)
}
