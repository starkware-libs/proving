use std::collections::HashMap;

use cairo_vm::hint_processor::builtin_hint_processor::hint_utils::{
    get_ptr_from_var_name, insert_value_from_var_name,
};
use cairo_vm::hint_processor::builtin_hint_processor::memcpy_hint_utils::exit_scope;
use cairo_vm::hint_processor::hint_processor_definition::{HintExtension, HintReference};
use cairo_vm::serde::deserialize_program::ApTracking;
use cairo_vm::types::exec_scope::ExecutionScopes;
use cairo_vm::types::relocatable::{MaybeRelocatable, Relocatable};
use cairo_vm::vm::errors::hint_errors::HintError;
use cairo_vm::vm::runners::builtin_runner::OutputBuiltinState;
use cairo_vm::vm::vm_core::VirtualMachine;
use num_traits::ToPrimitive as _;
use starknet_types_core::felt::Felt as FieldElement252;

use super::circuit_applicative_bootloader_hints::enter_node_scope;
use super::execute_task_hints::{ALL_BUILTINS, load_program_hint, setup_subtask_with_output};
use super::utils::{get_program_input_value, load_digests_segment};
use super::{BOOTLOADER_INPUT, BootloaderHintProcessor, SIMPLE_BOOTLOADER_INPUT};
use crate::hints::fact_topologies::{
    FactTopology, configure_fact_topologies, write_to_fact_topologies_file,
};
use crate::hints::types::{
    BootloaderInput, FoldTreeBootloaderInput, HashFunc, SimpleBootloaderInput, Task,
};
use crate::hints::vars;

/// Implements
/// %{
///     ids.simple_bootloader_output_start = segments.add()
///
///     # Change output builtin state to a different segment in preparation for calling the
///     # simple bootloader.
///     output_builtin_state = output_builtin.get_state()
///     output_builtin.new_state(base=ids.simple_bootloader_output_start)
/// %}
pub fn prepare_simple_bootloader_output_segment(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    // Python: ids.simple_bootloader_output_start = segments.add()
    let new_segment_base = vm.add_memory_segment();
    insert_value_from_var_name(
        "simple_bootloader_output_start",
        new_segment_base,
        vm,
        ids_data,
        ap_tracking,
    )?;

    // Python:
    // output_builtin_state = output_builtin.get_state()
    // output_builtin.new_state(base=ids.simple_bootloader_output_start)
    let output_builtin = vm.get_output_builtin_mut()?;
    let output_builtin_state = output_builtin.get_state();
    output_builtin.new_state(new_segment_base.segment_index as usize, 0, true);
    exec_scopes.insert_value(vars::OUTPUT_BUILTIN_STATE, output_builtin_state);

    Ok(())
}

/// Implements
/// %{
///     from starkware.cairo.bootloaders.simple_bootloader.objects import SimpleBootloaderInput
///     simple_bootloader_input = SimpleBootloaderInput.Schema().load(program_input)"
/// %}
/// ```
pub fn load_simple_bootloader_input(exec_scopes: &mut ExecutionScopes) -> Result<(), HintError> {
    // Load SIMPLE_BOOTLOADER_INPUT into the execution scope.
    let simple_bootloader_input: SimpleBootloaderInput = get_program_input_value(exec_scopes)?;
    exec_scopes.insert_value(SIMPLE_BOOTLOADER_INPUT, simple_bootloader_input);
    Ok(())
}

/// Implements hint: %{ BOOTLOADER_LOAD_TASK %}
///
/// Loads the [`BootloaderInput`] and its one task:
/// - Puts the input and the task in the execution scope.
/// - Writes the task's program segment at ids.program_segment_ptr, as `LOAD_PROGRAM_SEGMENT` does.
/// - Sets ids.task_output_start to a new segment for the task's output.
///
/// Fails unless the input has exactly one task, a program that:
/// - Is hashed with poseidon, as the bootloader hashes it.
/// - Takes the bootloader's builtins, since the bootloader passes it its own pointers.
pub fn load_bootloader_task(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let bootloader_input: BootloaderInput = get_program_input_value(exec_scopes)?;
    let tasks = &bootloader_input.simple_bootloader_input.tasks;
    let [task_spec] = tasks.as_slice() else {
        return Err(HintError::CustomHint(
            format!("The bootloader runs exactly one task, got {}.", tasks.len()).into(),
        ));
    };
    let task = task_spec.load_task().clone();
    if matches!(*task, Task::Pie(_)) || task_spec.program_hash_function != HashFunc::Poseidon {
        return Err(HintError::CustomHint(
            "The bootloader's task must be a program hashed with poseidon.".into(),
        ));
    }
    let task_builtins = task.get_builtins();
    if task_builtins != ALL_BUILTINS {
        return Err(HintError::CustomHint(
            format!(
                "The bootloader's task must take the bootloader's builtins, got {task_builtins:?}."
            )
            .into(),
        ));
    }
    exec_scopes.insert_value(vars::TASK, task);
    exec_scopes.insert_value(BOOTLOADER_INPUT, bootloader_input);

    load_program_hint(vm, exec_scopes, ids_data, ap_tracking)?;
    let task_output_start = vm.add_memory_segment();
    insert_value_from_var_name("task_output_start", task_output_start, vm, ids_data, ap_tracking)
}

