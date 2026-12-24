use itertools::Itertools;
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use rstest::rstest;
use sha2::{Digest, Sha256};
use stwo::core::fields::qm31::QM31;
use stwo::core::utils::SliceExt;

use crate::circuit::Circuit;
use crate::context::{Context, TraceContext, Var};
use crate::ivalue::{IValue, NoValue};
use crate::ops::{Guess, eq};
use crate::sha256::{
    SHA256_IV, SHA256_K, SHA256_ROUNDS_GATES_PER_BLOCK, SHA256_ROUNDS_PER_GROUP,
    SHA256_SCHEDULE_GATES_PER_BLOCK, sha256_bytes, sha256_compress, sha256_compress_u32,
    sha256_pad, sha256_round_u32, sha256_rounds_u32, sha256_schedule_u32, sha256_u32s, u32_add,
};
use crate::utils::pack_be_u32s;
use crate::wrappers::U32Wrapper;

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

#[rstest]
#[case::empty(0)]
#[case::one_byte(1)]
#[case::one_block_max(55)]
#[case::two_blocks_min(56)]
#[case::two_blocks_unaligned(63)]
#[case::two_blocks_aligned(64)]
#[case::two_blocks_max(119)]
#[case::three_blocks_min(120)]
#[case::three_blocks(130)]
#[case::three_blocks_max(183)]
fn test_sha256_u32s_blocks(#[case] n_bytes: usize) {
    let mut rng = SmallRng::seed_from_u64(n_bytes as u64);
    let msg: Vec<u8> = (0..n_bytes).map(|_| rng.random()).collect();
    check_sha256_u32s(&msg);
}

/// Every length up to a little past the first block boundary, so every `n_bytes % 4` is hashed
/// in one and two blocks.
#[test]
fn test_sha256_u32s_all_short_lengths() {
    let mut rng = SmallRng::seed_from_u64(2);
    for n_bytes in 0..=70 {
        let msg: Vec<u8> = (0..n_bytes).map(|_| rng.random()).collect();
        check_sha256_u32s(&msg);
    }
}

/// The unused low bytes of the last message word do not affect the digest: a prover who guesses
/// that word cannot change the hashed message through them.
#[rstest]
#[case::one_byte(1)]
#[case::two_bytes(2)]
#[case::three_bytes(3)]
#[case::one_block_max(55)]
#[case::two_blocks_min(57)]
#[case::pad_byte_ends_block(63)]
#[case::tail_starts_block(65)]
#[case::tail_starts_block_3(67)]
fn test_sha256_u32s_ignores_junk_in_tail_word(#[case] n_bytes: usize) {
    let mut rng = SmallRng::seed_from_u64(n_bytes as u64);
    let msg: Vec<u8> = (0..n_bytes).map(|_| rng.random()).collect();
    for junk in [u32::MAX, 0x0101_0101, rng.random::<u32>() | 1] {
        check_sha256_u32s_ignores_junk(&msg, junk);
    }
}

#[test]
fn test_sha256_u32s_abc_ignores_junk_in_tail_word() {
    for junk in [0xff, 0x01, 0x5a] {
        check_sha256_u32s_ignores_junk(b"abc", junk);
    }
}

#[test]
fn test_sha256_u32s_fips_vectors() {
    check_sha256_u32s(b"abc");
    check_sha256_u32s(TWO_BLOCK_MSG);
}

#[test]
fn test_sha256_u32s_random_lengths() {
    let mut rng = SmallRng::seed_from_u64(0);
    let lengths: Vec<usize> = (0..50).map(|_| rng.random_range(0..200)).collect();
    assert!(lengths.iter().any(|n| n % 4 == 0) && lengths.iter().any(|n| n % 4 != 0));
    for n_bytes in lengths {
        let msg: Vec<u8> = (0..n_bytes).map(|_| rng.random()).collect();
        check_sha256_u32s(&msg);
    }
}

