//! SHA-256 (FIPS 180-4).
//!
//! This module holds the native `u32` reference implementation that the SHA-256 gates, their
//! witness generators and their tests are checked against, and the circuit builders that emit
//! the `u32_add`, `sha256_schedule` and `sha256_rounds` gates. Words are big-endian
//! (FIPS 180-4 §3.1), unlike the rest of this crate; see [`crate::utils::pack_be_u32s`].

use stwo::core::utils::SliceExt;

use crate::circuit::{Sha256Rounds, Sha256Schedule, U32Add};
use crate::context::{Context, Var};
use crate::hash::HashValue;
use crate::ivalue::IValue;
use crate::utils::pack_be_u32s;
use crate::wrappers::{M31Wrapper, U32_N_BITS, U32_N_BYTES, U32Wrapper};

#[cfg(test)]
#[path = "sha256_test.rs"]
pub mod test;

/// The initial hash value `H(0)` (FIPS 180-4 §5.3.3).
pub const SHA256_IV: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];

/// The round constants `K[0..64]` (FIPS 180-4 §4.2.2).
pub const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Size of a message block in bytes (FIPS 180-4 §5.2.1: 512 bits).
pub const SHA256_BLOCK_N_BYTES: usize = 64;

/// Number of schedule words produced by one `sha256_schedule` gate.
pub const SHA256_SCHEDULE_N_WORDS: usize = 8;

/// Number of rounds performed by one `sha256_rounds` gate.
pub const SHA256_ROUNDS_PER_GROUP: usize = 4;

/// `Ch(x, y, z) = (x ∧ y) ⊕ (¬x ∧ z)` (FIPS 180-4 §4.1.2, (4.2)).
pub fn ch(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (!x & z)
}

/// `Maj(x, y, z) = (x ∧ y) ⊕ (x ∧ z) ⊕ (y ∧ z)` (FIPS 180-4 §4.1.2, (4.3)).
pub fn maj(x: u32, y: u32, z: u32) -> u32 {
    (x & y) ^ (x & z) ^ (y & z)
}

/// `Σ0(x) = ROTR^2(x) ⊕ ROTR^13(x) ⊕ ROTR^22(x)` (FIPS 180-4 §4.1.2, (4.4)).
pub fn big_sigma0(x: u32) -> u32 {
    x.rotate_right(2) ^ x.rotate_right(13) ^ x.rotate_right(22)
}

/// `Σ1(x) = ROTR^6(x) ⊕ ROTR^11(x) ⊕ ROTR^25(x)` (FIPS 180-4 §4.1.2, (4.5)).
pub fn big_sigma1(x: u32) -> u32 {
    x.rotate_right(6) ^ x.rotate_right(11) ^ x.rotate_right(25)
}

/// `σ0(x) = ROTR^7(x) ⊕ ROTR^18(x) ⊕ SHR^3(x)` (FIPS 180-4 §4.1.2, (4.6)).
pub fn small_sigma0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}

/// `σ1(x) = ROTR^17(x) ⊕ ROTR^19(x) ⊕ SHR^10(x)` (FIPS 180-4 §4.1.2, (4.7)).
pub fn small_sigma1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}

/// Computes the next 8 message schedule words `W[t .. t+8]` from the window of the previous
/// 16 words `W[t-16 .. t]` (FIPS 180-4 §6.2.2 step 1):
///
/// `W[t] = σ1(W[t-2]) + W[t-7] + σ0(W[t-15]) + W[t-16]` (mod 2^32).
///
/// Words `W[t+2 .. t+8]` depend on words produced earlier in the same call.
pub fn sha256_schedule_u32(window: [u32; 16]) -> [u32; SHA256_SCHEDULE_N_WORDS] {
    // `w[i]` is `W[t - 16 + i]`.
    let mut w = [0u32; 16 + SHA256_SCHEDULE_N_WORDS];
    w[..16].copy_from_slice(&window);
    for i in 16..w.len() {
        w[i] = small_sigma1(w[i - 2])
            .wrapping_add(w[i - 7])
            .wrapping_add(small_sigma0(w[i - 15]))
            .wrapping_add(w[i - 16]);
    }
    w[16..].try_into().unwrap()
}

/// One round of the compression function on the working variables `[a, b, c, d, e, f, g, h]`,
/// with round constant `k = K[t]` and schedule word `w = W[t]` (FIPS 180-4 §6.2.2 step 3):
///
/// ```text
/// T1 = h + Σ1(e) + Ch(e, f, g) + K[t] + W[t]
/// T2 = Σ0(a) + Maj(a, b, c)
/// (a, b, c, d, e, f, g, h) ← (T1 + T2, a, b, c, d + T1, e, f, g)
/// ```
///
/// All additions are mod 2^32.
pub fn sha256_round_u32(state: [u32; 8], k: u32, w: u32) -> [u32; 8] {
    let [a, b, c, d, e, f, g, h] = state;
    let t1 =
        h.wrapping_add(big_sigma1(e)).wrapping_add(ch(e, f, g)).wrapping_add(k).wrapping_add(w);
    let t2 = big_sigma0(a).wrapping_add(maj(a, b, c));
    [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g]
}

