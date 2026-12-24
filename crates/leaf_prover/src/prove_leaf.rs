use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cairo_program_runner_lib::utils::{get_cairo_run_config, get_program_input_from_path};
use cairo_program_runner_lib::{ProgramInput, cairo_run_program};
use cairo_vm::types::errors::program_errors::ProgramError;
use cairo_vm::types::layout_name::LayoutName;
use cairo_vm::types::program::Program;
use circuit_cairo_verifier::statement::{MEMORY_VALUES_LIMBS, N_OUTPUTS, N_WORDS_PER_OUTPUT_CELL};
use circuit_cairo_verifier::verify::{
    NON_QUERY_INFO_LEAK, build_and_fill_cairo_verifier_circuit,
    prepare_cairo_proof_for_circuit_verifier,
};
use circuit_common::finalize::pad_to_targets;
use circuit_prover::prover::prepare_circuit_proof_for_circuit_verifier;
use circuit_registry::CircuitRegistry;
use circuit_serialize::serialize::CircuitSerialize;
use compiled_cairo_programs::bootloader_program;
use leaf_proof_format::{DigestHex, SerializedLeafProof};
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo::core::verifier::PREPROCESSED_TRACE_IDX;
use stwo_cairo_adapter::adapter::adapt;
use stwo_cairo_common::prover_params::LiftingSizePolicy;
use stwo_cairo_common::prover_types::cpu::M31;
use stwo_cairo_prover::witness::prelude::Felt252;
use tracing::info;

use crate::precomputes::RecursiveProverPrecomputes;
use crate::verifier_config::leaf_verifier_config;

/// Proves one run of the registry's bootloader with the supplied program input.
pub fn prove_leaf_from_files(
    program_input: &Option<PathBuf>,
    circuit_registry_json: &Path,
) -> SerializedLeafProof {
    // Infallible: the input file is only wrapped here, not read (that happens inside the run).
    let program_input = get_program_input_from_path(program_input).unwrap();
    let circuit_registry =
        CircuitRegistry::from_path(circuit_registry_json).unwrap_or_else(|err| panic!("{err}"));
    // TODO(yairv): Consider freeing the Cairo prover's preprocessed tree and column pool before the
    // circuit proof when the prover makes a single proof. This is relevant for a leaf prover that
    // is spawned in a new process for a single proof and then goes down, such as the `leaf-prover`
    // binary. The prover made here keeps both through the circuit proof. After the Cairo proof the
    // pool can hold most of that proof's peak memory. The circuit proof shares the pool but needs
    // only a small part of it, which it can allocate itself. With the current state of the code,
    // freeing them and keeping them give about the same peak memory for the process, since the
    // peak is reached during the Cairo proof on all but near-empty traces.
    LeafProver::new(circuit_registry)
        .expect("the bundled bootloader must be a valid Cairo program")
        .prove(program_input)
        .unwrap()
}

/// Proves runs of one program under one circuit registry.
///
/// A `LeafProver` keeps its [`RecursiveProverPrecomputes`] between proofs. Its first proof fills
/// them, and that fixes the Cairo trace size. A later proof of another trace size that the
/// registry lists panics. Share one `LeafProver` among proofs of one trace size, and make a new
/// one otherwise.
///
/// The trace size is the only thing the precomputes depend on that comes from the run, and it
/// sets the lifting size. The rest, such as the blowup factor and
/// `store_polynomials_coefficients`, comes from the program and the registry, so it is the same
/// for every proof of one `LeafProver`.
pub struct LeafProver {
    program: Program,
    layout_name: LayoutName,
    circuit_registry: CircuitRegistry,
    precomputes: RecursiveProverPrecomputes,
}

impl LeafProver {
    /// Makes a prover for the registry's bootloader with empty precomputes.
    pub fn new(circuit_registry: CircuitRegistry) -> Result<Self, ProgramError> {
        let is_privacy_registry = circuit_registry.multiverifiers.is_empty();
        let program = bootloader_program(is_privacy_registry)?;
        // Privacy registries have no ec_op component. Their bootloader checks ec_op calls in Cairo.
        let layout_name =
            if is_privacy_registry { LayoutName::stwo_no_ecop } else { LayoutName::all_cairo_stwo };
        Ok(Self { program, layout_name, circuit_registry, precomputes: Default::default() })
    }

