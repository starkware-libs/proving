use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use rstest::rstest;
use sha2::{Digest, Sha256};
use stwo::core::utils::SliceExt;

use crate::sha256::{
    SHA256_IV, SHA256_K, SHA256_ROUNDS_PER_GROUP, sha256_bytes, sha256_compress_u32, sha256_pad,
    sha256_round_u32, sha256_rounds_u32, sha256_schedule_u32,
};
use crate::utils::pack_be_u32s;

const TWO_BLOCK_MSG: &[u8] = b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";

/// The single padded block of "abc" (FIPS 180-4 §5.1.1).
fn abc_block() -> [u32; 16] {
    pack_be_u32s(&sha256_pad(b"abc")).try_into().unwrap()
}

// FIPS 180-4 example vectors (as published in the NIST "Examples with Intermediate Values").
#[rstest]
#[case::abc(b"abc", [0xba7816bf, 0x8f01cfea, 0x414140de, 0x5dae2223, 0xb00361a3, 0x96177a9c, 0xb410ff61, 0xf20015ad])]
#[case::empty(b"", [0xe3b0c442, 0x98fc1c14, 0x9afbf4c8, 0x996fb924, 0x27ae41e4, 0x649b934c, 0xa495991b, 0x7852b855])]
#[case::two_blocks(TWO_BLOCK_MSG, [0x248d6a61, 0xd20638b8, 0xe5c02693, 0x0c3e6039, 0xa33ce459, 0x64ff2167, 0xf6ecedd4, 0x19db06c1])]
fn test_sha256_fips_vectors(#[case] msg: &[u8], #[case] expected: [u32; 8]) {
    assert_eq!(sha256_bytes(msg), expected);
}

#[test]
fn test_sha256_pad_lengths() {
    assert_eq!(sha256_pad(b"").len(), 64);
    assert_eq!(sha256_pad(&[0; 55]).len(), 64);
    assert_eq!(sha256_pad(&[0; 56]).len(), 128);
    assert_eq!(sha256_pad(&[0; 64]).len(), 128);
    assert_eq!(sha256_pad(TWO_BLOCK_MSG).len(), 128);
}

#[test]
fn test_sha256_bytes_matches_sha2() {
    let mut rng = SmallRng::seed_from_u64(0);
    for len in 0..200 {
        let msg: Vec<u8> = (0..len).map(|_| rng.random()).collect();
        let expected = pack_be_u32s(&Sha256::digest(&msg));
        assert_eq!(sha256_bytes(&msg).as_slice(), expected.as_slice(), "length {len}");
    }
}

#[test]
fn test_sha256_compress_single_block_is_hash() {
    assert_eq!(sha256_compress_u32(SHA256_IV, abc_block()), sha256_bytes(b"abc"));
}

/// Rebuilds the "abc" compression from the schedule and round functions, checking known
/// intermediate values from the NIST example along the way.
#[test]
fn test_sha256_schedule_and_rounds_on_abc() {
    let block = abc_block();

    let mut w = block.to_vec();
    for t in (16..64).step_by(8) {
        w.extend(sha256_schedule_u32(w[t - 16..t].try_into().unwrap()));
    }
    assert_eq!(w.len(), 64);
    // W[16], W[63] of the "abc" message (NIST example).
    assert_eq!(w[16], 0x61626380);
    assert_eq!(w[63], 0x12b1edeb);

    // One round at a time.
    let mut state = SHA256_IV;
    for t in 0..64 {
        state = sha256_round_u32(state, SHA256_K[t], w[t]);
        if t == 0 {
            // State after round 0 (NIST example).
            assert_eq!(
                state,
                [
                    0x5d6aebcd, 0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xfa2a4622, 0x510e527f,
                    0x9b05688c, 0x1f83d9ab
                ]
            );
        }
    }
    let by_round: [u32; 8] = std::array::from_fn(|i| SHA256_IV[i].wrapping_add(state[i]));
    assert_eq!(by_round, sha256_compress_u32(SHA256_IV, block));

    // Four rounds at a time.
    let mut state = SHA256_IV;
    for (group, &w) in w.checked_as_chunks::<SHA256_ROUNDS_PER_GROUP>().iter().enumerate() {
        state = sha256_rounds_u32(state, w, group);
    }
    let by_group: [u32; 8] = std::array::from_fn(|i| SHA256_IV[i].wrapping_add(state[i]));
    assert_eq!(by_group, by_round);
}
