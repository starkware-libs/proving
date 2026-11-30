use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

use cairo_lang_casm::hints::Hint;
use cairo_lang_runner::Arg;
use cairo_lang_utils::unordered_hash_map::UnorderedHashMap;
use cairo_vm::air_public_input::{MemorySegmentAddresses, PublicMemoryEntry};
use cairo_vm::cairo_run::CairoRunConfig;
use cairo_vm::serde::deserialize_program::Identifier;
use cairo_vm::types::builtin_name::BuiltinName;
use cairo_vm::types::errors::program_errors::ProgramError;
use cairo_vm::types::layout::CairoLayoutParams;
use cairo_vm::types::layout_name::LayoutName;
use cairo_vm::types::program::Program;
use cairo_vm::vm::runners::cairo_pie::{CairoPie, StrippedProgram};
pub use leaf_proof_format::PackedNode;
use leaf_proof_format::{DigestHex, N_DIGEST_WORDS};
use serde::de::Error as SerdeError;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Number, Value};
use starknet_types_core::felt::Felt as FieldElement252;

use super::fact_topologies::FactTopology;
use crate::tasks::{create_cairo0_program_task, create_cairo1_program_task, create_pie_task};

pub type BootloaderVersion = u64;

pub(crate) type ProgramIdentifiers = HashMap<String, Identifier>;

/// The fold tree unpacker's trust anchors, as `FoldTreeUnpackerConfig` in `fold_tree_unpack.cairo`:
/// - `multiverifier_hashes`, `leaf_verifier_hashes`: the circuit hashes of fold nodes and leaves,
///   in the packed tree's [`DigestHex`] encoding.
/// - `root_circuit_hash`: the root's, which is proven with Poseidon252, as a felt252.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoldTreeUnpackerConfig {
    pub multiverifier_hashes: Vec<DigestHex>,
    pub leaf_verifier_hashes: Vec<DigestHex>,
    pub root_circuit_hash: FieldElement252,
}

pub const BOOTLOADER_CONFIG_SIZE: usize = 1;

#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)]
pub enum Task {
    Cairo0Program(Cairo0Executable),
    Pie(CairoPie),
    Cairo1Program(Cairo1Executable),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cairo0Executable {
    pub program: Program,
    pub program_input: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Cairo1Executable {
    pub program: Program,
    pub user_args: Vec<Arg>,
    pub string_to_hint: UnorderedHashMap<String, Hint>,
}

impl PartialEq for Cairo1Executable {
    // This implementation ignores user_args for equality checks.
    fn eq(&self, other: &Self) -> bool {
        self.program == other.program && self.string_to_hint == other.string_to_hint
    }
}

impl Task {
    pub fn get_program(&self) -> Result<StrippedProgram, ProgramError> {
        // TODO: consider whether declaring a struct similar to StrippedProgram
        //       but that uses a reference to data to avoid copying is worth the effort.
        match self {
            Task::Cairo0Program(cairo0_executable) => {
                cairo0_executable.program.get_stripped_program()
            }
            Task::Pie(cairo_pie) => Ok(cairo_pie.metadata.program.clone()),
            Task::Cairo1Program(cairo1_executable) => {
                cairo1_executable.program.get_stripped_program()
            }
        }
    }

    /// Returns the task's builtins, without copying the program's data as [`Task::get_program`]
    /// does.
    pub fn get_builtins(&self) -> Vec<BuiltinName> {
        match self {
            Task::Cairo0Program(cairo0_executable) => {
                cairo0_executable.program.iter_builtins().copied().collect()
            }
            Task::Pie(cairo_pie) => cairo_pie.metadata.program.builtins.clone(),
            Task::Cairo1Program(cairo1_executable) => {
                cairo1_executable.program.iter_builtins().copied().collect()
            }
        }
    }

    /// Returns the number of the task's builtins.
    pub fn n_builtins(&self) -> usize {
        match self {
            Task::Cairo0Program(cairo0_executable) => cairo0_executable.program.builtins_len(),
            Task::Pie(cairo_pie) => cairo_pie.metadata.program.builtins.len(),
            Task::Cairo1Program(cairo1_executable) => cairo1_executable.program.builtins_len(),
        }
    }
}
#[derive(Deserialize)]
struct TaskSpecHelper {
    #[serde(rename = "type")]
    task_type: String,
    program_hash_function: HashFunc,
    path: Option<PathBuf>,
    program: Option<Value>,
    program_input: Option<Value>,
    user_args_list: Option<Vec<Value>>,
    user_args_file: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TaskSpec {
    /// Task wrapped in Rc to avoid expensive clones when reading it from execution scopes.
    /// CairoPie tasks can be several GB in size.
    pub task: Rc<Task>,
    pub program_hash_function: HashFunc,
}

/// A hash function. These can be used e.g. for hashing a program within the bootloader.
/// The values match the Cairo bootloader's `PEDERSEN_HASH`, `POSEIDON_HASH` and `BLAKE_HASH`.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashFunc {
    Pedersen = 0,
    Poseidon = 1,
    Blake = 2,
}

impl TryFrom<String> for HashFunc {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.to_lowercase().as_str() {
            "pedersen" => Ok(HashFunc::Pedersen),
            "poseidon" => Ok(HashFunc::Poseidon),
            "blake" => Ok(HashFunc::Blake),
            _ => Err(format!(
                "Unknown hash function: {value}. Expected pedersen, poseidon or blake."
            )),
        }
    }
}

impl<'de> Deserialize<'de> for HashFunc {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        HashFunc::try_from(String::deserialize(deserializer)?).map_err(D::Error::custom)
    }
}