#[test]
fn test_sha256_compress_random() {
    let mut rng = SmallRng::seed_from_u64(1);
    for _ in 0..4 {
        let state: [u32; 8] = rng.random();
        let block: [u32; 16] = rng.random();

        let mut ctx = TraceContext::default();
        let state_vars = state.map(QM31::pack_u32).guess(&mut ctx);
        let block_vars = block.map(QM31::pack_u32).guess(&mut ctx);
        let out = sha256_compress(&mut ctx, state_vars, block_vars);

        assert_counts(&ctx, 1);
        assert_eq_in_circuit(&mut ctx, &out, &sha256_compress_u32(state, block));
        finalize_and_check(ctx);
    }
}

/// The gates of one compression are emitted in a fixed order (the schedule gates, then the rounds
/// gates, then the feed-forward additions) and wired accordingly.
#[test]
fn test_sha256_compress_gate_order() {
    let mut ctx = TraceContext::default();
    let state = [0; 8].map(QM31::pack_u32).guess(&mut ctx);
    let block = [0; 16].map(QM31::pack_u32).guess(&mut ctx);
    let out = sha256_compress(&mut ctx, state, block);
    let circuit = &ctx.circuit;

    let mut w = block.map(|word| word.raw().idx).to_vec();
    for (c, gate) in circuit.sha256_schedule.iter().enumerate() {
        assert_eq!(gate.window.as_slice(), &w[8 * c..8 * c + 16]);
        w.extend(gate.out);
    }
    let mut working = state.map(|word| word.raw().idx);
    for (g, gate) in circuit.sha256_rounds.iter().enumerate() {
        assert_eq!(gate.group, g);
        assert_eq!(gate.state_in, working);
        assert_eq!(gate.w.as_slice(), &w[4 * g..4 * g + 4]);
        working = gate.state_out;
    }
    for (i, gate) in circuit.u32_add.iter().enumerate() {
        assert_eq!(
            (gate.in0, gate.in1, gate.out),
            (state[i].raw().idx, working[i], out[i].raw().idx)
        );
    }
}

/// The circuit topology does not depend on the values.
#[test]
fn test_sha256_u32s_topology_without_values() {
    const N_BYTES: usize = 70;
    let mut rng = SmallRng::seed_from_u64(2);
    let words: Vec<u32> = (0..N_BYTES.div_ceil(4)).map(|_| rng.random()).collect();

    let mut trace_ctx = TraceContext::default();
    let trace_words = words.iter().map(|&w| QM31::pack_u32(w)).collect_vec().guess(&mut trace_ctx);
    sha256_u32s(&mut trace_ctx, &trace_words, N_BYTES);

    let mut ctx = Context::<NoValue>::default();
    let no_value_words = vec![U32Wrapper::from(NoValue); words.len()].guess(&mut ctx);
    sha256_u32s(&mut ctx, &no_value_words, N_BYTES);

    assert_eq!(ctx.circuit, trace_ctx.circuit);
    assert_eq!(ctx.stats, trace_ctx.stats);
}

#[test]
fn test_u32_add_wraps() {
    let mut ctx = TraceContext::default();
    let [a, b] = [0xffff_fff0, 0x0001_0020].map(QM31::pack_u32).guess(&mut ctx);
    let out = u32_add(&mut ctx, a, b);
    assert_eq!(ctx.stats.u32_add, 1);
    assert_eq_in_circuit(&mut ctx, &[out], &[0x0001_0010]);
    finalize_and_check(ctx);
}

#[test]
#[should_panic(expected = "Cannot hash 5 bytes from 1 message words")]
fn test_sha256_u32s_wrong_word_count() {
    let mut ctx = TraceContext::default();
    let words = vec![QM31::pack_u32(0)].guess(&mut ctx);
    sha256_u32s(&mut ctx, &words, 5);
}

/// Asserts that within each `sha256_schedule` and `sha256_rounds` gate, every yielded word has
/// the same (non-zero) number of uses: the components have one shared multiplicity column.
fn assert_shared_multiplicities(circuit: &Circuit) {
    let (n_uses, _) = circuit.compute_multiplicities();
    let schedule_outputs = circuit.sha256_schedule.iter().map(|gate| gate.out.as_slice());
    let rounds_outputs = circuit.sha256_rounds.iter().map(|gate| gate.state_out.as_slice());
    for out in schedule_outputs.chain(rounds_outputs) {
        let uses = out.iter().map(|&var| n_uses[var]).collect_vec();
        assert!(uses.iter().all_equal(), "Outputs {out:?} have uses {uses:?}");
        assert_ne!(uses[0], 0, "Outputs {out:?} are unused");
    }
}

