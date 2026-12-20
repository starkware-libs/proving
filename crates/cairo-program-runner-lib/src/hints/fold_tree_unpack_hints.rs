//! Hints of the fold tree unpacker
//! (`starkware/cairo/bootloaders/bootloader/fold_tree_unpack.cairo`).

use std::any::Any;
use std::collections::HashMap;

use cairo_vm::hint_processor::builtin_hint_processor::hint_utils::{
    get_ptr_from_var_name, insert_value_from_var_name,
};
use cairo_vm::hint_processor::hint_processor_definition::HintReference;
use cairo_vm::serde::deserialize_program::ApTracking;
use cairo_vm::types::exec_scope::ExecutionScopes;
use cairo_vm::vm::errors::hint_errors::HintError;
use cairo_vm::vm::vm_core::VirtualMachine;
use leaf_proof_format::{N_DIGEST_WORDS, PackedNode};
use num_traits::ToPrimitive;
use starknet_types_core::felt::Felt as FieldElement252;

use super::vars;

/// Enters a scope holding `node` as the fold tree's current node, which the `CIRCUIT_UNPACK_*`
/// hints read; the walk's `CIRCUIT_UNPACK_EXIT_SCOPE` balances it.
pub(super) fn enter_node_scope(exec_scopes: &mut ExecutionScopes, node: PackedNode) {
    let scope: HashMap<String, Box<dyn Any>> =
        HashMap::from([(vars::NODE.to_string(), Box::new(node) as Box<dyn Any>)]);
    exec_scopes.enter_scope(scope);
}

fn get_node(exec_scopes: &ExecutionScopes) -> Result<&PackedNode, HintError> {
    exec_scopes.get_ref::<PackedNode>(vars::NODE)
}

/// The subtasks list of a `Composite` node.
fn composite_subtasks(node: &PackedNode) -> Result<&Vec<PackedNode>, HintError> {
    match node {
        PackedNode::Composite { subtasks, .. } => Ok(subtasks),
        _ => Err(HintError::CustomHint("Packed node is not a Composite with subtasks.".into())),
    }
}

/// A leaf `Composite` holds its single `Plain` preimage reveal; an internal fold node holds its
/// two child `Composite`s, or one for a self-fold (the single-leaf tree's root pass).
fn node_is_leaf(node: &PackedNode) -> Result<bool, HintError> {
    let subtasks = composite_subtasks(node)?;
    match subtasks.as_slice() {
        [PackedNode::Plain { .. }] => Ok(true),
        [PackedNode::Composite { .. }] | [_, _] => Ok(false),
        subtasks => Err(HintError::CustomHint(
            format!(
                "Packed Composite node with unsupported number of subtasks: {}.",
                subtasks.len()
            )
            .into(),
        )),
    }
}

/// Implements hint: %{ CIRCUIT_UNPACK_SET_IS_LEAF %}
pub fn circuit_unpack_set_is_leaf(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let is_leaf = node_is_leaf(get_node(exec_scopes)?)?;
    insert_value_from_var_name(
        "is_leaf",
        FieldElement252::from(is_leaf as u64),
        vm,
        ids_data,
        ap_tracking,
    )
}

/// Implements hint: %{ CIRCUIT_UNPACK_SET_IS_SELF_FOLD %}
pub fn circuit_unpack_set_is_self_fold(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let is_self_fold = matches!(
        composite_subtasks(get_node(exec_scopes)?)?.as_slice(),
        [PackedNode::Composite { .. }]
    );
    insert_value_from_var_name(
        "is_self_fold",
        FieldElement252::from(is_self_fold as u64),
        vm,
        ids_data,
        ap_tracking,
    )
}

fn enter_subtask_scope(exec_scopes: &mut ExecutionScopes, index: usize) -> Result<(), HintError> {
    let subtask = composite_subtasks(get_node(exec_scopes)?)?
        .get(index)
        .ok_or_else(|| {
            HintError::CustomHint(format!("Packed node has no subtask {index}.").into())
        })?
        .clone();
    enter_node_scope(exec_scopes, subtask);
    Ok(())
}