/// The round constants `K[4·group .. 4·group + 4]` of the rounds that one `sha256_rounds` gate
/// with parameter `group` computes. Panics unless `group < 16`.
pub fn sha256_round_constants(group: usize) -> [u32; SHA256_ROUNDS_PER_GROUP] {
    let first_round = SHA256_ROUNDS_PER_GROUP * group;
    SHA256_K[first_round..first_round + SHA256_ROUNDS_PER_GROUP].try_into().unwrap()
}

/// Rounds `4·group .. 4·group + 4` of the compression function, with schedule words
/// `w = W[4·group .. 4·group + 4]`. This is what one `sha256_rounds` gate computes.
pub fn sha256_rounds_u32(
    state: [u32; 8],
    w: [u32; SHA256_ROUNDS_PER_GROUP],
    group: usize,
) -> [u32; 8] {
    let mut state = state;
    for (k, w) in sha256_round_constants(group).into_iter().zip(w) {
        state = sha256_round_u32(state, k, w);
    }
    state
}

/// The SHA-256 compression function (FIPS 180-4 §6.2.2): processes one 16-word message
/// block on the intermediate hash value `state`, including the final feed-forward
/// `H(i) = H(i-1) + (a, b, ..., h)` (step 4).
pub fn sha256_compress_u32(state: [u32; 8], block: [u32; 16]) -> [u32; 8] {
    // Step 1: the message schedule `W[0..64]`.
    let mut w = [0u32; 64];
    w[..16].copy_from_slice(&block);
    for t in (16..64).step_by(SHA256_SCHEDULE_N_WORDS) {
        let window: [u32; 16] = w[t - 16..t].try_into().unwrap();
        w[t..t + SHA256_SCHEDULE_N_WORDS].copy_from_slice(&sha256_schedule_u32(window));
    }

    // Steps 2-3: initialize the working variables and run the 64 rounds.
    let mut working = state;
    for (&k, &w) in SHA256_K.iter().zip(&w) {
        working = sha256_round_u32(working, k, w);
    }

    // Step 4: feed-forward.
    std::array::from_fn(|i| state[i].wrapping_add(working[i]))
}

/// Pads `msg` per FIPS 180-4 §5.1.1: appends the byte `0x80`, then zero bytes until the length
/// is 56 mod 64, then the message length in bits as a 64-bit big-endian integer. The result is
/// a whole number of 64-byte blocks.
pub fn sha256_pad(msg: &[u8]) -> Vec<u8> {
    let bit_len = (msg.len() as u64) * 8;
    let mut padded = msg.to_vec();
    padded.push(0x80);
    while padded.len() % SHA256_BLOCK_N_BYTES != SHA256_BLOCK_N_BYTES - 8 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());
    padded
}

/// Hashes `msg` with SHA-256: pads it (FIPS 180-4 §5.1.1), parses it into 16-word big-endian
/// blocks (§5.2.1) and chains [`sha256_compress_u32`] from [`SHA256_IV`] (§6.2.2).
///
/// Returns the digest as 8 words; word `i` is bytes `4i .. 4i + 4` of the digest, big-endian.
pub fn sha256_bytes(msg: &[u8]) -> [u32; 8] {
    let words = pack_be_u32s(&sha256_pad(msg));
    words
        .checked_as_chunks::<16>()
        .iter()
        .fold(SHA256_IV, |state, &block| sha256_compress_u32(state, block))
}

/// Number of `sha256_schedule` gates per compression: they produce `W[16..64]`.
pub const SHA256_SCHEDULE_GATES_PER_BLOCK: usize = (64 - 16) / SHA256_SCHEDULE_N_WORDS;

/// Number of `sha256_rounds` gates per compression: they run rounds `0..64`.
pub const SHA256_ROUNDS_GATES_PER_BLOCK: usize = 64 / SHA256_ROUNDS_PER_GROUP;