impl<'de> Deserialize<'de> for TaskSpec {
    /// Custom deserialization for `TaskSpec`, which constructs a task based on its type
    /// (either "CairoPiePath" or "RunProgramTask") and a file path.
    ///
    /// # Arguments
    /// - `deserializer`: The deserializer used to parse the JSON into a `TaskSpec`.
    ///
    /// # Returns
    /// - `Ok(TaskSpec)`: If successful, returns a `TaskSpec` with the appropriate task and Poseidon
    ///   option.
    /// - `Err(D::Error)`: If deserialization fails or the task type is unsupported.
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let helper = TaskSpecHelper::deserialize(deserializer)?;

        // Parse program, if provided
        let task = match helper.task_type.as_str() {
            "CairoPiePath" => {
                if let Some(path) = &helper.path {
                    create_pie_task(path)
                        .map_err(|e| D::Error::custom(format!("Error creating PIE task: {e:?}")))?
                } else {
                    return Err(D::Error::custom("CairoPiePath requires a path"));
                }
            }
            "RunProgramTask" => {
                // Parse program_input, if provided
                let program_input = if let Some(program_input_data) = &helper.program_input {
                    let program_input_json =
                        serde_json::to_string(program_input_data).map_err(|e| {
                            D::Error::custom(format!("Failed to serialize program input: {e:?}"))
                        })?;
                    Some(program_input_json)
                } else {
                    None
                };
                // Deserialize program if present
                if let Some(program_data) = &helper.program {
                    let program_bytes = serde_json::to_vec(program_data).map_err(|e| {
                        D::Error::custom(format!("Failed to serialize program: {e:?}"))
                    })?;
                    let program =
                        Program::from_bytes(&program_bytes, Some("main")).map_err(|e| {
                            D::Error::custom(format!("Failed to deserialize program: {e:?}"))
                        })?;
                    Task::Cairo0Program(Cairo0Executable { program, program_input })
                } else if let Some(path) = &helper.path {
                    create_cairo0_program_task(path, program_input).map_err(|e| {
                        D::Error::custom(format!("Error creating Program task: {e:?}"))
                    })?
                } else {
                    return Err(D::Error::custom(
                        "RunProgramTask requires either a program or path",
                    ));
                }
            }
            "Cairo1Executable" => {
                if let Some(path) = &helper.path {
                    create_cairo1_program_task(path, helper.user_args_list, helper.user_args_file)
                        .map_err(|e| {
                        D::Error::custom(format!("Error creating Cairo1 Program Task: {e:?}"))
                    })?
                } else {
                    return Err(D::Error::custom("Cairo1Executable requires a path"));
                }
            }
            _ => {
                return Err(D::Error::custom(format!("Unsupported type: {}", helper.task_type)));
            }
        };

        Ok(TaskSpec { task: Rc::new(task), program_hash_function: helper.program_hash_function })
    }
}