/// Implements hint: %{ CIRCUIT_UNPACK_SET_SUPPORTED_HASH_INDEX %}
///
/// Sets ids.circuit_hash_index to the index of the current node's `Composite::circuit_hash` in
/// ids.supported_hashes, a pointer to a `SupportedHashes { n_hashes: felt, hashes: BlakeHash* }`.
/// The hint reads the list from Cairo memory and matches a hash across all eight words.
pub fn circuit_unpack_set_supported_hash_index(
    vm: &mut VirtualMachine,
    exec_scopes: &mut ExecutionScopes,
    ids_data: &HashMap<String, HintReference>,
    ap_tracking: &ApTracking,
) -> Result<(), HintError> {
    let node_circuit_hash: [u32; N_DIGEST_WORDS] = match get_node(exec_scopes)? {
        PackedNode::Composite { circuit_hash, .. } => circuit_hash.0,
        _ => {
            return Err(HintError::CustomHint(
                "Packed node is not a Composite with a circuit hash.".into(),
            ));
        }
    };
    let node_circuit_hash_felts = node_circuit_hash.map(FieldElement252::from);

    let supported_hashes_ptr =
        get_ptr_from_var_name("supported_hashes", vm, ids_data, ap_tracking)?;
    let n_circuit_hashes = vm.get_integer(supported_hashes_ptr)?.to_usize().ok_or_else(|| {
        HintError::CustomHint("The supported hashes length does not fit a usize.".into())
    })?;
    let circuit_hashes_ptr = vm.get_relocatable((supported_hashes_ptr + 1)?)?;

    let mut circuit_hash_index = None;
    for index in 0..n_circuit_hashes {
        let circuit_hash_ptr = (circuit_hashes_ptr + index * N_DIGEST_WORDS)?;
        let words = vm.get_integer_range(circuit_hash_ptr, N_DIGEST_WORDS)?;
        if words
            .iter()
            .zip(&node_circuit_hash_felts)
            .all(|(word, node_word)| word.as_ref() == node_word)
        {
            circuit_hash_index = Some(index);
            break;
        }
    }
    let circuit_hash_index = circuit_hash_index.ok_or_else(|| {
        HintError::CustomHint(
            format!(
                "Packed node circuit hash {node_circuit_hash:?} is not in the supported hashes \
                 list."
            )
            .into(),
        )
    })?;
    insert_value_from_var_name(
        "circuit_hash_index",
        FieldElement252::from(circuit_hash_index),
        vm,
        ids_data,
        ap_tracking,
    )
}

/// Implements hint: %{ CIRCUIT_UNPACK_ENTER_SUBTASK_0 %}
pub fn circuit_unpack_enter_subtask_0(exec_scopes: &mut ExecutionScopes) -> Result<(), HintError> {
    enter_subtask_scope(exec_scopes, 0)
}

/// Implements hint: %{ CIRCUIT_UNPACK_ENTER_SUBTASK_1 %}
pub fn circuit_unpack_enter_subtask_1(exec_scopes: &mut ExecutionScopes) -> Result<(), HintError> {
    enter_subtask_scope(exec_scopes, 1)
}

/// Implements hint: %{ CIRCUIT_UNPACK_EXIT_SCOPE %}
pub fn circuit_unpack_exit_scope(exec_scopes: &mut ExecutionScopes) -> Result<(), HintError> {
    exec_scopes.exit_scope().map_err(HintError::FromScopeError)
}

#[cfg(test)]
mod tests {
    use cairo_vm::hint_processor::builtin_hint_processor::hint_utils::get_integer_from_var_name;
    use cairo_vm::types::relocatable::MaybeRelocatable;
    use cairo_vm::vm::vm_core::VirtualMachineConfig;
    use leaf_proof_format::DigestHex;

    use super::*;
    use crate::hints::utils::load_words_segment;
    use crate::test_utils::fill_ids_data_for_test;

    /// A VM with the program/execution segments and fp/ap set past `n_ids` ids slots.
    fn vm_with_ids(names: &[&str]) -> (VirtualMachine, HashMap<String, HintReference>, ApTracking) {
        let mut vm = VirtualMachine::new(&VirtualMachineConfig::default());
        vm.add_memory_segment();
        vm.add_memory_segment();
        vm.set_fp(names.len());
        vm.set_ap(names.len());
        (vm, fill_ids_data_for_test(names), ApTracking::new())
    }

    fn scopes_with_node(node: PackedNode) -> ExecutionScopes {
        let mut exec_scopes = ExecutionScopes::new();
        exec_scopes.insert_value(vars::NODE, node);
        exec_scopes
    }

    fn sample_digest(seed: u32) -> [u32; N_DIGEST_WORDS] {
        std::array::from_fn(|i| seed + i as u32)
    }

    fn leaf_node(circuit_hash_seed: u32) -> PackedNode {
        PackedNode::Composite {
            circuit_hash: DigestHex(sample_digest(circuit_hash_seed)),
            subtasks: vec![PackedNode::Plain {
                output_preimage: vec![
                    FieldElement252::from(7),
                    FieldElement252::from(11),
                    FieldElement252::from(13),
                ],
            }],
        }
    }

    fn internal_node(circuit_hash_seed: u32, left: PackedNode, right: PackedNode) -> PackedNode {
        PackedNode::Composite {
            circuit_hash: DigestHex(sample_digest(circuit_hash_seed)),
            subtasks: vec![left, right],
        }
    }

    #[test]
    fn test_set_is_leaf() {
        for (node, expected) in
            [(leaf_node(20), 1u64), (internal_node(10, leaf_node(20), leaf_node(20)), 0)]
        {
            let (mut vm, ids_data, ap_tracking) = vm_with_ids(&["is_leaf"]);
            let mut exec_scopes = scopes_with_node(node);
            circuit_unpack_set_is_leaf(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking).unwrap();
            assert_eq!(
                get_integer_from_var_name("is_leaf", &vm, &ids_data, &ap_tracking).unwrap(),
                FieldElement252::from(expected)
            );
        }
    }

