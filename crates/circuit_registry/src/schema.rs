//! The JSON schema for the circuit registry: the prover params its proofs are produced
//! with, a map of proof configs, the leaf verifiers (one per trace size), the multiverifiers, and
//! the unpacking verifiers, each identified by its circuit hash.

use std::collections::BTreeMap;

use circuit_common::finalize::ComponentSizes;
use circuit_verifier::verify::CircuitConfig;
use leaf_proof_format::DigestHex;
use serde::{Deserialize, Serialize};
use starknet_types_core::felt::Felt as FieldElement252;
use stwo::core::fri::FriParams;
use stwo_cairo_common::prover_params::ProverParameters;

/// The padded log sizes of the components that circuits are padded to a shared target on.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct LogSizes {
    pub eq: u32,
    pub qm31_ops: u32,
    pub m31_to_u32: u32,
    pub triple_xor: u32,
    pub blake_g_gate: u32,
}

impl LogSizes {
    pub fn of(padded: &ComponentSizes) -> Self {
        let log_sizes = LogSizes {
            eq: log_size(padded.eq),
            qm31_ops: log_size(padded.qm31_ops),
            m31_to_u32: log_size(padded.m31_to_u32),
            triple_xor: log_size(padded.triple_xor),
            blake_g_gate: log_size(padded.blake_g_gate),
        };
        // The SHA-256 components have no `ComponentId` yet; they are registered later in the stack.
        assert_eq!(
            [padded.u32_add, padded.sha256_schedule, padded.sha256_rounds],
            [0; 3],
            "the SHA-256 components are not registered yet"
        );
        log_sizes
    }

    pub fn to_component_sizes(&self) -> ComponentSizes {
        ComponentSizes {
            eq: 1 << self.eq,
            qm31_ops: 1 << self.qm31_ops,
            m31_to_u32: 1 << self.m31_to_u32,
            triple_xor: 1 << self.triple_xor,
            blake_g_gate: 1 << self.blake_g_gate,
            u32_add: 0,
            sha256_schedule: 0,
            sha256_rounds: 0,
        }
    }
}

fn log_size(size: usize) -> u32 {
    assert!(
        size.is_power_of_two(),
        "Trying to convert size {size} to log size, but it is not a power of two"
    );
    size.ilog2()
}

/// A proof configuration: the (circuit-prover) FRI config and padded component log sizes a circuit
/// is proven with. Circuits proven using the same config can be verified using the same verifier
/// circuit.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CircuitProofConfig {
    pub fri_params: FriParams,
    pub component_log_sizes: LogSizes,
}

impl CircuitProofConfig {
    /// The config of circuits padded to `target_sizes` and proven with `fri_params`.
    pub fn new(fri_params: FriParams, target_sizes: &ComponentSizes) -> Self {
        Self { fri_params, component_log_sizes: LogSizes::of(target_sizes) }
    }

    /// The shared padding target every circuit proven under this config is padded to.
    pub fn target_sizes(&self) -> ComponentSizes {
        self.component_log_sizes.to_component_sizes()
    }

    /// The [`CircuitConfig`] of circuits proven under this config.
    pub fn circuit_config(&self) -> CircuitConfig {
        CircuitConfig::padded_to(self.fri_params, &self.target_sizes())
    }
}

impl From<&CircuitConfig> for CircuitProofConfig {
    fn from(circuit_config: &CircuitConfig) -> Self {
        Self::new(circuit_config.fri_params, &circuit_config.component_log_sizes.to_padded_sizes())
    }
}

/// A leaf verifier circuit (verifying one Cairo proof of the given trace size), padded to its
/// config's component sizes.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct LeafVerifier {
    /// Key into `CircuitRegistry::circuit_proof_configs`.
    pub config: String,
    /// The trace size of the Cairo program this verifier verifies
    pub trace_log_size: u32,
    pub preprocessed_root: DigestHex,
    /// `blake2s(config_words || preprocessed_root)` (see
    /// [`circuit_verifier::circuit_hash::config_words`] for the layout) — the value that
    /// identifies this circuit in a verifier's public output.
    pub circuit_hash: DigestHex,
    /// Whether this leaf verifier includes ZK blinding
    pub zk_blinding: bool,
}

