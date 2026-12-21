use circuits::blake::{Blake2sSuffix, blake2s_u32s};
use circuits::context::{Context, Var};
use circuits::hash::{DIGEST_N_WORDS, HashValue};
use circuits::ivalue::IValue;
use circuits::ops::{Constant, Guess, eq};
use circuits_unpacker::unpacker::Node;
use itertools::{chain, zip_eq};
use starknet_types_core::felt::Felt as FieldElement252;
use starknet_types_core::hash::Blake2Felt252;
use stwo::core::fields::qm31::QM31;

#[cfg(test)]
#[path = "aggregator_test.rs"]
mod test;

/// The recursion tree's leaf-slot capacity; the aggregator wrapper takes the first slot, so at
/// most `CAPACITY - 1` tasks are aggregated. Must equal `aggregator_wrapper.cairo`'s CAPACITY.
pub const CAPACITY: usize = 1024;

/// Guesses `aggregated_output_digest` and asserts that `[wrapper_program_hash, every task slot's
/// digest..., aggregated_output_digest]` is the preimage of `wrapper_digest` under the leaf
/// bootloader's `blake2s(cairo0-encode(felts))`; returns the bound digest.
/// The task slots must follow the wrapper's output order, including trailing padding.
// TODO(yair): Consider letting the witness builder supply slots in wrapper order independently
// of tree traversal order so tasks can be folded as they finish.
pub fn open_aggregator_output<Value: IValue>(
    context: &mut Context<Value>,
    wrapper_program_hash: &FieldElement252,
    aggregated_output_digest: [u32; DIGEST_N_WORDS],
    wrapper_digest: &HashValue<Var>,
    task_leaves: &[Node<Var>],
) -> HashValue<Var> {
    let aggregated_output_digest =
        HashValue(aggregated_output_digest.map(Value::pack_u32)).guess(context);

    let zero = QM31::pack_u32(0).constant(context);
    let program_hash_words = Blake2Felt252::encode_felts_to_u32s(&[*wrapper_program_hash])
        .into_iter()
        .map(|word| QM31::pack_u32(word).constant(context));
    // `encode_felts_to_u32s` encodes each u32 digest word as a zero word followed by its value.
    let digest_words = chain!(
        task_leaves.iter().flat_map(|leaf| leaf.subtree_hash.iter()),
        aggregated_output_digest.iter(),
    )
    .flat_map(|&word| [zero, word]);
    let preimage_words = chain!(program_hash_words, digest_words).collect();
    let digest = blake2s_u32s(context, preimage_words, Blake2sSuffix::None);
    for (digest_word, wrapper_word) in zip_eq(digest.iter(), wrapper_digest.iter()) {
        eq(context, *digest_word.raw(), *wrapper_word.raw());
    }
    aggregated_output_digest
}