/// Implements hint: %{ BOOTLOADER_CALL_TASK %}
///
/// Sets the task up for execution, as `execute_task`'s call hint does:
/// - Registers the task program's hints at its address.
/// - Points the output builtin at ids.task_output_start.
/// - Enters the task's scope with its program input.
pub fn setup_bootloader_task_for_execution(
    hint_processor: &mut BootloaderHintProcessor<'_>,
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<HintExtension, HintError> {
    let task_output_start = get_ptr_from_var_name("task_output_start", vm, ids_data, ap_tracking)?;
    setup_subtask_with_output(hint_processor, vm, exec_scopes, task_output_start)
}

/// Implements hint: %{ BOOTLOADER_EXIT_TASK %}
///
/// Exits the task's scope and restores the output builtin state that `BOOTLOADER_CALL_TASK` saved.
pub fn exit_bootloader_task(
    hint_processor: &mut BootloaderHintProcessor<'_>,
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
) -> Result<HintExtension, HintError> {
    exit_scope(exec_scopes)?;
    hint_processor.despawn_subtask();
    let output_builtin_state: Option<OutputBuiltinState> =
        exec_scopes.get(vars::OUTPUT_RUNNER_DATA)?;
    let output_builtin_state = output_builtin_state.ok_or_else(|| {
        HintError::CustomHint("The bootloader's output builtin state was not saved.".into())
    })?;
    vm.get_output_builtin_mut()?.set_state(output_builtin_state);
    Ok(HintExtension::default())
}

/// Implements
/// # Restore the bootloader's output builtin state.
/// output_builtin.set_state(output_builtin_state)
pub fn restore_bootloader_output(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
) -> Result<(), HintError> {
    let output_builtin_state: OutputBuiltinState = exec_scopes.get(vars::OUTPUT_BUILTIN_STATE)?;
    vm.get_output_builtin_mut()?.set_state(output_builtin_state);

    Ok(())
}

/// Implements hint: %{ FOLD_TREE_BOOTLOADER_LOAD_INPUT %}
///
/// Loads the [`FoldTreeBootloaderInput`]:
/// - Puts the input in the execution scope, with a simple bootloader input over its verifier task
///   for `run_simple_bootloader`.
/// - Writes the unpacker config at ids.config, laid out as `FoldTreeUnpackerConfig` in
///   `fold_tree_unpack.cairo`: each circuit hash list as its length and a pointer to its flattened
///   words, then the root circuit hash.
pub fn load_fold_tree_bootloader_input(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let input: FoldTreeBootloaderInput = get_program_input_value(exec_scopes)?;
    let config = &input.unpacker_config;

    let multiverifier_hashes_ptr = load_digests_segment(vm, &config.multiverifier_hashes)?;
    let leaf_verifier_hashes_ptr = load_digests_segment(vm, &config.leaf_verifier_hashes)?;
    let config_base = vm.add_memory_segment();
    vm.load_data(
        config_base,
        &[
            MaybeRelocatable::from(FieldElement252::from(config.multiverifier_hashes.len())),
            multiverifier_hashes_ptr,
            MaybeRelocatable::from(FieldElement252::from(config.leaf_verifier_hashes.len())),
            leaf_verifier_hashes_ptr,
            MaybeRelocatable::from(config.root_circuit_hash),
        ],
    )
    .map_err(HintError::Memory)?;
    insert_value_from_var_name("config", config_base, vm, ids_data, ap_tracking)?;
    // `run_simple_bootloader` reads the tasks alone. The path and `single_page` are read by the
    // simple bootloader program's own closing hint, which the fold tree bootloader does not have.
    // TODO(yairv): Consider putting only the tasks in the execution scope, so that callers of
    // `run_simple_bootloader` need not build a `SimpleBootloaderInput`.
    let simple_bootloader_input = SimpleBootloaderInput {
        tasks: vec![input.verifier_task.clone()],
        fact_topologies_path: None,
        single_page: true,
    };
    exec_scopes.insert_value(SIMPLE_BOOTLOADER_INPUT, simple_bootloader_input);
    exec_scopes.insert_value(vars::FOLD_TREE_BOOTLOADER_INPUT, input);
    Ok(())
}

/// The size of the fold tree bootloader's config, which opens its output.
const FOLD_TREE_BOOTLOADER_CONFIG_SIZE: usize = 1;

/// Implements hint: %{ FOLD_TREE_UNPACKER_SETUP %}
///
/// Prepares the walk over the input's packed tree:
/// - Writes the leaf count and then the leaf task outputs after the config at ids.output_ptr, which
///   the program writes itself. Each task output is `[size, program_hash, output...]`, and they are
///   in leaf order.
/// - Enters the packed root's scope for the `CIRCUIT_UNPACK_*` hints. The fold tree bootloader's
///   `CIRCUIT_UNPACK_EXIT_SCOPE` exits it.
pub fn setup_fold_tree_unpack(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let input: &FoldTreeBootloaderInput = exec_scopes.get_ref(vars::FOLD_TREE_BOOTLOADER_INPUT)?;

    let preimages = input.packed_tree.leaf_preimages().map_err(|reason| {
        HintError::CustomHint(format!("Malformed packed tree: {reason}.").into())
    })?;
    // The leaf count, then each leaf's task output.
    let mut tasks_output: Vec<MaybeRelocatable> =
        vec![FieldElement252::from(preimages.len()).into()];
    for preimage in preimages {
        tasks_output.push(FieldElement252::from(preimage.len() + 1).into());
        tasks_output.extend(preimage.iter().map(|felt| MaybeRelocatable::from(*felt)));
    }

    let output_ptr = get_ptr_from_var_name("output_ptr", vm, ids_data, ap_tracking)?;
    vm.load_data((output_ptr + FOLD_TREE_BOOTLOADER_CONFIG_SIZE)?, &tasks_output)
        .map_err(HintError::Memory)?;

    let packed_tree = input.packed_tree.clone();
    enter_node_scope(exec_scopes, packed_tree);
    Ok(())
}

/// Implements hint: %{ BOOTLOADER_COMPUTE_FACT_TOPOLOGIES %}
///
/// Sets the output's pages by the input's fact topologies, one per task listed in the output:
/// - Checks the topologies against the tasks' outputs, which follow the task count at
///   ids.output_ptr.
/// - Configures the output builtin's pages by them.
/// - Dumps them to `fact_topologies_path` if set.
pub fn compute_and_configure_fact_topologies(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let bootloader_input: &BootloaderInput = exec_scopes.get_ref(vars::BOOTLOADER_INPUT)?;
    let fact_topologies = &bootloader_input.fact_topologies;
    // ids.output_ptr is at the task count, and the tasks' outputs follow it.
    let output_ptr = get_ptr_from_var_name("output_ptr", vm, ids_data, ap_tracking)?;
    let mut tasks_output = (output_ptr + 1_usize)?;

    check_fact_topologies_match_tasks(vm, tasks_output, fact_topologies)?;
    configure_fact_topologies(fact_topologies, &mut tasks_output, vm.get_output_builtin_mut()?)
        .map_err(Into::<HintError>::into)?;

    if let Some(path) = &bootloader_input.simple_bootloader_input.fact_topologies_path {
        write_to_fact_topologies_file(path.as_path(), fact_topologies)
            .map_err(Into::<HintError>::into)?;
    }

    Ok(())
}

/// Checks that `fact_topologies` describe the task outputs at `tasks_output`, which follow their
/// count: one topology per task, each covering exactly its task's output, the task's words after
/// its size and program hash. A topology that does not would register a fact other than its job's.
fn check_fact_topologies_match_tasks(
    vm: &VirtualMachine,
    tasks_output: Relocatable,
    fact_topologies: &[FactTopology],
) -> Result<(), HintError> {
    let n_tasks = vm.get_integer((tasks_output - 1)?)?;
    if *n_tasks != FieldElement252::from(fact_topologies.len()) {
        return Err(HintError::CustomHint(
            format!(
                "The bootloader output {} tasks but has {} fact topologies.",
                n_tasks.as_ref(),
                fact_topologies.len()
            )
            .into(),
        ));
    }
    let mut task_output = tasks_output;
    for (index, fact_topology) in fact_topologies.iter().enumerate() {
        let size = vm.get_integer(task_output)?;
        let output_size =
            size.to_usize().and_then(|size| size.checked_sub(2)).ok_or_else(|| {
                HintError::CustomHint(format!("Task {index} has size {size}.").into())
            })?;
        if fact_topology.get_output_size() != output_size {
            return Err(HintError::CustomHint(
                format!(
                    "Task {index}'s fact topology covers {} words; its output has {output_size}.",
                    fact_topology.get_output_size()
                )
                .into(),
            ));
        }
        task_output = (task_output + (output_size + 2))?;
    }
    Ok(())
}

/// Implements:
/// # Dump fact topologies to a json file.
/// from starkware.cairo.bootloaders.simple_bootloader.utils import (
///    configure_fact_topologies,
///    write_to_fact_topologies_file,
/// )
///
/// # The task-related output is prefixed by a single word that contains the number of tasks.
/// tasks_output_start = output_builtin.base + 1
///
/// if not simple_bootloader_input.single_page:
///    # Configure the memory pages in the output builtin, based on fact_topologies.
///    configure_fact_topologies(
///        fact_topologies=fact_topologies, output_start=tasks_output_start,
///        output_builtin=output_builtin,
///    )
///
/// if simple_bootloader_input.fact_topologies_path is not None:
///    write_to_fact_topologies_file(
///        fact_topologies_path=simple_bootloader_input.fact_topologies_path,
///        fact_topologies=fact_topologies,
///    )
pub fn compute_and_configure_fact_topologies_simple(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
) -> Result<(), HintError> {
    let output_builtin = vm.get_output_builtin_mut()?;
    let mut tasks_output_start =
        Relocatable { segment_index: output_builtin.base() as isize, offset: 1 };
    let simple_bootloader_input: &SimpleBootloaderInput =
        exec_scopes.get_ref(vars::SIMPLE_BOOTLOADER_INPUT)?;
    let fact_topologies: Vec<FactTopology> = exec_scopes.get(vars::FACT_TOPOLOGIES)?;

    if !simple_bootloader_input.single_page {
        configure_fact_topologies(&fact_topologies, &mut tasks_output_start, output_builtin)?;
    }

    if let Some(path) = &simple_bootloader_input.fact_topologies_path {
        write_to_fact_topologies_file(path.as_path(), &fact_topologies)
            .map_err(Into::<HintError>::into)?;
    }

    Ok(())
}

// Implements hint:
// %{
// # Sanity check.
// assert ids.program_address == program_address"
// %}
pub fn assert_program_address(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let ids_program_address =
        get_ptr_from_var_name(vars::PROGRAM_ADDRESS, vm, ids_data, ap_tracking)?;
    let program_address: Relocatable = exec_scopes.get(vars::PROGRAM_ADDRESS)?;

    if ids_program_address != program_address {
        return Err(HintError::CustomHint(
            "program address is incorrect".to_string().into_boxed_str(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::any::Any;
    use std::collections::BTreeMap;
    use std::ops::Add;

    use cairo_vm::any_box;
    use cairo_vm::hint_processor::builtin_hint_processor::builtin_hint_processor_definition::HintProcessorData;
    use cairo_vm::hint_processor::builtin_hint_processor::hint_utils::get_maybe_relocatable_from_var_name;
    use cairo_vm::hint_processor::hint_processor_definition::HintProcessorLogic;
    use cairo_vm::vm::runners::builtin_runner::{
        BuiltinRunner, OutputBuiltinRunner, OutputBuiltinState,
    };
    use cairo_vm::vm::runners::cairo_pie::PublicMemoryPage;
    use leaf_proof_format::{DigestHex, N_DIGEST_WORDS, PackedNode};
    use rstest::{fixture, rstest};

    use super::*;
    use crate::hints::codes::*;
    use crate::hints::hint_processors::MinimalBootloaderHintProcessor;
    use crate::hints::types::{FoldTreeUnpackerConfig, SimpleBootloaderInput};
    use crate::hints::utils::gen_arg;
    use crate::test_utils::{fill_ids_data_for_test, prepare_non_continuous_ids_data_for_test};
    use crate::{PROGRAM_INPUT, ProgramInput};

    fn sample_digest(seed: u32) -> [u32; N_DIGEST_WORDS] {
        std::array::from_fn(|i| seed + i as u32)
    }

    fn leaf(preimage: &[FieldElement252]) -> PackedNode {
        PackedNode::leaf(DigestHex(sample_digest(20)), preimage.to_vec())
    }

    fn fold(subtasks: Vec<PackedNode>) -> PackedNode {
        PackedNode::Composite { circuit_hash: DigestHex(sample_digest(10)), subtasks }
    }

    /// A three-leaf tree, a fold of two leaves and a carried third.
    fn sample_fold_tree() -> PackedNode {
        fold(vec![
            fold(vec![
                leaf(&[
                    FieldElement252::from(7),
                    FieldElement252::from(11),
                    FieldElement252::from(13),
                ]),
                leaf(&[FieldElement252::from(7), FieldElement252::from(17)]),
            ]),
            leaf(&[
                FieldElement252::from(7),
                FieldElement252::from(19),
                FieldElement252::from(23),
                FieldElement252::from(29),
            ]),
        ])
    }

    /// The three-leaf tree's leaf task outputs, `[size, program_hash, output...]` per leaf.
    const SAMPLE_TASK_OUTPUTS: [u64; 12] = [4, 7, 11, 13, 3, 7, 17, 5, 7, 19, 23, 29];

    /// The three-leaf tree's leaves' topologies.
    fn sample_fact_topologies() -> Vec<FactTopology> {
        vec![
            FactTopology::trivial(2),
            FactTopology::trivial(1),
            FactTopology { tree_structure: vec![2, 1, 0, 2], page_sizes: vec![1, 2] },
        ]
    }

    /// An input with the three-leaf tree's topologies (the tasks are irrelevant to the hints under
    /// test).
    #[fixture]
    fn bootloader_input() -> BootloaderInput {
        BootloaderInput {
            simple_bootloader_input: SimpleBootloaderInput {
                fact_topologies_path: None,
                single_page: false,
                tasks: vec![],
            },
            fact_topologies: sample_fact_topologies(),
        }
    }

    /// A task of the test program `program` as the Python side dumps it.
    fn program_task(program: &str, program_hash_function: &str) -> serde_json::Value {
        serde_json::json!({
            "type": "RunProgramTask",
            "path": format!(
                "{}/resources/compiled_programs/test_programs/{program}_compiled.json",
                env!("CARGO_MANIFEST_DIR")
            ),
            "program_hash_function": program_hash_function,
        })
    }

    /// A task the bootloader accepts: a program with the bootloader's builtins, hashed with
    /// poseidon.
    fn bootloader_task() -> serde_json::Value {
        program_task("builtin_usage_all_cairo", "poseidon")
    }

    /// The fold tree bootloader's input over the three-leaf tree (the verifier task is irrelevant
    /// to the hints under test).
    #[fixture]
    fn fold_tree_bootloader_input() -> FoldTreeBootloaderInput {
        FoldTreeBootloaderInput {
            verifier_task: serde_json::from_value(bootloader_task()).unwrap(),
            unpacker_config: FoldTreeUnpackerConfig {
                multiverifier_hashes: vec![DigestHex(sample_digest(10))],
                leaf_verifier_hashes: vec![
                    DigestHex(sample_digest(20)),
                    DigestHex(sample_digest(30)),
                ],
                root_circuit_hash: FieldElement252::from(5678),
            },
            packed_tree: sample_fold_tree(),
        }
    }

    /// A VM with the program and execution segments and fp/ap past `names.len()` ids slots.
    fn vm_with_ids(names: &[&str]) -> (VirtualMachine, HashMap<String, HintReference>, ApTracking) {
        let mut vm = VirtualMachine::new(false, false);
        vm.add_memory_segment();
        vm.add_memory_segment();
        vm.set_fp(names.len());
        vm.set_ap(names.len());
        (vm, fill_ids_data_for_test(names), ApTracking::new())
    }

    #[rstest]
    fn test_prepare_simple_bootloader_output_segment(bootloader_input: BootloaderInput) {
        // Tests that after running prepare_simple_bootloader_output_segment,
        // the VM has a new output segment and the output builtin state is updated correctly.
        // The VM should have an output builtin with a new segment for the bootloader output,
        // and it should be accessible from the program IDs.
        let mut vm = VirtualMachine::new(false, false);
        vm.segments.add();
        vm.set_fp(1);

        let mut output_builtin = OutputBuiltinRunner::new(true);
        output_builtin.initialize_segments(&mut vm.segments);
        vm.builtin_runners.push(BuiltinRunner::Output(output_builtin.clone()));

        let mut exec_scopes = ExecutionScopes::new();
        let ids_data = fill_ids_data_for_test(&["simple_bootloader_output_start"]);
        let ap_tracking = ApTracking::new();

        exec_scopes.insert_value(vars::BOOTLOADER_INPUT, bootloader_input);
        prepare_simple_bootloader_output_segment(
            &mut vm,
            &mut exec_scopes,
            &ids_data,
            &ap_tracking,
        )
        .expect("Hint failed unexpectedly");

        let current_output_builtin =
            vm.get_output_builtin_mut().expect("The VM should have an output builtin").clone();
        let stored_output_builtin: OutputBuiltinState = exec_scopes
            .get(vars::OUTPUT_BUILTIN_STATE)
            .expect("The output builtin is not stored in the execution scope as expected");

        // Check the content of the stored output builtin
        assert_ne!(current_output_builtin.base(), stored_output_builtin.base);
        assert_eq!(stored_output_builtin.base, output_builtin.base());

        let simple_bootloader_output_start = get_maybe_relocatable_from_var_name(
            "simple_bootloader_output_start",
            &vm,
            &ids_data,
            &ap_tracking,
        )
        .expect("Simple bootloader output start not accessible from program IDs");
        assert!(matches!(simple_bootloader_output_start,
            MaybeRelocatable::RelocatableValue(relocatable) if relocatable.segment_index ==
            current_output_builtin.base() as isize));
    }

    #[test]
    fn test_prepare_simple_bootloader_output_segment_missing_input() {
        // Tests that prepare_simple_bootloader_output_segment fails when the bootloader input
        // variable is not set in the execution scopes.
        let mut vm = VirtualMachine::new(false, false);
        let mut exec_scopes = ExecutionScopes::new();
        let ids_data = HashMap::<String, HintReference>::new();
        let ap_tracking = ApTracking::default();

        let result = prepare_simple_bootloader_output_segment(
            &mut vm,
            &mut exec_scopes,
            &ids_data,
            &ap_tracking,
        );
        let hint_error =
            result.expect_err("Hint should fail, the bootloader input variable is not set");

        // TODO(idanh): Below is the original assertion, check if should change the hint logic to
        // match this. assert!(
        //     matches!(hint_error, HintError::VariableNotInScopeError(s) if s ==
        //     vars::BOOTLOADER_INPUT.into())
        // );
        assert!(
            matches!(hint_error, HintError::UnknownIdentifier(s) if s == "simple_bootloader_output_start".into())
        );
    }

    #[test]
    fn test_restore_bootloader_output() {
        // Tests that restore_bootloader_output correctly restores the output builtin state
        // from the execution scopes.
        let mut vm = VirtualMachine::new(false, false);
        // The VM must have an existing output segment
        let output_segment = vm.add_memory_segment();
        let mut output_builtin_runner = OutputBuiltinRunner::new(true);
        let temp_output_builtin_state = OutputBuiltinState {
            base: output_segment.segment_index as usize,
            base_offset: 0,
            pages: Default::default(),
            attributes: Default::default(),
        };
        output_builtin_runner.set_state(temp_output_builtin_state);
        vm.builtin_runners = vec![output_builtin_runner.into()];

        let mut exec_scopes = ExecutionScopes::new();
        let new_segment = vm.add_memory_segment();
        let output_builtin_state = OutputBuiltinState {
            base: new_segment.segment_index as usize,
            base_offset: 0,
            pages: Default::default(),
            attributes: Default::default(),
        };
        exec_scopes.insert_value(vars::OUTPUT_BUILTIN_STATE, output_builtin_state.clone());

        restore_bootloader_output(&mut vm, &mut exec_scopes).expect("Error while executing hint");

        assert_eq!(vm.builtin_runners.len(), 1);
        match &vm.builtin_runners[0] {
            BuiltinRunner::Output(output_builtin) => {
                assert_eq!(output_builtin.base(), output_builtin_state.base);
                assert_eq!(output_builtin.base_offset, output_builtin_state.base_offset);
            }
            other => panic!("Expected an output builtin, found {other:?}"),
        }
    }

    /// The bootloader's task is loaded with a segment for its output, and checked as it is
    /// loaded: exactly one, a program hashed with poseidon that takes the bootloader's builtins.
    #[test]
    fn test_load_bootloader_task() {
        let input = serde_json::json!({
            "tasks": [bootloader_task()],
            "fact_topologies_path": null,
            "single_page": false,
            "fact_topologies": serde_json::to_value(sample_fact_topologies()).unwrap(),
        });
        // ids.program_header is the program segment pointer, cast.
        let ids_data = prepare_non_continuous_ids_data_for_test(&[
            ("program_segment_ptr", -2),
            ("program_header", -2),
            ("task_output_start", -1),
        ]);
        let ap_tracking = ApTracking::new();
        let load = |input: &serde_json::Value| {
            let mut vm = VirtualMachine::new(false, false);
            vm.add_memory_segment();
            vm.add_memory_segment();
            vm.set_fp(2);
            let mut exec_scopes = ExecutionScopes::new();
            exec_scopes.insert_value(PROGRAM_INPUT, ProgramInput::Json(input.to_string()));
            load_bootloader_task(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking)
                .map(|()| (vm, exec_scopes))
        };

        let (vm, exec_scopes) = load(&input).unwrap();
        let loaded: BootloaderInput = exec_scopes.get(vars::BOOTLOADER_INPUT).unwrap();
        assert_eq!(loaded.fact_topologies, sample_fact_topologies());
        assert!(exec_scopes.get_ref::<std::rc::Rc<Task>>(vars::TASK).is_ok());
        // The program segment opens with the length of the data after it, and the code follows
        // the header: the four fixed fields and the program's builtins.
        let program_segment =
            get_ptr_from_var_name("program_segment_ptr", &vm, &ids_data, &ap_tracking).unwrap();
        let program_address: Relocatable = exec_scopes.get(vars::PROGRAM_ADDRESS).unwrap();
        assert_eq!(program_address, (program_segment + (4 + ALL_BUILTINS.len())).unwrap());
        let data_length = vm.get_integer(program_segment).unwrap().to_usize().unwrap();
        assert_eq!(
            vm.get_segment_size(program_segment.segment_index as usize),
            Some(data_length + 1)
        );
        // The task's output segment is new and empty.
        let task_output_start =
            get_ptr_from_var_name("task_output_start", &vm, &ids_data, &ap_tracking).unwrap();
        assert_ne!(task_output_start.segment_index, program_segment.segment_index);
        assert_eq!(task_output_start.offset, 0);
        assert!(vm.get_maybe(&task_output_start).is_none());

        for n_tasks in [0, 2] {
            let mut input = input.clone();
            input["tasks"] = serde_json::json!(vec![bootloader_task(); n_tasks]);
            let error = load(&input).map(|_| ()).unwrap_err();
            assert!(error.to_string().contains("exactly one task"), "{error}");
        }
        for program_hash_function in ["pedersen", "blake"] {
            let mut input = input.clone();
            input["tasks"] =
                serde_json::json!([program_task("builtin_usage_all_cairo", program_hash_function)]);
            let error = load(&input).map(|_| ()).unwrap_err();
            assert!(error.to_string().contains("hashed with poseidon"), "{error}");
        }
        // The fibonacci program takes the output builtin alone.
        let mut input = input.clone();
        input["tasks"] = serde_json::json!([program_task("fibonacci", "poseidon")]);
        let error = load(&input).map(|_| ()).unwrap_err();
        assert!(error.to_string().contains("the bootloader's builtins"), "{error}");
    }

    /// The call hint points the output builtin at the task's output segment and enters the task's
    /// scope. The exit hint undoes both.
    #[test]
    fn test_call_and_exit_bootloader_task() {
        let input = serde_json::json!({
            "tasks": [bootloader_task()],
            "fact_topologies_path": null,
            "single_page": false,
            "fact_topologies": [],
        });
        let ids_data = prepare_non_continuous_ids_data_for_test(&[
            ("program_segment_ptr", -2),
            ("program_header", -2),
            ("task_output_start", -1),
        ]);
        let ap_tracking = ApTracking::new();
        let mut vm = VirtualMachine::new(false, false);
        vm.add_memory_segment();
        vm.add_memory_segment();
        vm.set_fp(2);
        let mut output_builtin = OutputBuiltinRunner::new(true);
        output_builtin.initialize_segments(&mut vm.segments);
        let bootloader_output_base = output_builtin.base();
        vm.builtin_runners.push(BuiltinRunner::Output(output_builtin));
        let mut exec_scopes = ExecutionScopes::new();
        exec_scopes.insert_value(PROGRAM_INPUT, ProgramInput::Json(input.to_string()));
        load_bootloader_task(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking).unwrap();
        let task_output_start =
            get_ptr_from_var_name("task_output_start", &vm, &ids_data, &ap_tracking).unwrap();

        let mut hint_processor = BootloaderHintProcessor::new(None);
        setup_bootloader_task_for_execution(
            &mut hint_processor,
            &mut vm,
            &mut exec_scopes,
            &ids_data,
            &ap_tracking,
        )
        .unwrap();
        assert_eq!(
            vm.get_output_builtin_mut().unwrap().base(),
            task_output_start.segment_index as usize
        );
        assert_eq!(exec_scopes.data.len(), 2);
        assert_eq!(hint_processor.subtask_cairo1_hint_processor_stack.len(), 1);

        exit_bootloader_task(&mut hint_processor, &mut vm, &mut exec_scopes).unwrap();
        assert_eq!(vm.get_output_builtin_mut().unwrap().base(), bootloader_output_base);
        assert_eq!(exec_scopes.data.len(), 1);
        assert!(hint_processor.subtask_cairo1_hint_processor_stack.is_empty());
    }

    #[rstest]
    fn test_load_fold_tree_bootloader_input(fold_tree_bootloader_input: FoldTreeBootloaderInput) {
        // ids.config = { multiverifier_hashes: { n_hashes, hashes }, leaf_verifier_hashes:
        // { n_hashes, hashes }, root_circuit_hash }, each list flattened to words.
        let config = fold_tree_bootloader_input.unpacker_config.clone();
        let input = serde_json::json!({
            "verifier_task": bootloader_task(),
            "unpacker_config": serde_json::to_value(&config).unwrap(),
            "packed_tree": serde_json::to_value(&fold_tree_bootloader_input.packed_tree).unwrap(),
        });
        let (mut vm, ids_data, ap_tracking) = vm_with_ids(&["config"]);
        let mut exec_scopes = ExecutionScopes::new();
        exec_scopes.insert_value(PROGRAM_INPUT, ProgramInput::Json(input.to_string()));

        load_fold_tree_bootloader_input(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking)
            .expect("Hint failed unexpectedly");

        let loaded: FoldTreeBootloaderInput =
            exec_scopes.get(vars::FOLD_TREE_BOOTLOADER_INPUT).unwrap();
        assert_eq!(loaded.unpacker_config, config);
        assert_eq!(loaded.packed_tree, fold_tree_bootloader_input.packed_tree);
        // The simple bootloader runs the verifier task alone.
        let simple_bootloader_input: SimpleBootloaderInput =
            exec_scopes.get(vars::SIMPLE_BOOTLOADER_INPUT).unwrap();
        assert_eq!(simple_bootloader_input.tasks, [loaded.verifier_task]);
        let config_ptr = get_ptr_from_var_name("config", &vm, &ids_data, &ap_tracking).unwrap();
        assert_eq!(
            *vm.get_integer((config_ptr + 4u32).unwrap()).unwrap(),
            config.root_circuit_hash
        );
        for (offset, hashes) in
            [(0u32, &config.multiverifier_hashes), (2, &config.leaf_verifier_hashes)]
        {
            assert_eq!(
                *vm.get_integer((config_ptr + offset).unwrap()).unwrap(),
                FieldElement252::from(hashes.len())
            );
            let words_ptr = vm.get_relocatable((config_ptr + (offset + 1)).unwrap()).unwrap();
            let words: Vec<FieldElement252> = vm
                .get_integer_range(words_ptr, hashes.len() * N_DIGEST_WORDS)
                .unwrap()
                .into_iter()
                .map(|f| *f.as_ref())
                .collect();
            let expected: Vec<FieldElement252> =
                hashes.iter().flat_map(|hash| hash.0).map(FieldElement252::from).collect();
            assert_eq!(words, expected, "list at config offset {offset} mismatch");
        }
    }

    #[rstest]
    fn test_gen_arg() {
        // Tests that gen_arg correctly generates a segment with the provided arguments.
        // It should create a new segment and store the arguments in it.
        // Tests both simple and nested arguments.
        let mut vm = VirtualMachine::new(false, false);

        let nested_args: Vec<Box<dyn Any>> =
            vec![Box::new(MaybeRelocatable::from(128)), Box::new(MaybeRelocatable::from(42))];

        let args: Vec<Box<dyn Any>> = vec![
            Box::new(MaybeRelocatable::from(1001)),
            Box::new(MaybeRelocatable::from(2048)),
            Box::new(nested_args),
        ];

        let args_base: Relocatable = gen_arg(&mut vm, &args).expect("gen_args failed unexpectedly");

        let values =
            vm.segments.memory.get_integer_range(args_base, 2).expect("Loading values failed");

        assert_eq!(*values[0], 1001.into());
        assert_eq!(*values[1], 2048.into());

        let nested_args_address: Relocatable = args_base.add(2i32).unwrap();
        let nested_args_base = vm
            .segments
            .memory
            .get_relocatable(nested_args_address)
            .expect("Nested vector should be here");

        let nested_values = vm
            .segments
            .memory
            .get_integer_range(nested_args_base, 2)
            .expect("Loading nested values failed");

        assert_eq!(*nested_values[0], 128.into());
        assert_eq!(*nested_values[1], 42.into());
    }

    #[rstest]
    fn test_setup_fold_tree_unpack(fold_tree_bootloader_input: FoldTreeBootloaderInput) {
        let (mut vm, ids_data, ap_tracking) = vm_with_ids(&["output_ptr"]);
        let output_ptr = vm.add_memory_segment();
        insert_value_from_var_name("output_ptr", output_ptr, &mut vm, &ids_data, &ap_tracking)
            .unwrap();
        let mut exec_scopes = ExecutionScopes::new();
        exec_scopes.insert_value(vars::FOLD_TREE_BOOTLOADER_INPUT, fold_tree_bootloader_input);

        setup_fold_tree_unpack(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking).unwrap();

        // The config is left for the program to write.
        assert!(vm.get_maybe(&output_ptr).is_none());
        // The leaf count and the task outputs follow it, in leaf order.
        let expected: Vec<FieldElement252> =
            [3].into_iter().chain(SAMPLE_TASK_OUTPUTS).map(FieldElement252::from).collect();
        let tasks_output: Vec<FieldElement252> = vm
            .get_integer_range(
                (output_ptr + FOLD_TREE_BOOTLOADER_CONFIG_SIZE).unwrap(),
                expected.len(),
            )
            .unwrap()
            .into_iter()
            .map(|f| *f.as_ref())
            .collect();
        assert_eq!(tasks_output, expected);
        // The walk's hints find the packed root in the entered scope.
        assert_eq!(exec_scopes.data.len(), 2);
        assert_eq!(*exec_scopes.get_ref::<PackedNode>(vars::NODE).unwrap(), sample_fold_tree());
    }

    /// A VM whose output holds a config felt and `n_tasks`, then the three-leaf tree's task
    /// outputs, with ids.output_ptr at the task count and scopes holding `bootloader_input`.
    fn vm_with_task_outputs(
        bootloader_input: BootloaderInput,
        n_tasks: usize,
    ) -> (VirtualMachine, ExecutionScopes, HashMap<String, HintReference>, ApTracking) {
        let (mut vm, ids_data, ap_tracking) = vm_with_ids(&["output_ptr"]);
        let mut output_builtin = OutputBuiltinRunner::new(true);
        output_builtin.initialize_segments(&mut vm.segments);
        vm.builtin_runners.push(BuiltinRunner::Output(output_builtin.clone()));

        let output_base = Relocatable { segment_index: output_builtin.base() as isize, offset: 0 };
        let config = 1234;
        let output: Vec<MaybeRelocatable> = [config, n_tasks as u64]
            .into_iter()
            .chain(SAMPLE_TASK_OUTPUTS)
            .map(|word| FieldElement252::from(word).into())
            .collect();
        vm.load_data(output_base, &output).unwrap();
        let task_count_ptr = (output_base + 1_usize).unwrap();
        insert_value_from_var_name("output_ptr", task_count_ptr, &mut vm, &ids_data, &ap_tracking)
            .unwrap();

        let mut exec_scopes = ExecutionScopes::new();
        exec_scopes.insert_value(vars::BOOTLOADER_INPUT, bootloader_input);
        (vm, exec_scopes, ids_data, ap_tracking)
    }

    #[rstest]
    fn test_compute_and_configure_fact_topologies(bootloader_input: BootloaderInput) {
        // The pages are the leaves' topologies, each output's two header words skipped before its
        // pages. The task outputs start after the config and the task count.
        let (mut vm, mut exec_scopes, ids_data, ap_tracking) =
            vm_with_task_outputs(bootloader_input, 3);

        compute_and_configure_fact_topologies(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking)
            .expect("Hint failed unexpectedly");

        assert_eq!(
            vm.get_output_builtin_mut().unwrap().get_state().pages,
            BTreeMap::from([
                (1, PublicMemoryPage { start: 4, size: 2 }),
                (2, PublicMemoryPage { start: 8, size: 1 }),
                (3, PublicMemoryPage { start: 11, size: 1 }),
                (4, PublicMemoryPage { start: 12, size: 2 }),
            ])
        );
    }

    /// The topologies must match the task outputs in count, each covering its task's output.
    #[rstest]
    fn test_compute_and_configure_fact_topologies_checks_tasks(
        mut bootloader_input: BootloaderInput,
    ) {
        let (mut vm, mut exec_scopes, ids_data, ap_tracking) =
            vm_with_task_outputs(bootloader_input.clone(), 2);
        let error = compute_and_configure_fact_topologies(
            &mut vm,
            &mut exec_scopes,
            &ids_data,
            &ap_tracking,
        )
        .unwrap_err();
        assert!(error.to_string().contains("output 2 tasks but has 3 fact topologies"), "{error}");

        bootloader_input.fact_topologies[1] = FactTopology::trivial(2);
        let (mut vm, mut exec_scopes, ids_data, ap_tracking) =
            vm_with_task_outputs(bootloader_input, 3);
        let error = compute_and_configure_fact_topologies(
            &mut vm,
            &mut exec_scopes,
            &ids_data,
            &ap_tracking,
        )
        .unwrap_err();
        assert!(error.to_string().contains("Task 1's fact topology covers 2 words"), "{error}");
    }

    #[rstest]
    #[case(false)]
    #[case(true)]
    fn test_assert_program_address(#[case] expect_fail: bool) {
        // Tests that assert_program_address correctly checks the program address
        // and returns an error if the program address is incorrect.
        let mut vm: VirtualMachine = VirtualMachine::new(false, false);
        vm.segments.add();
        vm.segments.add();
        vm.set_fp(2);

        let ids_data = fill_ids_data_for_test(&["program_address"]);
        let ap_tracking = ApTracking::new();

        let mut ptr = Relocatable { segment_index: 42, offset: 42 };
        let _ = insert_value_from_var_name(
            vars::PROGRAM_ADDRESS,
            ptr,
            &mut vm,
            &ids_data,
            &ap_tracking,
        )
        .map_err(|e| panic!("could not insert var: {e}"));

        if expect_fail {
            ptr = Relocatable { segment_index: 1, offset: 1 };
        }

        let mut exec_scopes = ExecutionScopes::new();
        exec_scopes.insert_box(vars::PROGRAM_ADDRESS, any_box!(ptr));

        let hint_data = HintProcessorData::new_default(
            String::from(EXECUTE_TASK_ASSERT_PROGRAM_ADDRESS),
            ids_data.clone(),
        );
        let mut hint_processor = MinimalBootloaderHintProcessor::new();

        let result = hint_processor.execute_hint(&mut vm, &mut exec_scopes, &any_box!(hint_data));

        match result {
            Ok(_) => assert!(!expect_fail),
            Err(HintError::CustomHint(e)) => {
                assert!(expect_fail);
                assert_eq!(e.as_ref(), "program address is incorrect");
            }
            _ => panic!("result not recognized"),
        }
    }
}