    /// Proves the program's run on `program_input`, verifies that proof with the cairo-verifier
    /// circuit, and proves that circuit's execution.
    ///
    /// Returns an error when:
    /// - The program's run fails, or its output is not `N_OUTPUTS` cells.
    /// - Either proof fails, or the verifier circuit rejects the Cairo proof.
    /// - The registry does not fit the proof. For example, it has no leaf verifier for the Cairo
    ///   proof's trace size.
    ///
    /// A run above the registry's largest trace size fails before the Cairo proof is made and
    /// fixes no trace size, so the prover still serves later runs.
    pub fn prove(
        &self,
        program_input: Option<ProgramInput>,
    ) -> Result<SerializedLeafProof, Box<dyn Error>> {
        prove_leaf(
            &self.program,
            program_input,
            self.layout_name,
            &self.circuit_registry,
            &self.precomputes,
        )
    }
}

/// Implements [`LeafProver::prove`] on the prover's fields.
fn prove_leaf(
    program: &Program,
    program_input: Option<ProgramInput>,
    layout_name: LayoutName,
    circuit_registry: &CircuitRegistry,
    precomputes: &RecursiveProverPrecomputes,
) -> Result<SerializedLeafProof, Box<dyn Error>> {
    let cairo_prover_parameters = circuit_registry.cairo_prover_params;
    if !cairo_prover_parameters.include_all_preprocessed_columns {
        return Err("The prover parameters must set include_all_preprocessed_columns=true \
                    because the verifier circuit expects a constant number of preprocessed \
                    columns"
            .into());
    }
    if !matches!(
        cairo_prover_parameters.lifting_size_policy,
        LiftingSizePolicy::AtLeastPreprocessed
    ) {
        return Err("The prover parameters must set lifting_size_policy=AtLeastPreprocessed \
                    because the circuit-cairo-verifier only supports verifying proofs where the \
                    lifting size is >= the preprocessed trace height"
            .into());
    }

    // Execute & prove the input Cairo program.

    let cairo_run_config = get_cairo_run_config(
        // we don't use dynamic layout in stwo.
        &None,
        layout_name,
        // proof_mode.
        true,
        // in stwo when proof_mode==true, trace padding is redundant work.
        true,
        // allow_missing_builtins - ignored when proof_mode == true.
        true,
        // we don't need to relocate memory in the VM because we later call the adapter that does
        // relocation.
        false,
    )?;
    let runner = cairo_run_program(program, program_input, cairo_run_config, None)?;
    info!("Program execution done");

    let prover_input = adapt(&runner)?;
    drop(runner);
    let output_addresses =
        prover_input.builtin_segments.output.ok_or("The program's run has no output segment")?;

    let program_output_u256s: Vec<[u32; 8]> = (output_addresses.begin_addr
        ..output_addresses.stop_ptr)
        .map(|addr| prover_input.memory.get(addr.try_into().unwrap()).as_u256())
        .collect();
    let n_outputs = program_output_u256s.len();
    info!("Adapter done. Program created {n_outputs} outputs.");

    if n_outputs != N_OUTPUTS {
        return Err(format!(
            "The circuit cairo verifier expects exactly {N_OUTPUTS} output cells but the program \
             produced {n_outputs}"
        )
        .into());
    }
    // The program emits its output as a raw 256-bit digest, one 128-bit half per output cell.
    // Concatenate the low `N_WORDS_PER_OUTPUT_CELL` words of each cell into the 8-word digest.
    let mut digest_words = [0u32; N_OUTPUTS * N_WORDS_PER_OUTPUT_CELL];
    for (chunk, cell) in digest_words
        .as_chunks_mut::<N_WORDS_PER_OUTPUT_CELL>()
        .0
        .iter_mut()
        .zip(program_output_u256s.iter())
    {
        chunk.copy_from_slice(&cell[..N_WORDS_PER_OUTPUT_CELL]);
    }
    let output_hash = Blake2sHash::from(digest_words);
    info!("Proving Cairo");
    // The lifting size of the registry's largest leaf verifier. The Cairo prover rejects a larger
    // run before it builds or reads its preprocessed tree. Without the limit, a new prover would
    // build the tree for a size the registry has no verifier for, and then panic on every later
    // run.
    let lifting_log_size_limit = circuit_registry.max_leaf_trace_log_size()?
        + cairo_prover_parameters.fri_params.log_blowup_factor;
    let proof = precomputes.cairo_prover().prove_cairo_with_lifting_limit(
        prover_input,
        cairo_prover_parameters,
        lifting_log_size_limit,
    )?;
    info!("Cairo proving done");

    let cairo_preprocessed_root =
        proof.extended_stark_proof.proof.commitments[PREPROCESSED_TRACE_IDX];

    let pcs_config = proof.extended_stark_proof.proof.config;

    // `AtLeastPreprocessed`, checked above, lifts every tree, the preprocessed one included, to a
    // single, shared height, which the circuit verifier requires and which the trace size is then
    // read off of.
    let trace_log_size =
        pcs_config.trace_lifting_log_size - pcs_config.fri_params.log_blowup_factor;
    let registry_entry = circuit_registry.leaf_verifier(trace_log_size)?;
    let circuit_proof_config = circuit_registry.config(&registry_entry.config)?;
    let zk_blinding_size = registry_entry
        .zk_blinding
        .then_some(circuit_proof_config.fri_params.n_queries + NON_QUERY_INFO_LEAK);

    let verifier_config = precomputes.get_or_init_cairo_verifier_config(|| {
        leaf_verifier_config(
            cairo_prover_parameters.preprocessed_trace_variant,
            &pcs_config,
            &circuit_registry.cairo_components,
            Arc::from(program_felts(program)),
            cairo_preprocessed_root.into(),
            zk_blinding_size,
        )
    });

    // Verify that the Cairo proof has the expected trace width (if not - this is an
    // indication that the program doesn't use all components).
    for (trace_idx, trace_name) in ["preprocessed", "base", "interaction"].iter().enumerate() {
        let expected_columns = verifier_config.proof_config.n_columns_per_trace()[trace_idx];
        let columns_in_proof = proof.extended_stark_proof.proof.queried_values[trace_idx].len();
        if columns_in_proof != expected_columns {
            return Err(format!(
                "Expected {expected_columns} columns in {trace_name} trace, but proof has \
                 {columns_in_proof}"
            )
            .into());
        }
    }

    let (proof_for_circuit, serialized_aux_data) = prepare_cairo_proof_for_circuit_verifier(&proof);

    let mut context = build_and_fill_cairo_verifier_circuit(
        verifier_config,
        proof_for_circuit,
        serialized_aux_data,
        output_hash,
    );

    // Pad to the registry's shared target, giving every circuit it lists one shape — what lets
    // a single multiverifier circuit verify any of them.
    pad_to_targets(&mut context, &circuit_proof_config.target_sizes());

    info!(
        "Verifier config:
    program: ({} felts)
    n_outputs: {}
    Cairo preprocessed trace: {:?}
    Cairo preprocessed trace root: {:?}
    Proof pow bits: {}
    Proof FRI params: {:?}",
        verifier_config.program.len(),
        n_outputs,
        verifier_config.preprocessed_trace_variant,
        verifier_config.cairo_preprocessed_root,
        verifier_config.proof_config.fri.params.pow_bits,
        verifier_config.proof_config.fri,
    );
    if !context.is_circuit_valid() {
        return Err("The verifier circuit rejected the proof".into());
    }

    // Prove the execution of the verifier circuit.
    let circuit_prover =
        precomputes.get_or_init_circuit_prover(&mut context, circuit_proof_config.fri_params);
    let circuit_proof = circuit_prover.prove_circuit(context.values())?;
    info!("Circuit proving done");
    let circuit_preprocessed_root =
        circuit_proof.stark_proof.proof.commitments[PREPROCESSED_TRACE_IDX].0;
    // The hash the prover mixed into the channel; identifies the circuit together with the config
    // its preprocessed root is interpreted under.
    let circuit_hash = DigestHex::from(circuit_proof.circuit_hash.0);
    info!("Circuit preprocessed root: {:?}", circuit_preprocessed_root);
    info!("Circuit hash: {:?}", circuit_hash);

    // The proven circuit must be the one the registry describes.
    if circuit_hash != registry_entry.circuit_hash {
        return Err(format!(
            "The proven circuit's hash {circuit_hash:?} differs from {:?}, the hash of the \
             registry's leaf verifier for trace log size {trace_log_size}",
            registry_entry.circuit_hash
        )
        .into());
    }

    // Convert the proof to our output format.

    let (proof_qm31s, _public_data) =
        prepare_circuit_proof_for_circuit_verifier(circuit_proof, circuit_prover.circuit_config());

    let mut proof_bytes: Vec<u8> = vec![];
    proof_qm31s.serialize(&mut proof_bytes);

    Ok(SerializedLeafProof {
        circuit_preprocessed_root: circuit_preprocessed_root.into(),
        circuit_hash,
        proof: proof_bytes,
    })
}

pub fn program_felts(program: &Program) -> Vec<[M31; MEMORY_VALUES_LIMBS]> {
    let mut program_felts = vec![];
    for value in program.iter_data() {
        let value = value.get_int().unwrap();
        program_felts.push(Felt252::from(value).get_limbs());
    }
    program_felts
}