/// Hashes the first `n_bytes` bytes of a message with SHA-256 in the circuit and returns the
/// digest.
///
/// The message is given as big-endian u32 words, each encoded as QM31 `(low_u16, high_u16, 0,
/// 0)`: word `i` holds bytes `4i .. 4i + 4`, byte `4i` in its most significant bits. The FIPS
/// 180-4 §5.1.1 padding (the `0x80` byte, the zero words and the 64-bit bit length) is built from
/// constant wires, and the blocks are chained with [`sha256_compress`] from [`SHA256_IV`]
/// (constants).
///
/// The returned [`HashValue`] holds the eight big-endian SHA-256 digest words in SHA order (word
/// `i` is bytes `4i .. 4i + 4` of the digest, as [`sha256_bytes`] returns them), in the same
/// `(low_u16, high_u16, 0, 0)` encoding as the Blake2s digests of this crate. Note that the
/// Blake2s words are little-endian, so the two digests serialize to bytes differently.
///
/// If `n_bytes` is not a multiple of 4, the last word is decomposed into bits (which also
/// range-checks its limbs) and the padded word is rebuilt from its `n_bytes % 4` message bytes,
/// the `0x80` byte and zero bytes, so the unused low bytes of that word may hold any value: they
/// do not affect the digest.
///
/// Panics unless `words.len() == n_bytes.div_ceil(4)`.
pub fn sha256_u32s<Value: IValue>(
    ctx: &mut Context<Value>,
    words: &[U32Wrapper<Var>],
    n_bytes: usize,
) -> HashValue<Var> {
    assert_eq!(
        words.len(),
        n_bytes.div_ceil(4),
        "Cannot hash {n_bytes} bytes from {} message words",
        words.len()
    );
    // The message, the `0x80` byte and the 8-byte length, rounded up to whole blocks.
    let n_blocks = (n_bytes + 1 + 8).div_ceil(SHA256_BLOCK_N_BYTES);
    let n_words = n_blocks * 16;

    let mut message = words.to_vec();
    let n_tail_bytes = n_bytes % 4;
    if n_tail_bytes == 0 {
        message.push(U32Wrapper::const_u32(ctx, 0x8000_0000));
    } else {
        let last = message.pop().unwrap();
        message.push(pad_tail_word(ctx, last, n_tail_bytes));
    }
    let zero = U32Wrapper::const_u32(ctx, 0);
    message.resize(n_words - 2, zero);
    let bit_len = (n_bytes as u64) * 8;
    message.push(U32Wrapper::const_u32(ctx, (bit_len >> 32) as u32));
    message.push(U32Wrapper::const_u32(ctx, bit_len as u32));

    let mut state = SHA256_IV.map(|word| U32Wrapper::const_u32(ctx, word));
    for block in message.checked_as_chunks::<16>() {
        state = sha256_compress(ctx, state, *block);
    }
    HashValue(state)
}

/// Returns the padded last message word: its `n_tail_bytes` most significant bytes (the message
/// bytes), then the `0x80` padding byte, then zero bytes. The remaining low bytes of `word` are
/// ignored, whatever their value.
///
/// The word is decomposed into bits, least significant first, and only the message bits are
/// read back, so the result depends on the message bytes alone.
///
/// Panics unless `1 <= n_tail_bytes <= 3`.
fn pad_tail_word<Value: IValue>(
    ctx: &mut Context<Value>,
    word: U32Wrapper<Var>,
    n_tail_bytes: usize,
) -> U32Wrapper<Var> {
    assert!((1..U32_N_BYTES).contains(&n_tail_bytes), "Invalid tail length {n_tail_bytes}");
    let bits = word.bits(ctx);
    // Bits `first_message_bit..32` are the message bytes; bit `first_message_bit - 1` is the
    // most significant bit of the `0x80` byte, and the bits below it are zero.
    let first_message_bit = U32_N_BITS - 8 * n_tail_bytes;
    let zero = M31Wrapper::const_from_u32(ctx, 0);
    let one = M31Wrapper::const_from_u32(ctx, 1);
    let mut padded_bits = vec![zero; first_message_bit - 1];
    padded_bits.push(one);
    padded_bits.extend_from_slice(&bits[first_message_bit..]);
    U32Wrapper::from_bits(ctx, &padded_bits)
}

