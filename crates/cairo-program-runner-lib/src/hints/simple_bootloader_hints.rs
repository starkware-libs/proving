use std::collections::HashMap;
use std::path::PathBuf;

use cairo_vm::hint_processor::builtin_hint_processor::hint_utils::{
    get_constant_from_var_name, get_integer_from_var_name, get_ptr_from_var_name,
    get_relocatable_from_var_name, insert_value_from_var_name, insert_value_into_ap,
};
use cairo_vm::hint_processor::hint_processor_definition::HintReference;
use cairo_vm::serde::deserialize_program::ApTracking;
use cairo_vm::types::exec_scope::ExecutionScopes;
use cairo_vm::types::relocatable::{MaybeRelocatable, Relocatable};
use cairo_vm::vm::errors::hint_errors::HintError;
use cairo_vm::vm::runners::builtin_runner::{
    EcOpBuiltinRunner, KeccakBuiltinRunner, SignatureBuiltinRunner,
};
use cairo_vm::vm::vm_core::VirtualMachine;
use num_bigint::BigUint;
use num_traits::ToPrimitive;
use starknet_types_core::felt::{Felt as FieldElement252, NonZeroFelt};

use super::types::HashFunc;
use crate::hints::fact_topologies::{FactTopology, write_to_fact_topologies_file};
use crate::hints::types::TaskSpec;
use crate::hints::vars;

/// Implements hint: SIMPLE_BOOTLOADER_SETUP_TASK_EXECUTION
///
/// Prepares `run_simple_bootloader` for its task:
/// - Sets `initial_task_range_check_ptr` to a new temporary segment.
/// - Initializes the `fact_topologies` hint variable to an empty array.
pub fn setup_task_execution(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let temp_segment = vm.add_temporary_segment();
    insert_value_from_var_name(
        "initial_task_range_check_ptr",
        temp_segment,
        vm,
        ids_data,
        ap_tracking,
    )?;
    exec_scopes.insert_value(vars::FACT_TOPOLOGIES, Vec::<FactTopology>::new());

    Ok(())
}

/// Puts the task that `run_simple_bootloader` executes, and its program hash function, in the
/// execution scope. Every program that calls `run_simple_bootloader` does it in its loading hint.
pub(super) fn insert_task(exec_scopes: &mut ExecutionScopes, task_spec: &TaskSpec) {
    exec_scopes.insert_value(vars::TASK, task_spec.load_task().clone());
    exec_scopes.insert_value(vars::PROGRAM_HASH_FUNCTION, task_spec.program_hash_function);
}

/// Implements %{ ids.num // 2 %}
/// (compiled to %{ memory[ap] = to_felt_or_relocatable(ids.num // 2) %}).
pub fn divide_num_by_2(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let felt = get_integer_from_var_name("num", vm, ids_data, ap_tracking)?;
    // Unwrapping is safe in this context, 2 != 0
    let two = NonZeroFelt::try_from(FieldElement252::from(2)).unwrap();
    let felt_divided_by_2 = felt.floor_div(&two);

    insert_value_into_ap(vm, felt_divided_by_2)?;

    Ok(())
}

// Implements hint: "memory[ap] = to_felt_or_relocatable(1 if task.program_hash_function else 0)"
// Note: The python code above is obsolete and we just use this hint code to map to the below
// function which implements the required logic.
pub fn program_hash_function_to_ap(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
) -> Result<(), HintError> {
    let program_hash_function: HashFunc = exec_scopes.get(vars::PROGRAM_HASH_FUNCTION)?;
    insert_value_into_ap(vm, program_hash_function as usize)
}

/// Implements hint: %{ SIMPLE_BOOTLOADER_SIMULATE_EC_OP %}
///
/// Sets ids.new_ec_op_ptr to the segment of a new simulated ec_op builtin runner.
pub fn simple_bootloader_simulate_ec_op(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let mut ec_op_runner = EcOpBuiltinRunner::new(Some(1), false);
    ec_op_runner.initialize_segments(&mut vm.segments);
    let new_ec_op_ptr = Relocatable { segment_index: ec_op_runner.base as isize, offset: 0 };
    insert_value_from_var_name("new_ec_op_ptr", new_ec_op_ptr, vm, ids_data, ap_tracking)?;
    vm.simulated_builtin_runners.push(ec_op_runner.into());

    Ok(())
}

