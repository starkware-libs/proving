#[cfg(test)]
mod tests;

use std::error::Error;
use std::fs::read_to_string;
use std::path::Path;
use std::rc::Rc;

use anyhow::Result;
use cairo_program_runner_lib::types::{
    HashFunc, PrivacySimpleBootloaderInput, SimpleBootloaderInput,
};
use cairo_program_runner_lib::{ProgramInput, Task, TaskSpec};
use cairo_vm::types::layout_name::LayoutName;
use cairo_vm::vm::runners::cairo_pie::CairoPie;
use circuit_registry::CircuitRegistry;
use circuits::utils::bytes_from_le_u32s;
use itertools::chain;
use leaf_proof_format::{DigestHex, SerializedLeafProof};
use leaf_prover::prove_leaf::LeafProver;
use privacy_circuit_verify::utils::ProofHeader;
use privacy_common::utils::Version;
use privacy_common::{
    PrivacyProofOutput, get_large_proofs_circuit_registry, get_privacy_bootloader_program,
    get_small_proofs_circuit_registry,
};
use serde_json::from_str;
use starknet_types_core::felt::Felt as FieldElement252;
use tempfile::NamedTempFile;

/// The Cairo VM layout of the privacy bootloader's run. It has no `ec_op` builtin.
///
/// - Under this layout the bootloader checks a transaction's `ec_op` calls in Cairo, so a
///   transaction that calls `ec_op` is proven like any other.
/// - Under a layout with the builtin such a transaction could not be proven, because the privacy
///   registries have no `ec_op` component.
const PRIVACY_LAYOUT: LayoutName = LayoutName::stwo_no_ecop;

fn compress_proof(proof_bytes: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
    Ok(zstd::encode_all(proof_bytes, 3)?)
}

/// Compresses the proof and prepends the serialized current [`Version`] to the compressed proof
/// bytes. The verifier strips this prefix before decompressing (see `split_proof_version`).
fn build_privacy_proof_output(
    uncompressed_bytes: Vec<u8>,
    preprocessed_root: &[u32; 8],
    output_preimage: Vec<FieldElement252>,
) -> Result<PrivacyProofOutput, Box<dyn Error>> {
    let compressed_proof = compress_proof(&uncompressed_bytes)?;
    let header = ProofHeader {
        version: Version::current(),
        preprocessed_root: bytes_from_le_u32s(*preprocessed_root),
    };
    let proof = chain!(header.serialize(), compressed_proof).collect();

    Ok(PrivacyProofOutput { proof, output_preimage })
}

/// Returns a prover of small privacy proofs. It keeps its caches between proofs, so make one and
/// pass it to every [`privacy_recursive_prove`] call.
pub fn small_proofs_prover() -> Result<LeafProver, Box<dyn Error>> {
    privacy_prover(get_small_proofs_circuit_registry())
}

fn privacy_prover(circuit_registry: &CircuitRegistry) -> Result<LeafProver, Box<dyn Error>> {
    // Currently, the large privacy proofs use the same component types as the small privacy
    // proofs, so they can use the same bootloader.
    let bootloader = get_privacy_bootloader_program()?;
    Ok(LeafProver::new(bootloader, PRIVACY_LAYOUT, circuit_registry.clone()))
}

pub fn privacy_recursive_prove_large(pie: CairoPie) -> Result<PrivacyProofOutput, Box<dyn Error>> {
    // Every large proof gets a new prover, dropped when the proof is done. A kept prover would
    // hold its column pool between proofs, which is most of a large proof's memory, and its
    // caches hold one trace size while large proofs come in several.
    privacy_recursive_prove(pie, &privacy_prover(get_large_proofs_circuit_registry())?)
}

/// Proves `pie`'s run under the privacy bootloader with `prover`. A caller that wants a small
/// proof passes the prover [`small_proofs_prover`] makes.
///
/// Returns an error when the run is larger than the prover's registry supports. The prover stays
/// usable.
pub fn privacy_recursive_prove(
    pie: CairoPie,
    prover: &LeafProver,
) -> Result<PrivacyProofOutput, Box<dyn Error>> {
    let output_preimage_file = NamedTempFile::new()?;
    let output_preimage_path = output_preimage_file.path();

    // The leaf bootloader and the privacy bootloader have the same input format
    let bootloader_input = build_privacy_bootloader_input(pie, output_preimage_path);

    // Prove
    let SerializedLeafProof {
        circuit_preprocessed_root: DigestHex(preprocessed_root),
        circuit_hash: _,
        proof,
    }: SerializedLeafProof = prover.prove(Some(ProgramInput::Value(Box::new(bootloader_input))))?;
    // Read the output preimage
    let output_preimage_content = read_to_string(output_preimage_path)?;
    let output_preimage: Vec<FieldElement252> = from_str(&output_preimage_content)?;

    build_privacy_proof_output(proof, &preprocessed_root, output_preimage)
}

fn build_privacy_bootloader_input(
    pie: CairoPie,
    output_preimage_path: &Path,
) -> PrivacySimpleBootloaderInput {
    let pie_task_spec =
        TaskSpec { task: Rc::new(Task::Pie(pie)), program_hash_function: HashFunc::Blake };
    PrivacySimpleBootloaderInput {
        simple_bootloader_input: SimpleBootloaderInput {
            fact_topologies_path: None,
            single_page: true,
            tasks: vec![pie_task_spec],
        },
        output_preimage_dump_path: output_preimage_path.to_path_buf(),
    }
}
