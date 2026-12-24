use circuits::blake::blake2s_u32s;
use circuits::context::{Context, Var};
use circuits::hash::{DIGEST_N_WORDS, HashValue};
use circuits::ivalue::IValue;
use circuits::ops::Constant;
use circuits::wrappers::U32Wrapper;
use itertools::{Itertools, chain};
use stwo::core::fields::qm31::QM31;

use crate::circuit_components::{ComponentId, N_COMPONENTS, N_MANDATORY_COMPONENTS};
use crate::component_log_sizes::ComponentLogSizes;

#[cfg(test)]
#[path = "circuit_hash_test.rs"]
mod test;

/// Packs `bytes` 4 per u32 in little-endian order, padding the last word with zero bytes when
/// `bytes.len()` is not a multiple of 4.
fn pack_le_u32s_zero_padded(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks(4)
        .map(|chunk| {
            let mut padded = [0u8; 4];
            padded[..chunk.len()].copy_from_slice(chunk);
            u32::from_le_bytes(padded)
        })
        .collect()
}

// The presence mask of the optional components in `config_words` is one byte.
const _: () = assert!(
    N_COMPONENTS <= N_MANDATORY_COMPONENTS + 8,
    "the presence mask of the optional components is one byte"
);

/// The circuit's config as little-endian u32 words, one byte per value:
/// - `log_blowup_factor`;
/// - the log size of each mandatory component, in canonical (`ComponentId`) order;
/// - only if an optional component is present: a mask byte whose bit `i` is set iff the `i`-th
///   optional component (in canonical order) is present, then the log size of each present optional
///   component, in canonical order;
///
/// zero-padded to whole words. Without an optional component this is `1 + M` bytes for the `M`
/// mandatory ids and no mask (12 today: `log_blowup_factor` and the 11 mandatory log sizes, so
/// there is no padding either). The encoding is injective: the byte at offset `1 + M` is the mask,
/// which is nonzero, iff an optional component is present (otherwise it is a zero padding byte or
/// past the end), and the mask fixes the number of sizes that follow it, hence the length before
/// padding.
///
/// Panics if a mandatory component is missing or a value does not fit in a byte.
pub fn config_words(log_blowup_factor: u32, component_log_sizes: &ComponentLogSizes) -> Vec<u32> {
    let byte = |value: u32, what: &str| {
        u8::try_from(value).unwrap_or_else(|_| panic!("{what} {value} does not fit in a byte"))
    };
    let mut config_bytes = vec![byte(log_blowup_factor, "log_blowup_factor")];
    let (optional_ids, mandatory_ids): (Vec<_>, Vec<_>) =
        ComponentId::ALL.into_iter().partition(|id| id.is_optional());
    for id in mandatory_ids {
        let log_size = component_log_sizes
            .get(id)
            .unwrap_or_else(|| panic!("mandatory component {} is missing", id.name()));
        config_bytes.push(byte(log_size, "log_size"));
    }
    // The index (among the optional ids) and log size of each present optional component.
    let present_optional = optional_ids
        .iter()
        .enumerate()
        .filter_map(|(i, id)| component_log_sizes.get(*id).map(|log_size| (i, log_size)))
        .collect_vec();
    if !present_optional.is_empty() {
        let mask = present_optional.iter().fold(0u8, |mask, (i, _)| mask | (1 << i));
        config_bytes.push(mask);
        for (_, log_size) in present_optional {
            config_bytes.push(byte(log_size, "log_size"));
        }
    }
    pack_le_u32s_zero_padded(&config_bytes)
}

/// Computes the circuit hash: `blake2s(config_words(log_blowup_factor, component_log_sizes) ||
/// preprocessed_root)`, see [`config_words`].
pub fn compute_circuit_hash<Value: IValue>(
    context: &mut Context<Value>,
    component_log_sizes: &ComponentLogSizes,
    log_blowup_factor: u32,
    preprocessed_root: &HashValue<Var>,
) -> HashValue<Var> {
    // Materialize the packed config words as circuit constants.
    let config_words: Vec<U32Wrapper<Var>> = config_words(log_blowup_factor, component_log_sizes)
        .into_iter()
        .map(|word| QM31::pack_u32(word).constant(context))
        .collect();
    let config_and_root =
        chain!(config_words.iter().copied(), preprocessed_root.iter().copied()).collect_vec();
    let n_bytes = 4 * (config_words.len() + DIGEST_N_WORDS);
    blake2s_u32s(context, config_and_root, n_bytes)
}
