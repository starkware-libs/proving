use circuits::context::TraceContext;
use circuits::ops::Guess;
use circuits::utils::le_u32s_from_bytes;

use super::*;
use crate::circuit_components::ComponentId;
use crate::component_log_sizes::ComponentLogSizes;

/// Golden test for computing the circuit hash.
#[test]
fn compute_circuit_hash_matches_golden() {
    let component_log_sizes = ComponentLogSizes::new(vec![
        (ComponentId::Eq, 17),
        (ComponentId::Qm31Ops, 21),
        (ComponentId::TripleXor, 17),
        (ComponentId::M31ToU32, 18),
        (ComponentId::BlakeGGate, 20),
        (ComponentId::VerifyBitwiseXor8, 16),
        (ComponentId::VerifyBitwiseXor12, 20),
        (ComponentId::VerifyBitwiseXor4, 8),
        (ComponentId::VerifyBitwiseXor7, 14),
        (ComponentId::VerifyBitwiseXor9, 18),
        (ComponentId::RangeCheck16, 16),
    ]);

    let log_blowup_factor = 3;
    let preprocessed_root: [u32; DIGEST_N_WORDS] = std::array::from_fn(|i| i as u32);

    // Compute the circuit hash in a fresh context and read back the eight concrete output words.
    let mut context = TraceContext::default();
    let root = HashValue::<QM31>::from(preprocessed_root).guess(&mut context);
    let hash = compute_circuit_hash(&mut context, &component_log_sizes, log_blowup_factor, &root);
    let in_circuit: [u32; DIGEST_N_WORDS] =
        std::array::from_fn(|i| context.get(*hash[i].raw()).unpack_u32());

    let expected: [u32; DIGEST_N_WORDS] = [
        0xa8810641, 0x52391285, 0x90b37fd2, 0x905b887a, 0x7db7dc81, 0xa7c3a731, 0xd0d46b34,
        0x8fa6a471,
    ];

    assert_eq!(in_circuit, expected);
}

/// The config-byte packing helper packs whole words unchanged and zero-pads a partial last word.
#[test]
fn pack_le_u32s_zero_padded_pads_to_whole_words() {
    let bytes: [u8; 16] = std::array::from_fn(|i| i as u8 + 1);

    // 12 bytes: three whole words, no padding.
    assert_eq!(pack_le_u32s_zero_padded(&bytes[..12]), [0x04030201, 0x08070605, 0x0c0b0a09]);

    // 16 bytes: four whole words, no padding.
    assert_eq!(pack_le_u32s_zero_padded(&bytes), [0x04030201, 0x08070605, 0x0c0b0a09, 0x100f0e0d]);

    // 15 bytes: pads to 16 with one trailing zero byte (the top byte of the last LE word).
    let words = pack_le_u32s_zero_padded(&bytes[..15]);
    assert_eq!(words, [0x04030201, 0x08070605, 0x0c0b0a09, 0x000f0e0d]);
    let mut explicitly_padded = [0u8; 16];
    explicitly_padded[..15].copy_from_slice(&bytes[..15]);
    assert_eq!(words, pack_le_u32s_zero_padded(&explicitly_padded));
}

/// Without an optional component, the config words are the 12 bytes `log_blowup_factor` then
/// every component's log size in canonical order, packed little-endian: the encoding every
/// existing circuit hash was computed with.
#[test]
fn config_words_without_optional_components_are_twelve_bytes() {
    let log_sizes: [u8; 11] = [17, 21, 17, 18, 20, 16, 20, 8, 14, 18, 16];
    let component_log_sizes = ComponentLogSizes::new(
        ComponentId::ALL.into_iter().zip(log_sizes.map(u32::from)).collect(),
    );
    let mut expected_bytes = [0u8; 12];
    expected_bytes[0] = 3;
    expected_bytes[1..].copy_from_slice(&log_sizes);
    let expected: [u32; 3] = le_u32s_from_bytes(expected_bytes);
    assert_eq!(config_words(3, &component_log_sizes), expected);
}