impl TaskSpec {
    /// Retrieves a reference to the `Rc<Task>` within the `TaskSpec`.
    ///
    /// # Returns
    /// A reference to the `Rc<Task>` field, which wraps either a `Program` or `CairoPie`.
    pub fn load_task(&self) -> &Rc<Task> {
        &self.task
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct SimpleBootloaderInput {
    pub fact_topologies_path: Option<PathBuf>,
    pub single_page: bool,
    pub tasks: Vec<TaskSpec>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PrivacySimpleBootloaderInput {
    #[serde(flatten)]
    pub simple_bootloader_input: SimpleBootloaderInput,
    pub output_preimage_dump_path: PathBuf,
}

/// The leaf simple bootloader's program input: the privacy simple bootloader's, over exactly one
/// task, and the hash function of the output.
#[derive(Debug, Clone, Deserialize)]
pub struct LeafSimpleBootloaderInput {
    #[serde(flatten)]
    pub privacy_input: PrivacySimpleBootloaderInput,
    /// `blake` or `poseidon`.
    // TODO(yairv): Consider using `LeafOutputHashType` instead.
    pub output_hash_func: HashFunc,
}

/// The aggregator wrapper task's program input: the aggregator task it runs, and the dump paths
/// for the poseidon preimage and (optionally) the aggregated-output fact topology.
#[derive(Debug, Clone, Deserialize)]
pub struct AggregatorWrapperInput {
    pub task: TaskSpec,
    pub poseidon_preimage_dump_path: PathBuf,
    pub fact_topologies_path: Option<PathBuf>,
}

/// The bootloader's input: the simple bootloader input of its one task, the fold tree bootloader
/// (whose input is a [`FoldTreeBootloaderInput`]), and the fact topologies of the fold tree's leaf
/// tasks, in leaf order.
#[derive(Debug, Clone, Deserialize)]
pub struct BootloaderInput {
    #[serde(flatten)]
    pub simple_bootloader_input: SimpleBootloaderInput,
    pub fact_topologies: Vec<FactTopology>,
}

/// The fold tree bootloader's input: its one task, the circuit verifier over a fold tree's root
/// proof, the unpacker's trust anchors and that tree.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FoldTreeBootloaderInput {
    pub verifier_task: TaskSpec,
    pub unpacker_config: FoldTreeUnpackerConfig,
    pub packed_tree: PackedNode,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApplicativeBootloaderInput {
    #[serde(flatten)]
    pub bootloader_input: BootloaderInput,
    pub aggregator_task: TaskSpec,
}

#[derive(Deserialize, Debug, Clone)]
pub struct CairoVerifierInput {
    pub proof: HashMap<String, serde_json::Value>,
}

pub struct ExtractedProofValues {
    pub original_commitment_hash: FieldElement252,
    pub interaction_commitment_hash: FieldElement252,
    pub composition_commitment_hash: FieldElement252,
    pub oods_values: Vec<FieldElement252>,
    pub fri_layers_commitments: Vec<FieldElement252>,
    pub fri_last_layer_coefficients: Vec<FieldElement252>,
    pub proof_of_work_nonce: FieldElement252,
    pub original_witness_leaves: Vec<FieldElement252>,
    pub original_witness_authentications: Vec<FieldElement252>,
    pub interaction_witness_leaves: Vec<FieldElement252>,
    pub interaction_witness_authentications: Vec<FieldElement252>,
    pub composition_witness_leaves: Vec<FieldElement252>,
    pub composition_witness_authentications: Vec<FieldElement252>,
    pub fri_step_list: Vec<u64>,
    pub n_fri_layers: usize,
    pub log_n_cosets: u64,
    pub log_last_layer_degree_bound: u32,
    pub n_verifier_friendly_commitment_layers: u64,
    pub z: FieldElement252,
    pub alpha: FieldElement252,
    pub proof_of_work_bits: u64,
    pub n_queries: u64,
    pub fri_witnesses_leaves: Vec<Vec<FieldElement252>>,
    pub fri_witnesses_authentications: Vec<Vec<FieldElement252>>,
}

#[derive(Debug)]
pub struct ExtractedIDsAndInputValues {
    pub log_trace_domain_size: FieldElement252,
    pub log_eval_domain_size: FieldElement252,
    pub layer_log_sizes: Vec<FieldElement252>,
    pub num_columns_first: FieldElement252,
    pub num_columns_second: FieldElement252,
    pub constraint_degree: FieldElement252,
}

// Struct needed for deserialization of the public input. Owned version of PublicInput.
#[derive(Serialize, Deserialize, Debug)]
pub struct OwnedPublicInput {
    pub layout: String,
    pub rc_min: isize,
    pub rc_max: isize,
    pub n_steps: usize,
    pub memory_segments: HashMap<String, MemorySegmentAddresses>,
    pub public_memory: Vec<PublicMemoryEntry>,
    pub dynamic_params: Option<HashMap<String, u128>>,
}

pub enum RunMode {
    Proof {
        layout: LayoutName,
        dynamic_layout_params: Option<CairoLayoutParams>,
        disable_trace_padding: bool,
        relocate_mem: bool,
    },
    Validation {
        layout: LayoutName,
        allow_missing_builtins: bool,
    },
}

impl RunMode {
    pub fn create_config(self) -> CairoRunConfig<'static> {
        match self {
            RunMode::Proof {
                layout,
                dynamic_layout_params,
                disable_trace_padding,
                relocate_mem,
            } => CairoRunConfig {
                entrypoint: "main",
                trace_enabled: true,
                relocate_mem,
                relocate_trace: relocate_mem,
                layout,
                proof_mode: true,
                fill_holes: true,
                secure_run: None,
                disable_trace_padding,
                allow_missing_builtins: None,
                dynamic_layout_params,
            },
            RunMode::Validation { layout, allow_missing_builtins } => CairoRunConfig {
                entrypoint: "main",
                trace_enabled: false,
                relocate_mem: false,
                relocate_trace: false,
                layout,
                proof_mode: false,
                fill_holes: false,
                secure_run: None,
                disable_trace_padding: false,
                allow_missing_builtins: Some(allow_missing_builtins),
                dynamic_layout_params: None,
            },
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct SimpleOutputInput {
    pub output: Vec<Number>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConcatAggregatorInput {
    /// The bootloader output holding the task records, every felt a `0x`-prefixed hex string (a
    /// program hash does not fit a JSON number).
    pub bootloader_output: Vec<FieldElement252>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MockCairoVerifierInput {
    pub n_steps: u128,
    pub program_hash: FieldElement252,
    pub program_output: Vec<FieldElement252>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MockCircuitVerifierInput {
    pub n_steps: u128,
    pub circuit_hash: Vec<u32>,
    pub output_values: Vec<u32>,
}

/// Input of the circuit-unpacking applicative bootloader (see
/// `starkware/cairo/bootloaders/circuit_applicative_bootloader/objects.py`).
#[derive(Debug, Clone, Deserialize)]
pub struct CircuitApplicativeBootloaderInput {
    pub aggregator_task: TaskSpec,
    pub verifier_task: TaskSpec,
    /// The recursive tree's node tree (its `root_packed.json` content).
    // TODO(yairv): rename this field (renaming requires changing the field name in the Python
    // input object too).
    pub packed_output: PackedNode,
    /// Supported circuit hashes (eight little-endian u32 words each) — the unpacking's trust
    /// anchors, split by role: each packed fold node's circuit hash must appear in the
    /// multiverifier list, each leaf's in the leaf verifier list.
    pub multiverifier_hashes: Vec<[u32; N_DIGEST_WORDS]>,
    pub leaf_verifier_hashes: Vec<[u32; N_DIGEST_WORDS]>,
    #[serde(default)]
    pub fact_topologies_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FlexibleBuiltinUsageInput {
    #[serde(default)]
    pub n_output: usize,
    #[serde(default)]
    pub n_pedersen: usize,
    #[serde(default)]
    pub n_range_check: usize,
    #[serde(default)]
    pub n_ecdsa: usize,
    #[serde(default)]
    pub n_bitwise: usize,
    #[serde(default)]
    pub n_ec_op: usize,
    #[serde(default)]
    pub n_keccak: usize,
    #[serde(default)]
    pub n_poseidon: usize,
    #[serde(default)]
    pub n_range_check96: usize,
    #[serde(default)]
    pub n_add_mod: usize,
    #[serde(default)]
    pub n_mul_mod: usize,
    #[serde(default)]
    pub n_memory_holes: usize,
    #[serde(default)]
    pub n_blake2s: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FibonacciInput {
    pub fibonacci_claim_index: usize,
    pub second_element: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PedersenMerkleInput {
    pub height: usize,
    pub node_index: u128,
    pub path: Vec<FieldElement252>,
    pub prev_leaf: FieldElement252,
    pub new_leaf: FieldElement252,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fold tree bootloader's input as the Python side dumps it, felts and digest words as hex
    /// strings.
    #[test]
    fn test_fold_tree_bootloader_input_json() {
        let json = serde_json::json!({
            "verifier_task": {
                "type": "RunProgramTask",
                "path": concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/resources/compiled_programs/test_programs/fibonacci_compiled.json"
                ),
                "program_hash_function": "poseidon",
            },
            "unpacker_config": {
                "multiverifier_hashes": [["0x1", "0x2", "0x3", "0x4", "0x5", "0x6", "0x7", "0x8"]],
                "leaf_verifier_hashes": [],
                "root_circuit_hash": "0x2a",
            },
            "packed_tree": {"Composite": {
                "circuit_hash": ["0x00000001", "0x00000002", "0x00000003", "0x00000004", "0x00000005", "0x00000006", "0x00000007", "0x00000008"],
                "subtasks": [{"Plain": {"output_preimage": ["0x7", "0xb"]}}],
            }},
        });
        let input: FoldTreeBootloaderInput = serde_json::from_value(json).unwrap();
        assert_eq!(input.verifier_task.program_hash_function, HashFunc::Poseidon);
        let config = &input.unpacker_config;
        assert_eq!(config.multiverifier_hashes, [DigestHex(std::array::from_fn(|i| i as u32 + 1))]);
        assert!(config.leaf_verifier_hashes.is_empty());
        assert_eq!(config.root_circuit_hash, FieldElement252::from(42));
        assert_eq!(
            input.packed_tree.leaf_preimages().unwrap(),
            [&[FieldElement252::from(7), FieldElement252::from(11)][..]]
        );
    }
}