    #[test]
    fn test_set_is_leaf_rejects_malformed_nodes() {
        // Not a Composite.
        let (mut vm, ids_data, ap_tracking) = vm_with_ids(&["is_leaf"]);
        let mut exec_scopes = scopes_with_node(PackedNode::Plain { output_preimage: vec![] });
        assert!(
            circuit_unpack_set_is_leaf(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking).is_err()
        );

        // A Composite with an unsupported number of subtasks.
        let mut exec_scopes = scopes_with_node(PackedNode::Composite {
            circuit_hash: DigestHex(sample_digest(10)),
            subtasks: vec![leaf_node(20), leaf_node(20), leaf_node(20)],
        });
        assert!(
            circuit_unpack_set_is_leaf(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking).is_err()
        );
    }

    #[test]
    fn test_enter_subtask_scopes_and_exit() {
        let left = leaf_node(20);
        let right = leaf_node(30);
        let mut exec_scopes = scopes_with_node(internal_node(10, left.clone(), right.clone()));

        circuit_unpack_enter_subtask_0(&mut exec_scopes).unwrap();
        assert_eq!(*get_node(&exec_scopes).unwrap(), left);
        circuit_unpack_exit_scope(&mut exec_scopes).unwrap();

        circuit_unpack_enter_subtask_1(&mut exec_scopes).unwrap();
        assert_eq!(*get_node(&exec_scopes).unwrap(), right);
        circuit_unpack_exit_scope(&mut exec_scopes).unwrap();

        assert_eq!(*get_node(&exec_scopes).unwrap(), internal_node(10, left, right));
    }

    #[test]
    fn test_enter_subtask_missing_index_fails() {
        // A leaf has a single subtask, so subtask 1 does not exist.
        let mut exec_scopes = scopes_with_node(leaf_node(20));
        assert!(circuit_unpack_enter_subtask_1(&mut exec_scopes).is_err());
    }

    /// Loads a `SupportedHashes { n_hashes, hashes }` holding `hashes` into VM memory and points
    /// ids.supported_hashes at it.
    fn load_supported_hashes(
        vm: &mut VirtualMachine,
        ids_data: &HashMap<String, HintReference>,
        ap_tracking: &ApTracking,
        hashes: &[[u32; N_DIGEST_WORDS]],
    ) {
        let hashes_ptr = load_words_segment(vm, &hashes.concat()).unwrap();
        let supported_hashes_base = vm.add_memory_segment();
        vm.load_data(
            supported_hashes_base,
            &[MaybeRelocatable::from(FieldElement252::from(hashes.len())), hashes_ptr],
        )
        .unwrap();
        insert_value_from_var_name(
            "supported_hashes",
            supported_hashes_base,
            vm,
            ids_data,
            ap_tracking,
        )
        .unwrap();
    }

    #[test]
    fn test_set_supported_hash_index_matches_full_hash() {
        // The node's hash is at index 1 of the list.
        let (mut vm, ids_data, ap_tracking) =
            vm_with_ids(&["supported_hashes", "circuit_hash_index"]);
        load_supported_hashes(
            &mut vm,
            &ids_data,
            &ap_tracking,
            &[sample_digest(30), sample_digest(20)],
        );
        let mut exec_scopes = scopes_with_node(leaf_node(20));
        circuit_unpack_set_supported_hash_index(&mut vm, &mut exec_scopes, &ids_data, &ap_tracking)
            .unwrap();
        assert_eq!(
            get_integer_from_var_name("circuit_hash_index", &vm, &ids_data, &ap_tracking).unwrap(),
            FieldElement252::from(1)
        );
    }

    #[test]
    fn test_set_supported_hash_index_rejects_unsupported_hash() {
        let (mut vm, ids_data, ap_tracking) =
            vm_with_ids(&["supported_hashes", "circuit_hash_index"]);
        // The second hash differs from the node's only in its last word. The hint matches a hash
        // across all eight words, so the lookup must fail.
        let mut almost = sample_digest(20);
        almost[7] += 1;
        load_supported_hashes(&mut vm, &ids_data, &ap_tracking, &[sample_digest(10), almost]);
        let mut exec_scopes = scopes_with_node(leaf_node(20));
        assert!(
            circuit_unpack_set_supported_hash_index(
                &mut vm,
                &mut exec_scopes,
                &ids_data,
                &ap_tracking
            )
            .is_err()
        );
    }

    #[test]
    fn test_set_supported_hash_index_rejects_non_composite_node() {
        let (mut vm, ids_data, ap_tracking) =
            vm_with_ids(&["supported_hashes", "circuit_hash_index"]);
        load_supported_hashes(&mut vm, &ids_data, &ap_tracking, &[sample_digest(10)]);
        let mut exec_scopes = scopes_with_node(PackedNode::Plain { output_preimage: vec![] });
        assert!(
            circuit_unpack_set_supported_hash_index(
                &mut vm,
                &mut exec_scopes,
                &ids_data,
                &ap_tracking
            )
            .is_err()
        );
    }
}