/// Implements
/// curr_m = ids.m
/// for i in range(ids.M_MAX_BITS):
///     memory[ids.m_bit_unpacking + i] = curr_m % 2
///     curr_m = curr_m >> 1
pub fn simulate_ec_op_fill_mem_with_bits_of_m(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
    constants: &HashMap<String, FieldElement252>,
) -> Result<(), HintError> {
    let mut curr_m = get_integer_from_var_name("m", vm, ids_data, ap_tracking)?.to_biguint();
    let m_max_bits = get_constant_from_var_name("M_MAX_BITS", constants)?;
    let m_bit_unpacking = get_ptr_from_var_name("m_bit_unpacking", vm, ids_data, ap_tracking)?;
    (0..m_max_bits.to_usize().unwrap()).try_for_each(|i| {
        let bit = MaybeRelocatable::Int((&curr_m % 2u32).into());
        curr_m >>= 1;
        vm.insert_value((m_bit_unpacking + i)?, bit)
    })?;

    Ok(())
}

/// Implements hint: %{ SIMPLE_BOOTLOADER_SIMULATE_KECCAK %}
///
/// Sets ids.new_keccak_ptr to the segment of a new simulated keccak builtin runner.
pub fn simple_bootloader_simulate_keccak(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let mut keccak_runner = KeccakBuiltinRunner::new(Some(1), false);
    keccak_runner.initialize_segments(&mut vm.segments);
    let new_keccak_ptr = Relocatable { segment_index: keccak_runner.base as isize, offset: 0 };
    insert_value_from_var_name("new_keccak_ptr", new_keccak_ptr, vm, ids_data, ap_tracking)?;
    vm.simulated_builtin_runners.push(keccak_runner.into());

    Ok(())
}

/// Implements
/// full_num = ids.keccak_builtin_state.s0
/// full_num += (2**200) * ids.keccak_builtin_state.s1
/// full_num += (2**400) * ids.keccak_builtin_state.s2
/// full_num += (2**600) * ids.keccak_builtin_state.s3
/// full_num += (2**800) * ids.keccak_builtin_state.s4
/// full_num += (2**1000) * ids.keccak_builtin_state.s5
/// full_num += (2**1200) * ids.keccak_builtin_state.s6
/// full_num += (2**1400) * ids.keccak_builtin_state.s7
/// for i in range(25):
///     memory[ids.felt_array + i] = full_num % (2**64)
///     full_num = full_num >> 64
pub fn simulate_keccak_fill_mem_with_state(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let keccak_builtin_state_addr =
        get_relocatable_from_var_name("keccak_builtin_state", vm, ids_data, ap_tracking)?;
    let felt_array = get_ptr_from_var_name("felt_array", vm, ids_data, ap_tracking)?;
    let mut full_num = (0..8).try_fold(BigUint::ZERO, |acc, i| {
        let s = vm.get_integer((keccak_builtin_state_addr + i)?)?;
        Ok::<_, HintError>(acc + (s.to_biguint() << (i * 200)))
    })?;
    let modulo = BigUint::from(1u128 << 64);
    (0..25).try_for_each(|i| {
        let felt = MaybeRelocatable::Int((&full_num % &modulo).into());
        full_num >>= 64;
        vm.insert_value((felt_array + i)?, felt)
    })?;

    Ok(())
}

/// Implements hints of the form
/// ids.high{index}, ids.low{index} = divmod(memory[ids.felt_array + {index}], 256 ** {x})
/// Where {index} is a number in [3,6,9,12,15,18,21] and {x} is a number in [1,2,3,4,5,6,7]
pub fn simulate_keccak_calc_high_low(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
    index: usize,
) -> Result<(), HintError> {
    let felt_array = get_ptr_from_var_name("felt_array", vm, ids_data, ap_tracking)?;
    let felt = vm.get_integer((felt_array + index)?)?;
    let x = index / 3;
    let divisor = NonZeroFelt::try_from(FieldElement252::from(1u64 << (x * 8))).unwrap();
    let (high_felt, low_felt) = felt.div_rem(&divisor);
    insert_value_from_var_name(&format!("high{index}"), high_felt, vm, ids_data, ap_tracking)?;
    insert_value_from_var_name(&format!("low{index}"), low_felt, vm, ids_data, ap_tracking)?;

    Ok(())
}

