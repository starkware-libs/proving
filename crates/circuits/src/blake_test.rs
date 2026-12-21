use blake2::{Blake2s256, Digest};
use itertools::{Itertools, zip_eq};
use rstest::rstest;
use stwo::core::fields::m31::M31;
use stwo::core::fields::qm31::QM31;
use stwo::core::vcs::blake2_hash::{Blake2sHash, Blake2sHasher};
use stwo::core::vcs_lifted::Hasher;

use crate::blake::{Blake2sSuffix, blake2s, blake2s_u32s};
use crate::context::{TraceContext, Var};
use crate::hash::HashValue;
use crate::ivalue::qm31_from_u32s;
use crate::ops::{Guess, eq, guess};
use crate::stats::Stats;
use crate::wrappers::U32Wrapper;

#[rstest]
#[case::success(Blake2sSuffix::None, false)]
#[case::zero_byte(Blake2sSuffix::ZeroByte, false)]
#[case::wrong_output(Blake2sSuffix::None, true)]
fn test_blake2s_hashes_all_qm31_coordinates(
    #[case] suffix: Blake2sSuffix,
    #[case] wrong_output: bool,
) {
    let mut context = TraceContext::default();

    let input = [
        qm31_from_u32s(1, 2, 3, 4),
        qm31_from_u32s(5, 6, 7, 8),
        qm31_from_u32s(9, 10, 11, 12),
        qm31_from_u32s(13, 14, 15, 16),
        qm31_from_u32s(17, 18, 19, 20),
    ]
    .guess(&mut context);

    let mut hasher = Blake2s256::new();
    for word in 1u32..=20 {
        hasher.update(word.to_le_bytes());
    }
    if suffix == Blake2sSuffix::ZeroByte {
        hasher.update([0]);
    }
    let mut expected_hash: [u8; 32] = hasher.finalize().into();
    if wrong_output {
        expected_hash[0] ^= 1;
    }

    let output = blake2s(&mut context, &input, suffix);
    let expected = HashValue::from(Blake2sHash(expected_hash));
    for (out_word, exp_word) in zip_eq(output.iter(), expected.iter()) {
        let exp = guess(&mut context, *exp_word.raw());
        eq(&mut context, *out_word.raw(), exp);
    }

    assert_eq!(
        context.stats,
        Stats {
            equals: 8,
            add: 0,
            sub: 0,
            mul: 15,
            inv: 0,
            div: 0,
            pointwise_mul: 20,
            guess: 13,
            blake_updates: 2,
            permutation_inputs: 0,
            // The context constructor marks `u` as an output.
            outputs: 1,
            triple_xor: 16,
            m31_to_u32: 20
        }
    );

    let context = context.finalize(false);
    context.circuit().check_yields();

    assert_eq!(context.is_circuit_valid(), !wrong_output);
}

#[test]
fn test_blake2s_matches_stwo_hash_u32s() {
    let mut context = TraceContext::default();
    let message: [[u32; 4]; 4] = [
        [930933030, 1766240503, 3660871006, 388409270],
        [1948594622, 3119396969, 3924579183, 2089920034],
        [3857888532, 929304360, 1810891574, 860971754],
        [1822893775, 2008495810, 2958962335, 2340515744],
    ];
    let limbs = message.map(|row| row.map(M31::from));
    let words = limbs.as_flattened().iter().map(|limb| limb.0).collect_vec();
    let expected = HashValue::from(Blake2sHasher::hash_u32s(&words));

    let input = limbs.map(QM31::from_m31_array).guess(&mut context);
    let output = blake2s(&mut context, &input, Blake2sSuffix::None);

    for (out_word, exp_word) in zip_eq(output.iter(), expected.iter()) {
        let exp = guess(&mut context, *exp_word.raw());
        eq(&mut context, *out_word.raw(), exp);
    }

    let context = context.finalize(false);
    context.circuit().check_yields();
    assert!(context.is_circuit_valid());
}

fn assert_blake2s_digest(context: TraceContext, output: HashValue<Var>, bytes: &[u8]) {
    let expected = HashValue::from(Blake2sHash(Blake2s256::digest(bytes).into()));
    assert_eq!(HashValue(output.0.map(|word| word.get_value(&context))), expected);
    let context = context.finalize(false);
    context.circuit().check_yields();
    context.validate_circuit();
}

#[rstest]
#[case::empty(0)]
#[case::short(3)]
#[case::full_block(16)]
#[case::second_block(17)]
fn test_blake2s_u32s_hashes_every_word(#[case] n_words: u32) {
    let mut context = TraceContext::default();
    let mut bytes = Vec::new();
    let mut message = Vec::new();
    for i in 0..n_words {
        let word = 0xF403_0201 + i;
        message.push(U32Wrapper::const_u32(&mut context, word));
        bytes.extend(word.to_le_bytes());
    }

    let output = blake2s_u32s(&mut context, message, Blake2sSuffix::None);
    assert_blake2s_digest(context, output, &bytes);
}

#[rstest]
#[case::empty(0)]
#[case::short(1)]
#[case::full_block(16)]
fn test_blake2s_u32s_counts_zero_byte_suffix(#[case] n_words: usize) {
    let mut context = TraceContext::default();
    let words = (0..n_words).map(|_| U32Wrapper::const_u32(&mut context, 0x0403_0201)).collect();
    let output = blake2s_u32s(&mut context, words, Blake2sSuffix::ZeroByte);

    let mut bytes = [1u8, 2, 3, 4].repeat(n_words);
    bytes.push(0);
    assert_blake2s_digest(context, output, &bytes);
}
