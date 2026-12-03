pub mod consts;
#[cfg(test)]
mod tests;

use std::error::Error;
use std::fs::read_to_string;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use anyhow::Result;
use cairo_program_runner_lib::types::{
    HashFunc, PrivacySimpleBootloaderInput, SimpleBootloaderInput,
};
use cairo_program_runner_lib::{ProgramInput, Task, TaskSpec, cairo_run_program};
use cairo_vm::vm::runners::cairo_pie::CairoPie;
use circuit_cairo_verifier::verify::{
    NON_QUERY_INFO_LEAK, build_and_fill_cairo_verifier_circuit,
    prepare_cairo_proof_for_circuit_verifier,
};
use circuit_common::finalize::pad_context;
use circuit_prover::prover::prepare_circuit_proof_for_circuit_verifier;
use circuit_serialize::serialize::CircuitSerialize;
use circuits::utils::bytes_from_le_u32s;
use itertools::{Itertools, chain};
use leaf_proof_format::{DigestHex, SerializedLeafProof};
use leaf_prover::precomputes::RecursiveProverPrecomputes;
use leaf_prover::prove_leaf::{program_felts, prove_leaf};
use leaf_prover::verifier_config::leaf_verifier_config;
use privacy_circuit_verify::utils::ProofHeader;
use privacy_common::consts::{
    CAIRO_PCS_CONFIG, CIRCUIT_FRI_CONFIG, CIRCUIT_PCS_CONFIG,
    PRIVACY_RECURSION_CIRCUIT_PREPROCESSED_ROOT, PRIVACY_TRANSACTION_COMPONENTS,
};
use privacy_common::utils::Version;
use privacy_common::{
    PrivacyProofOutput, compute_privacy_bootloader_output_hash, get_large_proofs_circuit_registry,
    get_privacy_bootloader_program,
};
use serde_json::from_str;
use starknet_types_core::felt::Felt as FieldElement252;
use stwo_cairo_adapter::ProverInput;
use stwo_cairo_adapter::adapter::adapt;
use stwo_cairo_common::preprocessed_columns::preprocessed_trace::PreProcessedTraceVariant;
use tempfile::NamedTempFile;
use tracing::{Level, info, span};

use crate::consts::{CAIRO_PROVER_PARAMS, CAIRO_RUN_CONFIG};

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

pub fn privacy_recursive_prove_large(pie: CairoPie) -> Result<PrivacyProofOutput, Box<dyn Error>> {
    // Currently, the large privacy proofs use the same component types as the small privacy
    // proofs, so they can use the same bootloader.
    let bootloader = get_privacy_bootloader_program()?;
    let circuit_registry = get_large_proofs_circuit_registry();
    let output_preimage_file = NamedTempFile::new()?;
    let output_preimage_path = output_preimage_file.path();

    // The leaf bootloader and the privacy bootloader have the same input format
    let bootloader_input = build_privacy_bootloader_input(pie, output_preimage_path);

    // Prove
    let SerializedLeafProof {
        circuit_preprocessed_root: DigestHex(preprocessed_root),
        circuit_hash: _,
        proof,
    }: SerializedLeafProof = prove_leaf(
        &bootloader,
        Some(ProgramInput::Value(Box::new(bootloader_input))),
        &circuit_registry,
        None,
    )?;
    // Read the output preimage
    let output_preimage_content = read_to_string(output_preimage_path)?;
    let output_preimage: Vec<FieldElement252> = from_str(&output_preimage_content)?;

    build_privacy_proof_output(proof, &preprocessed_root, output_preimage)
}

pub fn privacy_recursive_prove(
    pie: CairoPie,
    precomputes: Arc<RecursiveProverPrecomputes>,
) -> Result<PrivacyProofOutput, Box<dyn Error>> {
    let _span = span!(Level::INFO, "privacy_recursive_prove").entered();

    info!("Run privacy bootloader and get the prover input and output preimage");
    let (prover_input, output_preimage) = run_privacy_bootloader(pie)?;

    info!("Generate the cairo proof");
    let cairo_proof = precomputes.cairo_prover().prove_cairo(prover_input, CAIRO_PROVER_PARAMS)?;
    info!("Prepare the cairo proof for the cairo-circuit verifier");
    let (proof, serialized_aux_data) = prepare_cairo_proof_for_circuit_verifier(&cairo_proof);

    info!("Build the cairo-circuit verifier context");
    let output_hash = compute_privacy_bootloader_output_hash(&output_preimage);
    let privacy_bootloader = get_privacy_bootloader_program()?;
    // Proving the Cairo run above built the preprocessed tree.
    let cairo_preprocessed_root =
        precomputes.cairo_prover().preprocessed_tree.get().unwrap().commitment.root();
    let mut context = build_and_fill_cairo_verifier_circuit(
        precomputes.get_or_init_cairo_verifier_config(|| {
            leaf_verifier_config(
                PreProcessedTraceVariant::CanonicalSmall,
                &CAIRO_PCS_CONFIG,
                &PRIVACY_TRANSACTION_COMPONENTS.iter().map(|s| s.to_string()).collect_vec(),
                Arc::from(program_felts(&privacy_bootloader)),
                cairo_preprocessed_root.into(),
                Some(CIRCUIT_FRI_CONFIG.params.n_queries + NON_QUERY_INFO_LEAK),
            )
        }),
        proof,
        serialized_aux_data,
        output_hash,
    );
    if !context.is_circuit_valid() {
        return Err("Circuit is not valid".into());
    };
    pad_context(&mut context);
    let circuit_prover =
        precomputes.get_or_init_circuit_prover(&mut context, CIRCUIT_FRI_CONFIG.params);
    assert_eq!(
        circuit_prover.pcs_config(),
        CIRCUIT_PCS_CONFIG,
        "The padded circuit must prove under the config the privacy verifier expects."
    );

    info!("Prove the cairo-circuit verifier");
    let circuit_proof = circuit_prover.prove_circuit(context.values())?;

    info!("Prepare the circuit proof for the circuit verifier");
    let (proof_qm31s, _public_data) = prepare_circuit_proof_for_circuit_verifier(circuit_proof);

    info!("Serialize and compress the proof");
    let mut proof_bytes: Vec<u8> = vec![];
    proof_qm31s.serialize(&mut proof_bytes);

    build_privacy_proof_output(
        proof_bytes,
        &PRIVACY_RECURSION_CIRCUIT_PREPROCESSED_ROOT,
        output_preimage,
    )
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

fn run_privacy_bootloader(
    pie: CairoPie,
) -> Result<(ProverInput, Vec<FieldElement252>), Box<dyn Error>> {
    let _span = span!(Level::INFO, "get_prover_input").entered();

    let output_preimage_file = NamedTempFile::new()?;
    let output_preimage_path = output_preimage_file.path();
    let bootloader_input = build_privacy_bootloader_input(pie, output_preimage_path);
    let bootloader_program = get_privacy_bootloader_program()?;

    info!("Running the program");
    let runner = cairo_run_program(
        &bootloader_program,
        Some(ProgramInput::Value(Box::new(bootloader_input))),
        CAIRO_RUN_CONFIG,
        None,
    )?;

    info!("Reading the bootloader output preimage");
    let output_preimage_content = read_to_string(output_preimage_path)?;
    let output_preimage: Vec<FieldElement252> = from_str(&output_preimage_content)?;

    info!("Adapting the runner output for the prover");
    let prover_input = adapt(&runner)?;

    Ok((prover_input, output_preimage))
}