/// The multiverifier circuit, padded to its config's component sizes.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Multiverifier {
    /// Key into `CircuitRegistry::circuit_proof_configs`: the multiverifier's own config.
    pub config: String,
    /// Configs of the two circuits whose proofs the multiverifier verifies.
    pub input_configs: [String; 2],
    pub preprocessed_root: DigestHex,
    /// `blake2s(config_words || preprocessed_root)` (see
    /// [`circuit_verifier::circuit_hash::config_words`] for the layout) — the value that
    /// identifies this circuit in a verifier's public output.
    pub circuit_hash: DigestHex,
    /// The circuit proven as a tree's root for a Cairo circuit verifier. Present only in
    /// registries of flows whose roots a Cairo verifier verifies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cairo_verifier_root: Option<CairoVerifierRoot>,
}

/// The multiverifier as the root of a tree that the Cairo circuit verifier verifies. Such a root
/// is proven under a config of its own, so its FRI params can differ from the folds'.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CairoVerifierRoot {
    /// Key into `CircuitRegistry::circuit_proof_configs`: the config the root is proven with,
    /// which the Cairo circuit verifier pins. It has the multiverifier's component log sizes.
    pub config: String,
    /// The multiverifier's circuit hash under Poseidon252, at that config's blowup: the root's
    /// identity for the `poseidon252_verifier` build, which hashes this felt252, with the
    /// circuit's outputs, into its own output. Serialized as one `0x` hex string, the felt's own
    /// form, not as `DigestHex`.
    pub poseidon_circuit_hash: FieldElement252,
}

/// The applicative unpacking verifier circuit, padded to its config's component sizes. It verifies
/// the tree's root proof and unpacks the tree's leaf entries, the first being the aggregator
/// wrapper's; its whitelists are the registry's other circuit hashes.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct UnpackingVerifier {
    /// Key into `CircuitRegistry::circuit_proof_configs`: the unpacking verifier's own config.
    pub config: String,
    /// Config of the one proof it verifies: the tree root's (a multiverifier proof).
    pub input_config: String,
    pub preprocessed_root: DigestHex,
    /// `blake2s(config_words || preprocessed_root)` (see
    /// [`circuit_verifier::circuit_hash::config_words`] for the layout) — the value that
    /// identifies this circuit in a verifier's public output.
    pub circuit_hash: DigestHex,
}

/// The json output: the prover params of the verified Cairo proofs, a map of proof configs, the
/// leaf verifiers (one per trace size), the multiverifiers, and the unpacking verifiers. All
/// circuits are padded to the shared target sizes and proven with the same blowup, so they share a
/// single config, `default`. The one exception is a root proven for a Cairo circuit verifier,
/// which has a second config (see [`CairoVerifierRoot`]). The multiverifier verifies proofs of the
/// leaf circuit and is essentially the same across trace sizes, so a single multiverifier is
/// reported.
///
/// The params are part of the registry because the circuits — hence every hash here — are functions
/// of them, and so that a proving binary of these circuits needs no configuration beyond the
/// registry.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CircuitRegistry {
    /// The prover params the verified Cairo proofs are produced with.
    pub cairo_prover_params: ProverParameters,
    pub cairo_components: Vec<String>,
    pub circuit_proof_configs: BTreeMap<String, CircuitProofConfig>,
    pub leaf_verifiers: Vec<LeafVerifier>,
    /// Empty and omitted from the JSON for privacy registries.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub multiverifiers: Vec<Multiverifier>,
    /// Present only in registries of the applicative flow; the privacy registry has none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unpacking_verifiers: Vec<UnpackingVerifier>,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A registry config converts to a [`CircuitConfig`] and back unchanged.
    #[test]
    fn test_circuit_config_round_trip() {
        let config = CircuitProofConfig {
            fri_params: FriParams {
                log_blowup_factor: 3,
                log_last_layer_degree_bound: 0,
                n_queries: 27,
                fold_step: 4,
                pow_bits: 27,
                fold_pow_bits: 25,
            },
            component_log_sizes: LogSizes {
                eq: 18,
                qm31_ops: 21,
                m31_to_u32: 18,
                triple_xor: 17,
                blake_g_gate: 21,
            },
        };
        let circuit_config = config.circuit_config();
        assert_eq!(circuit_config.fri_params, config.fri_params);
        assert_eq!(circuit_config.component_log_sizes.to_padded_sizes(), config.target_sizes());
        assert_eq!(CircuitProofConfig::from(&circuit_config), config);
    }
}