/// Adds the gates of one SHA-256 compression (FIPS 180-4 §6.2.2) to the circuit: processes the
/// 16-word big-endian message `block` on the intermediate hash value `state` and returns the next
/// intermediate hash value, including the feed-forward. All words are encoded as QM31
/// `(low_u16, high_u16, 0, 0)`. See [`sha256_compress_u32`].
///
/// Emits, in this order, [`SHA256_SCHEDULE_GATES_PER_BLOCK`] `sha256_schedule` gates (`W[16..64]`,
/// 8 words each), [`SHA256_ROUNDS_GATES_PER_BLOCK`] `sha256_rounds` gates (4 rounds each, `group`
/// `0..16`) and 8 `u32_add` gates (the feed-forward).
///
/// Every word yielded by one schedule or rounds gate is used by the same number of gates: a
/// schedule gate's words each feed one rounds gate and the same later windows (the windows are
/// aligned to the 8-word outputs), and a rounds gate's words all feed the next rounds gate or the
/// feed-forward. The preprocessed multiplicity columns rely on this.
pub fn sha256_compress<Value: IValue>(
    ctx: &mut Context<Value>,
    state: [U32Wrapper<Var>; 8],
    block: [U32Wrapper<Var>; 16],
) -> [U32Wrapper<Var>; 8] {
    // The message schedule `W[0..64]`.
    let mut w = block.to_vec();
    for c in 0..SHA256_SCHEDULE_GATES_PER_BLOCK {
        let start = SHA256_SCHEDULE_N_WORDS * c;
        let window: [U32Wrapper<Var>; 16] = w[start..start + 16].try_into().unwrap();
        w.extend(sha256_schedule(ctx, window));
    }

    let mut working = state;
    for (group, &w) in w.checked_as_chunks::<SHA256_ROUNDS_PER_GROUP>().iter().enumerate() {
        working = sha256_rounds(ctx, working, w, group);
    }

    let out = std::array::from_fn(|i| u32_add(ctx, state[i], working[i]));
    ctx.stats.sha256_compressions += 1;
    out
}

/// Adds a `Sha256Schedule` gate to the circuit: computes the schedule words `W[t .. t+8]` from the
/// window `W[t-16 .. t]`. See [`sha256_schedule_u32`].
/// Inputs and outputs are all encoded as `(low_u16, high_u16, 0, 0)` in QM31.
pub fn sha256_schedule<Value: IValue>(
    ctx: &mut Context<Value>,
    window: [U32Wrapper<Var>; 16],
) -> [U32Wrapper<Var>; SHA256_SCHEDULE_N_WORDS] {
    let window_values = window.map(|word| ctx.get(*word.raw()).unpack_u32());
    let out =
        sha256_schedule_u32(window_values).map(|word| ctx.new_var(*Value::pack_u32(word).raw()));

    ctx.stats.sha256_schedule += 1;
    ctx.circuit.sha256_schedule.push(Sha256Schedule {
        window: window.map(|word| word.raw().idx),
        out: out.map(|var| var.idx),
    });

    out.map(U32Wrapper::new_unsafe)
}

/// Adds a `Sha256Rounds` gate to the circuit: runs rounds `4·group .. 4·group + 4` of a
/// compression on the working variables `state` with the schedule words `w = W[4·group ..
/// 4·group + 4]`. The round constants are not wires: `group` selects them. See
/// [`sha256_rounds_u32`].
/// Inputs and outputs are all encoded as `(low_u16, high_u16, 0, 0)` in QM31.
///
/// Panics unless `group < 16`.
pub fn sha256_rounds<Value: IValue>(
    ctx: &mut Context<Value>,
    state: [U32Wrapper<Var>; 8],
    w: [U32Wrapper<Var>; SHA256_ROUNDS_PER_GROUP],
    group: usize,
) -> [U32Wrapper<Var>; 8] {
    assert!(group < SHA256_ROUNDS_GATES_PER_BLOCK, "Invalid SHA-256 rounds group {group}");
    let state_values = state.map(|word| ctx.get(*word.raw()).unpack_u32());
    let w_values = w.map(|word| ctx.get(*word.raw()).unpack_u32());
    let state_out = sha256_rounds_u32(state_values, w_values, group)
        .map(|word| ctx.new_var(*Value::pack_u32(word).raw()));

    ctx.stats.sha256_rounds += 1;
    ctx.circuit.sha256_rounds.push(Sha256Rounds {
        state_in: state.map(|word| word.raw().idx),
        w: w.map(|word| word.raw().idx),
        group,
        state_out: state_out.map(|var| var.idx),
    });

    state_out.map(U32Wrapper::new_unsafe)
}

/// Adds a `U32Add` gate to the circuit: `a + b mod 2^32`.
/// Inputs and outputs are all encoded as `(low_u16, high_u16, 0, 0)` in QM31.
pub fn u32_add<Value: IValue>(
    ctx: &mut Context<Value>,
    a: U32Wrapper<Var>,
    b: U32Wrapper<Var>,
) -> U32Wrapper<Var> {
    let a_value = ctx.get(*a.raw()).unpack_u32();
    let b_value = ctx.get(*b.raw()).unpack_u32();
    let out = ctx.new_var(*Value::pack_u32(a_value.wrapping_add(b_value)).raw());

    ctx.stats.u32_add += 1;
    ctx.circuit.u32_add.push(U32Add { in0: a.raw().idx, in1: b.raw().idx, out: out.idx });

    U32Wrapper::new_unsafe(out)
}
