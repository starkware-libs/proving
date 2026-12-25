use itertools::zip_eq;
use stwo::core::utils::SliceExt;

use crate::context::{Context, Var};
use crate::eval;
use crate::ivalue::IValue;
use crate::ops::{Constant, sub};
use crate::wrappers::{U8Wrapper, U32_N_BYTES, U32Wrapper};

#[cfg(test)]
#[path = "utils_test.rs"]
pub mod test;

/// Concatenates the little-endian byte encodings of each u32 in `words`.
///
/// The output length `M` must equal `4 * N`.
pub fn bytes_from_le_u32s<const N: usize, const M: usize>(words: [u32; N]) -> [u8; M] {
    let mut bytes = [0u8; M];
    for (dst, word) in zip_eq(bytes.checked_as_chunks_mut::<4>(), words) {
        *dst = word.to_le_bytes();
    }
    bytes
}

/// Decodes each little-endian 4-byte chunk of `bytes` into a u32 word.
///
/// The input length `M` must equal `4 * N`.
pub fn le_u32s_from_bytes<const N: usize, const M: usize>(bytes: [u8; M]) -> [u32; N] {
    let mut words = [0u32; N];
    for (word, src) in zip_eq(&mut words, bytes.checked_as_chunks::<4>()) {
        *word = u32::from_le_bytes(*src);
    }
    words
}

/// Packs `bytes` into `u32` words, four little-endian bytes each.
///
/// The last word is zero-padded in its high bytes with the canonical zero, which the arithmetic
/// skips, so the padding costs no gate.
pub fn words_from_le_bytes(
    context: &mut Context<impl IValue>,
    bytes: &[U8Wrapper<Var>],
) -> Vec<U32Wrapper<Var>> {
    // The constant zero is the canonical zero variable.
    let zero = U8Wrapper::from(0).constant(context);
    bytes
        .chunks(U32_N_BYTES)
        .map(|chunk| {
            let mut word_bytes = [zero; U32_N_BYTES];
            word_bytes[..chunk.len()].copy_from_slice(chunk);
            U32Wrapper::from_le_bytes(context, word_bytes)
        })
        .collect()
}

/// Packs `bytes` into `u32` words, four big-endian bytes each.
///
/// The last word is zero-padded in its low bytes, as [`pack_be_u32s`] pads native bytes.
pub fn words_from_be_bytes(
    context: &mut Context<impl IValue>,
    bytes: &[U8Wrapper<Var>],
) -> Vec<U32Wrapper<Var>> {
    // The constant zero is the canonical zero variable.
    let zero = U8Wrapper::from(0).constant(context);
    bytes
        .chunks(U32_N_BYTES)
        .map(|chunk| {
            let mut word_bytes = [zero; U32_N_BYTES];
            word_bytes[..chunk.len()].copy_from_slice(chunk);
            U32Wrapper::from_be_bytes(context, word_bytes)
        })
        .collect()
}

/// Decodes each big-endian 4-byte chunk of `bytes` into a u32 word. If `bytes.len()` is not a
/// multiple of 4, the last word is padded with zero bytes on the right (in its low bytes).
///
/// SHA-256 reads its input as big-endian words (FIPS 180-4 §3.1), while the rest of this crate
/// (Blake2s, `U32Wrapper` packing) is little-endian; see [`le_u32s_from_bytes`].
pub fn pack_be_u32s(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks(4)
        .map(|chunk| {
            let mut word = [0u8; 4];
            word[..chunk.len()].copy_from_slice(chunk);
            u32::from_be_bytes(word)
        })
        .collect()
}

/// Implements a multiplexer.
/// Given a vector `values` and an index (represented in its bit decomposition `index_bits`)
/// returns a new variable equal to `values[index]`.
///
/// A multiplexer costs `3 * (n - 1) + log_2(n)` gates, where `n` is `values.len()`.
pub fn select_by_index<Value: IValue>(
    context: &mut Context<Value>,
    values: &[Var],
    index_bits: &[Var],
) -> Var {
    assert!(values.len().is_power_of_two());
    assert_eq!(values.len(), 1 << index_bits.len());

    let one = context.one();
    let mut layer = values.to_vec();
    let mut curr_layer_len = layer.len();

    for &bit in index_bits {
        let one_minus_bit = sub(context, one, bit);
        for i in (0..curr_layer_len).step_by(2) {
            let (left, right) = (layer[i], layer[i + 1]);
            layer[i >> 1] = eval!(context, ((one_minus_bit) * (left)) + ((bit) * (right)));
        }
        curr_layer_len >>= 1;
    }
    layer[0]
}
