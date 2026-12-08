pub mod consts;
#[cfg(test)]
mod tests;
pub mod utils;

use std::collections::HashSet;
use std::error::Error;
use std::sync::LazyLock;

use cairo_vm::types::program::Program;
use circuit_registry::CircuitRegistry;
use starknet_types_core::felt::Felt as FieldElement252;
use starknet_types_core::hash::Blake2Felt252;
use stwo::core::vcs::blake2_hash::{Blake2sHash, Blake2sHasher};

use crate::consts::{LARGE_PROOFS_CIRCUIT_REGISTRY_JSON, SMALL_PROOFS_CIRCUIT_REGISTRY_JSON};

static LARGE_PROOFS_CIRCUIT_REGISTRY: LazyLock<CircuitRegistry> =
    LazyLock::new(|| serde_json::from_str(LARGE_PROOFS_CIRCUIT_REGISTRY_JSON).unwrap());
static SMALL_PROOFS_CIRCUIT_REGISTRY: LazyLock<CircuitRegistry> =
    LazyLock::new(|| serde_json::from_str(SMALL_PROOFS_CIRCUIT_REGISTRY_JSON).unwrap());

pub struct PrivacyProofOutput {
    /// Proof bytes, laid out as the serialized [`utils::ProofHeader`] of the `privacy-prove` crate
    /// that generated the proof, followed by the compressed proof. The format must be
    /// consistent between the prover (`privacy_recursive_prove`) and the verifier
    /// (`verify_recursive_circuit`).
    pub proof: Vec<u8>,
    /// The preimage of the privacy bootloader's output hash: the task's program hash followed by
    /// the task's output.
    pub output_preimage: Vec<FieldElement252>,
}

/// Returns the Cairo components that the small privacy proofs enable.
pub fn privacy_components() -> HashSet<&'static str> {
    get_small_proofs_circuit_registry().cairo_components.iter().map(String::as_str).collect()
}

pub fn get_privacy_bootloader_program() -> Result<Program, Box<dyn Error>> {
    // See the comment in privacy_prove::tests::test_privacy_bootloader_program_hash_snapshot for
    // how this file was compiled.
    let bootloader_program = Program::from_bytes(
        include_bytes!("../../../compiled_cairo_programs/privacy_simple_bootloader_compiled.json"),
        Some("main"),
    )?;
    Ok(bootloader_program)
}

/// Computes the Blake2s digest that the privacy bootloader emits as its output memory cells.
///
/// The bootloader hashes the felt-encoded `output_preimage` with Blake2s (the same encoding as
/// [`Blake2Felt252::encode_felt252_data_and_calc_blake_hash`]) and stores the raw 256-bit digest
/// across its output cells. This returns that digest directly (before any packing/reduction into
/// a felt), which is the `output_hash` the circuit cairo verifier expects.
pub fn compute_privacy_bootloader_output_hash(output_preimage: &[FieldElement252]) -> Blake2sHash {
    let u32_words = Blake2Felt252::encode_felts_to_u32s(output_preimage);
    let byte_stream: Vec<u8> = u32_words.iter().flat_map(|word| word.to_le_bytes()).collect();
    Blake2sHasher::hash(&byte_stream)
}

/// Returns the registry of the large privacy proofs. It is parsed once, on first use.
pub fn get_large_proofs_circuit_registry() -> &'static CircuitRegistry {
    &LARGE_PROOFS_CIRCUIT_REGISTRY
}

/// Returns the registry of the small privacy proofs. It is parsed once, on first use.
pub fn get_small_proofs_circuit_registry() -> &'static CircuitRegistry {
    &SMALL_PROOFS_CIRCUIT_REGISTRY
}
