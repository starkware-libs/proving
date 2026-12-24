use circuits::context::TraceContext;
use circuits::ops::Guess;
use circuits::utils::le_u32s_from_bytes;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo::core::vcs_lifted::Hasher;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleHasher;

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

/// The log sizes of the golden test, `log_blowup_factor` 3, as config bytes.
const GOLDEN_CONFIG_BYTES: [u8; 12] = [3, 17, 21, 17, 18, 20, 16, 20, 8, 14, 18, 16];

/// The log sizes of the golden test with the optional SHA-256 components of `subset` present: bit 0
/// `u_32_add` (log size 5), bit 1 `sha_256_schedule` (6), bit 2 `sha_256_rounds` (7).
fn log_sizes_with_sha256_subset(subset: u8) -> ComponentLogSizes {
    let mandatory = ComponentId::ALL.into_iter().zip(GOLDEN_CONFIG_BYTES[1..].iter().copied());
    let optional = [
        (ComponentId::U32Add, 5),
        (ComponentId::Sha256Schedule, 6),
        (ComponentId::Sha256Rounds, 7),
    ]
    .into_iter()
    .enumerate()
    .filter(|(bit, _)| subset & (1 << bit) != 0)
    .map(|(_, id_and_log_size)| id_and_log_size);
    ComponentLogSizes::new(
        mandatory.chain(optional).map(|(id, log_size)| (id, u32::from(log_size))).collect(),
    )
}

/// The little-endian bytes of `words`.
fn to_bytes(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

/// The encoding over all eight presence subsets of the optional SHA-256 components: with none
/// present the bytes are exactly the encoding without optional components; otherwise they append
/// the mask byte and the present components' log sizes, in order, zero-padded to whole words. The
/// eight encodings are pairwise distinct.
#[test]
fn config_words_encode_every_sha256_presence_subset() {
    let mut encodings = vec![];
    for subset in 0..8u8 {
        let bytes = to_bytes(&config_words(3, &log_sizes_with_sha256_subset(subset)));

        let mut expected = GOLDEN_CONFIG_BYTES.to_vec();
        if subset != 0 {
            expected.push(subset);
            for (bit, log_size) in [(0, 5), (1, 6), (2, 7)] {
                if subset & (1 << bit) != 0 {
                    expected.push(log_size);
                }
            }
            assert_eq!(expected.len(), 13 + subset.count_ones() as usize);
            expected.resize(expected.len().next_multiple_of(4), 0);
        }
        assert_eq!(bytes, expected, "subset {subset:#05b}");
        encodings.push(bytes);
    }
    for (i, a) in encodings.iter().enumerate() {
        for b in &encodings[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

/// The mask byte, not the log sizes, says which optional component a log-size byte belongs to:
/// one present component with the same log size encodes differently per component.
#[test]
fn config_words_bind_which_optional_component_is_present() {
    let encodings = [ComponentId::U32Add, ComponentId::Sha256Schedule, ComponentId::Sha256Rounds]
        .map(|optional_id| {
            let mut log_sizes = log_sizes_with_sha256_subset(0).iter().collect_vec();
            log_sizes.push((optional_id, 6));
            config_words(3, &ComponentLogSizes::new(log_sizes))
        });
    assert_ne!(encodings[0], encodings[1]);
    assert_ne!(encodings[0], encodings[2]);
    assert_ne!(encodings[1], encodings[2]);
}

/// The in-circuit hash and the native hash the prover mixes into the channel agree for every
/// config length (12 and 16 bytes, from 12, 14, 15 and 16 unpadded bytes).
#[test]
fn compute_circuit_hash_matches_native_for_every_presence_subset() {
    let preprocessed_root = Blake2sHash(std::array::from_fn(|i| i as u8));
    for subset in 0..8u8 {
        let log_sizes = log_sizes_with_sha256_subset(subset);
        let native: [u32; DIGEST_N_WORDS] = le_u32s_from_bytes(
            Blake2sMerkleHasher::hash_u32s_followed_by_digest(
                &config_words(3, &log_sizes),
                preprocessed_root,
            )
            .into(),
        );

        let mut context = TraceContext::default();
        let root = HashValue::<QM31>::from(preprocessed_root).guess(&mut context);
        let hash = compute_circuit_hash(&mut context, &log_sizes, 3, &root);
        let in_circuit: [u32; DIGEST_N_WORDS] =
            std::array::from_fn(|i| context.get(*hash[i].raw()).unpack_u32());

        assert_eq!(in_circuit, native, "subset {subset:#05b}");
    }
}

/// A 0 log size is a plain log-size byte of a mandatory component.
#[test]
fn config_words_zero_log_size_of_mandatory_component() {
    let log_sizes = log_sizes_with_sha256_subset(0)
        .iter()
        .map(|(id, log_size)| (id, if id == ComponentId::BlakeGGate { 0 } else { log_size }))
        .collect();
    assert_eq!(config_words(3, &ComponentLogSizes::new(log_sizes))[1].to_le_bytes()[1], 0);
}