/// Implements hint: %{ SIMPLE_BOOTLOADER_SIMULATE_ECDSA %}
///
/// Sets ids.new_ecdsa_ptr to the segment of a new simulated ecdsa builtin runner, which holds the
/// signatures and has the builtin's validation rule.
pub fn simple_bootloader_simulate_ecdsa(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let mut ecdsa_runner = SignatureBuiltinRunner::new(Some(1), false);
    ecdsa_runner.initialize_segments(&mut vm.segments);
    let new_ecdsa_ptr = Relocatable { segment_index: ecdsa_runner.base as isize, offset: 0 };
    insert_value_from_var_name("new_ecdsa_ptr", new_ecdsa_ptr, vm, ids_data, ap_tracking)?;
    ecdsa_runner.add_validation_rule(&mut vm.segments.memory);
    vm.simulated_builtin_runners.push(ecdsa_runner.into());
    Ok(())
}

/// Implements hint: %{ SIMULATE_ECDSA_GET_R_AND_S %}
///
/// Sets ids.r and ids.s to the signature the ecdsa builtin runner holds for the instance at
/// ids.start.
pub fn simulate_ecdsa_get_r_and_s(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let start = get_ptr_from_var_name("start", vm, ids_data, ap_tracking)?;
    let ecdsa_builtin = vm.get_signature_builtin()?;
    let (r, s) = {
        let signatures = ecdsa_builtin.signatures.borrow();
        let signature = signatures
            .get(&start)
            .ok_or_else(|| HintError::CustomHint("No signature found for start pointer.".into()))?;
        (signature.r, signature.s)
    };
    insert_value_from_var_name("r", r, vm, ids_data, ap_tracking)?;
    insert_value_from_var_name("s", s, vm, ids_data, ap_tracking)?;

    Ok(())
}

/// Implements
/// # ids.StarkCurve.ORDER is parsed as a negative number.
/// order = ids.StarkCurve.ORDER + PRIME
/// ids.w = pow(ids.signature_s, -1, order)
/// ids.wz = ids.w*ids.message % order
/// ids.wr = ids.w*ids.signature_r % order
pub fn simulate_ecdsa_compute_w_wr_wz(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
    constants: &HashMap<String, FieldElement252>,
) -> Result<(), HintError> {
    let order_const_id = "starkware.cairo.common.ec.StarkCurve.ORDER";
    let order = constants
        .get(order_const_id)
        .ok_or_else(|| HintError::MissingConstant(Box::new(order_const_id)))?;
    let order = &NonZeroFelt::from_felt_unchecked(*order);
    let s = get_integer_from_var_name("signature_s", vm, ids_data, ap_tracking)?;
    let r = get_integer_from_var_name("signature_r", vm, ids_data, ap_tracking)?;
    let message = get_integer_from_var_name("message", vm, ids_data, ap_tracking)?;
    let w = s.mod_inverse(order).unwrap();
    let wz = w.mul_mod(&message, order);
    let wr = w.mul_mod(&r, order);
    insert_value_from_var_name("w", w, vm, ids_data, ap_tracking)?;
    insert_value_from_var_name("wz", wz, vm, ids_data, ap_tracking)?;
    insert_value_from_var_name("wr", wr, vm, ids_data, ap_tracking)?;
    Ok(())
}

/// Implements
/// num = ids.num
/// memory[ids.res_96_felts] = num % (2**96)
/// memory[ids.res_96_felts+1] = (num>>96) % (2**96)
/// memory[ids.res_96_felts+2] = (num>>(2*96)) % (2**96)
pub fn simulate_ecdsa_fill_mem_with_felt_96_bit_limbs(
    vm: &mut VirtualMachine,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let num = get_integer_from_var_name("num", vm, ids_data, ap_tracking)?;
    let res_96_felts = get_ptr_from_var_name("res_96_felts", vm, ids_data, ap_tracking)?;
    let mut num = num.to_biguint();
    let modulo = BigUint::from(1u128 << 96);
    (0..3).try_for_each(|i| {
        let felt = MaybeRelocatable::Int((&num % &modulo).into());
        num >>= 96;
        vm.insert_value((res_96_felts + i)?, felt)
    })?;

    Ok(())
}