/// Asserts the gate and `Stats` counts of `n_blocks` compressions.
fn assert_counts<Value: IValue>(ctx: &Context<Value>, n_blocks: usize) {
    assert_eq!(ctx.circuit.sha256_schedule.len(), n_blocks * SHA256_SCHEDULE_GATES_PER_BLOCK);
    assert_eq!(ctx.circuit.sha256_rounds.len(), n_blocks * SHA256_ROUNDS_GATES_PER_BLOCK);
    assert_eq!(ctx.circuit.u32_add.len(), n_blocks * 8);
    assert_eq!(SHA256_SCHEDULE_GATES_PER_BLOCK, 6);
    assert_eq!(SHA256_ROUNDS_GATES_PER_BLOCK, 16);
    assert_eq!(ctx.stats.sha256_compressions, n_blocks);
    assert_eq!(ctx.stats.sha256_schedule, ctx.circuit.sha256_schedule.len());
    assert_eq!(ctx.stats.sha256_rounds, ctx.circuit.sha256_rounds.len());
    assert_eq!(ctx.stats.u32_add, ctx.circuit.u32_add.len());
}

/// Constrains `out` to equal the guessed `expected` words, so the outputs are used and their
/// values checked by the circuit.
fn assert_eq_in_circuit(ctx: &mut TraceContext, out: &[U32Wrapper<Var>], expected: &[u32]) {
    for (out, &expected) in out.iter().zip_eq(expected) {
        assert_eq!(ctx.get(*out.raw()).unpack_u32(), expected);
        let expected = QM31::pack_u32(expected).guess(ctx);
        eq(ctx, *out.raw(), *expected.raw());
    }
}

/// Finalizes `ctx` and checks the circuit: every variable yielded once and used, all gates
/// satisfied, and the shared-multiplicity rule.
fn finalize_and_check(ctx: TraceContext) {
    let ctx = ctx.finalize(true);
    ctx.circuit().check_yields();
    ctx.check_vars_used();
    ctx.validate_circuit();
    assert_shared_multiplicities(ctx.circuit());
}

/// Hashes `msg` with [`sha256_u32s`] and checks it against [`sha256_bytes`].
fn check_sha256_u32s(msg: &[u8]) {
    let n_blocks = sha256_pad(msg).len() / 64;
    let expected = sha256_bytes(msg);

    let mut ctx = TraceContext::default();
    let words = pack_be_u32s(msg).into_iter().map(QM31::pack_u32).collect_vec().guess(&mut ctx);
    let digest = sha256_u32s(&mut ctx, &words, msg.len());

    assert_counts(&ctx, n_blocks);
    assert_eq_in_circuit(&mut ctx, &digest.0, &expected);
    finalize_and_check(ctx);
}

/// Hashes `msg` with [`sha256_u32s`], with `junk` in the unused low bytes of the last message
/// word, and checks that the circuit is valid and its digest is still [`sha256_bytes`] of `msg`.
fn check_sha256_u32s_ignores_junk(msg: &[u8], junk: u32) {
    let n_tail_bytes = msg.len() % 4;
    assert_ne!(n_tail_bytes, 0, "A message of {} bytes has no unused bytes", msg.len());
    let junk = junk & (u32::MAX >> (8 * n_tail_bytes));
    assert_ne!(junk, 0, "The junk {junk:#x} does not reach the unused bytes");
    let n_blocks = sha256_pad(msg).len() / 64;
    let expected = sha256_bytes(msg);

    let mut words = pack_be_u32s(msg);
    *words.last_mut().unwrap() |= junk;
    let mut ctx = TraceContext::default();
    let words = words.into_iter().map(QM31::pack_u32).collect_vec().guess(&mut ctx);
    let digest = sha256_u32s(&mut ctx, &words, msg.len());

    assert_counts(&ctx, n_blocks);
    assert_eq_in_circuit(&mut ctx, &digest.0, &expected);
    finalize_and_check(ctx);
}