/// Implements hint: DUMP_INNER_TASK_FACT_TOPOLOGY
///
/// Writes the inner task's fact topology to `fact_topologies_path`, when set. For the hashing
/// simple-bootloader variants (the leaf simple bootloader), which run their task into a hashed
/// local segment and write only the output digest to the output builtin: the topology describes
/// the hashed segment, so there are no pages to configure.
pub fn dump_inner_task_fact_topology(exec_scopes: &mut ExecutionScopes) -> Result<(), HintError> {
    let fact_topologies: Vec<FactTopology> = exec_scopes.get(vars::FACT_TOPOLOGIES)?;
    if fact_topologies.len() != 1 {
        return Err(HintError::CustomHint(
            format!(
                "Expected exactly one inner-task fact topology; got {}.",
                fact_topologies.len()
            )
            .into_boxed_str(),
        ));
    }
    let fact_topologies_path: Option<PathBuf> = exec_scopes.get(vars::FACT_TOPOLOGIES_PATH)?;
    if let Some(path) = &fact_topologies_path {
        write_to_fact_topologies_file(path.as_path(), &fact_topologies)
            .map_err(Into::<HintError>::into)?;
    }
    Ok(())
}

#[cfg(test)]
mod setup_task_execution_tests {
    use cairo_vm::vm::vm_core::VirtualMachineConfig;

    use super::*;
    use crate::test_utils::fill_ids_data_for_test;

    #[test]
    fn test_setup_task_execution() {
        let mut vm = VirtualMachine::new(&VirtualMachineConfig::default());
        vm.add_memory_segment();
        vm.add_memory_segment();
        vm.set_fp(1);
        let ids_data = fill_ids_data_for_test(&["initial_task_range_check_ptr"]);
        let ap_tracking = ApTracking::new();
        let mut exec_scopes = ExecutionScopes::new();

        setup_task_execution(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking).unwrap();

        // The task's range checks start a temporary segment, which the program relocates later.
        let initial_task_range_check_ptr =
            get_ptr_from_var_name("initial_task_range_check_ptr", &vm, &ids_data, &ap_tracking)
                .unwrap();
        assert_eq!(initial_task_range_check_ptr, Relocatable::from((-1, 0)));
        let fact_topologies: Vec<FactTopology> = exec_scopes.get(vars::FACT_TOPOLOGIES).unwrap();
        assert!(fact_topologies.is_empty());
    }
}

#[cfg(test)]
mod dump_inner_task_fact_topology_tests {
    use super::*;

    fn scopes(
        fact_topologies_path: Option<PathBuf>,
        fact_topologies: Vec<FactTopology>,
    ) -> ExecutionScopes {
        let mut exec_scopes = ExecutionScopes::new();
        exec_scopes.insert_value(vars::FACT_TOPOLOGIES_PATH, fact_topologies_path);
        exec_scopes.insert_value(vars::FACT_TOPOLOGIES, fact_topologies);
        exec_scopes
    }

    #[test]
    fn test_dumps_the_inner_task_topology() {
        let dump_file = tempfile::NamedTempFile::new().expect("Failed to create temp file");
        let topology = FactTopology::trivial(5);
        let mut exec_scopes = scopes(Some(dump_file.path().to_path_buf()), vec![topology.clone()]);

        dump_inner_task_fact_topology(&mut exec_scopes).expect("Hint failed");

        let dumped: serde_json::Value =
            serde_json::from_reader(dump_file.reopen().expect("Failed to reopen temp file"))
                .expect("Failed to parse dumped file");
        let expected =
            serde_json::json!({ "fact_topologies": [serde_json::to_value(&topology).unwrap()] });
        assert_eq!(dumped, expected);
    }

    #[test]
    fn test_no_path_is_a_no_op() {
        let mut exec_scopes = scopes(None, vec![FactTopology::trivial(5)]);
        dump_inner_task_fact_topology(&mut exec_scopes).expect("Hint failed");
    }

    #[test]
    fn test_multiple_topologies_are_rejected() {
        let topologies = vec![FactTopology::trivial(5), FactTopology::trivial(7)];
        let mut exec_scopes = scopes(None, topologies);
        let err = dump_inner_task_fact_topology(&mut exec_scopes).unwrap_err();
        assert!(err.to_string().contains("exactly one"));
    }
}
