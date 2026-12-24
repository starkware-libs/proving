use circuit_common::finalize::pad_context;
use circuit_common::preprocessed::PreprocessedCircuit;
use circuit_verifier::circuit_claim::{
    CircuitInteractionElements, column_log_sizes_per_tree, logup_sum,
};
use circuit_verifier::circuit_components::ComponentId;
use circuit_verifier::component_log_sizes::ComponentLogSizes;
use circuit_verifier::statement::INTERACTION_POW_BITS;
use circuit_verifier::verify::{CircuitConfig, verify_circuit};
use circuit_verifier::zk_blinding::add_zk_blinding;
use circuits::blake::{blake_g_gate, blake2s, m31_to_u32, triple_xor};
use circuits::context::{Context, FinalizedContext, Var};
use circuits::eval;
use circuits::hash::HashValue;
use circuits::ivalue::{IValue, qm31_from_u32s};
use circuits::ops::{Guess, guess, permute};
use circuits::sha256::{
    SHA256_IV, SHA256_ROUNDS_PER_GROUP, sha256_bytes, sha256_pad, sha256_rounds, sha256_rounds_u32,
    sha256_schedule, sha256_schedule_u32, u32_add,
};
use circuits::test_utils::guess_m31_from_u32;
use circuits::utils::pack_be_u32s;
use circuits::wrappers::{M31Wrapper, U32Wrapper};
use expect_test::expect;
use itertools::Itertools;
use num_traits::{One, Zero};
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use stwo::core::channel::{Channel, MerkleChannel};
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;
use stwo::core::pcs::CommitmentSchemeVerifier;
use stwo::core::vcs_lifted::blake2_merkle::{Blake2sMerkleChannel, Blake2sMerkleHasher};
use stwo::core::vcs_lifted::poseidon252_merkle::Poseidon252MerkleChannel;
use stwo::prover::backend::BackendForChannel;
use stwo::prover::backend::simd::SimdBackend;

use crate::circuit_air::circuit_components::CircuitComponents;
use crate::circuit_hash::compute_circuit_hash;
use crate::prover::{CircuitProof, CircuitProver, prepare_circuit_proof_for_circuit_verifier};
use crate::test_utils::{
    build_sha256_context, preprocessed_root_from_proof, prove_for_circuit_verifier,
};
// Not a power of 2 so that we can test component padding.
const N: usize = 1030;

/// Copies `words` into the context's reserved output wires, cycling through them to
/// fill the digest width. A circuit verified by the circuit verifier outputs a 256-bit digest;
/// these test circuits have no digest of their own, so any `u32`-encoded wires will do.
fn set_digest_outputs(context: &mut Context<QM31>, words: &[U32Wrapper<Var>]) {
    context.set_outputs(&HashValue(std::array::from_fn(|i| words[i % words.len()])));
}

pub fn build_fibonacci_context() -> Context<QM31> {
    let mut context = Context::<QM31>::new();

    let (mut a, mut b) = (guess(&mut context, QM31::zero()), guess(&mut context, QM31::one()));
    for _ in 2..N {
        (a, b) = (b, eval!(&mut context, (a) + (b)));
    }

    expect![["
        (809871181 + 0i) + (0 + 0i)u
    "]]
    .assert_debug_eq(&context.get(b));
    let out = m31_to_u32(&mut context, M31Wrapper::new_unsafe(b));
    set_digest_outputs(&mut context, &[out]);

    context
}

pub fn build_permutation_context() -> Context<QM31> {
    let mut context = Context::<QM31>::new();

    let a = guess(&mut context, qm31_from_u32s(0, 2, 0, 2));
    let b = guess(&mut context, qm31_from_u32s(1, 1, 1, 1));

    let outputs = permute(&mut context, &[a, b], IValue::sort_by_u_coordinate);
    let _outputs = permute(&mut context, &outputs, IValue::sort_by_u_coordinate);
    let out = U32Wrapper::const_u32(&mut context, 0);
    set_digest_outputs(&mut context, &[out]);

    context
}

pub fn build_blake_context() -> Context<QM31> {
    let mut context = Context::<QM31>::new();
    context.enable_assert_eq_on_eval();

    let mut inputs: Vec<Var> = vec![];
    let n_inputs = 9;
    let n_bytes = n_inputs * 16;
    let n_blakes = 15;
    for i in 0..n_inputs {
        inputs.push(guess(
            &mut context,
            qm31_from_u32s(4 * i + 82, 4 * i + 83, 4 * i + 84, 4 * i + 85),
        ));
    }
    for _ in 0..n_blakes {
        let output = blake2s(&mut context, &inputs, n_bytes as usize).0;
        eval!(&mut context, (*output[0].raw()) + (*output[1].raw()));
        eval!(&mut context, (*output[2].raw()) + (*output[3].raw()));
        eval!(&mut context, (*output[4].raw()) + (*output[5].raw()));
        eval!(&mut context, (*output[6].raw()) + (*output[7].raw()));
    }
    let out = U32Wrapper::const_u32(&mut context, 0);
    set_digest_outputs(&mut context, &[out]);

    context
}

pub fn build_triple_xor_context() -> Context<QM31> {
    let mut context = Context::<QM31>::new();

    // Inputs are u32 values packed as (low_16, high_16, 0, 0).
    // 42 ^ 17 ^ 55 = 12
    let a = QM31::pack_u32(42).guess(&mut context);
    let b = QM31::pack_u32(17).guess(&mut context);
    let c = QM31::pack_u32(55).guess(&mut context);
    let out = triple_xor(&mut context, a, b, c);
    expect![["
        U32((12 + 0i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out.get_value(&context));

    // 0x10000 ^ 0x20000 ^ 0x30001 = 1
    let a = QM31::pack_u32(0x10000).guess(&mut context);
    let b = QM31::pack_u32(0x20000).guess(&mut context);
    let c = QM31::pack_u32(0x30001).guess(&mut context);
    let out = triple_xor(&mut context, a, b, c);
    expect![["
        U32((1 + 0i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out.get_value(&context));

    // 0x30005 ^ 0x10007 ^ 0x4000b = 0x60009
    let a = QM31::pack_u32(0x30005).guess(&mut context);
    let b = QM31::pack_u32(0x10007).guess(&mut context);
    let c = QM31::pack_u32(0x4000b).guess(&mut context);
    let out = triple_xor(&mut context, a, b, c);
    expect![["
        U32((9 + 6i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out.get_value(&context));
    set_digest_outputs(&mut context, &[out]);

    context
}

pub fn build_m31_to_u32_context() -> Context<QM31> {
    let mut context = Context::<QM31>::new();

    let a = guess_m31_from_u32(&mut context, 42);
    let out_a = m31_to_u32(&mut context, a);
    expect![["
        U32((42 + 0i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out_a.get_value(&context));

    let b = guess_m31_from_u32(&mut context, 100_000);
    let out_b = m31_to_u32(&mut context, b);
    expect![["
        U32((34464 + 1i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out_b.get_value(&context));

    let c = guess_m31_from_u32(&mut context, 2_000_042);
    let out_c = m31_to_u32(&mut context, c);
    expect![["
        U32((33962 + 30i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out_c.get_value(&context));
    set_digest_outputs(&mut context, &[out_a, out_b, out_c]);

    context
}

pub fn build_blake_g_gate_context() -> Context<QM31> {
    let mut context = Context::<QM31>::new();

    // Inputs are u32 values packed as (low_16, high_16, 0, 0).
    // G(305419896, 4294967295, 2147483647, 123456789, 987654321, 468798)
    //   => (2827666065, 4146123195, 3407348176, 3638212488)
    let a = QM31::pack_u32(305419896).guess(&mut context);
    let b = QM31::pack_u32(4294967295).guess(&mut context);
    let c = QM31::pack_u32(2147483647).guess(&mut context);
    let d = QM31::pack_u32(123456789).guess(&mut context);
    let f0 = QM31::pack_u32(987654321).guess(&mut context);
    let f1 = QM31::pack_u32(468798).guess(&mut context);

    let [out_a, out_b, out_c, out_d] = blake_g_gate(&mut context, a, b, c, d, f0, f1);
    expect![["
        U32((49809 + 43146i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out_a.get_value(&context));
    expect![["
        U32((53691 + 63264i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out_b.get_value(&context));
    expect![["
        U32((464 + 51992i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out_c.get_value(&context));
    expect![["
        U32((46984 + 55514i) + (0 + 0i)u)
    "]]
    .assert_debug_eq(&out_d.get_value(&context));
    set_digest_outputs(&mut context, &[out_a, out_b, out_c, out_d]);

    context
}

/// A context of `n_gates` `u32_add` gates on random words. Each gate adds two words drawn from four
/// random inputs and the earlier sums, so some sums are used more than once and some never.
pub fn build_u32_add_context(n_gates: usize) -> Context<QM31> {
    let mut rng = SmallRng::seed_from_u64(0);
    let mut context = Context::<QM31>::new();

    let mut words: Vec<(U32Wrapper<Var>, u32)> = (0..4)
        .map(|_| {
            let value = rng.random::<u32>();
            (QM31::pack_u32(value).guess(&mut context), value)
        })
        .collect();
    let mut sums = Vec::with_capacity(n_gates);
    for _ in 0..n_gates {
        let (a, a_value) = words[rng.random_range(0..words.len())];
        let (b, b_value) = words[rng.random_range(0..words.len())];
        let sum = u32_add(&mut context, a, b);
        let sum_value = a_value.wrapping_add(b_value);
        assert_eq!(context.get(*sum.raw()).unpack_u32(), sum_value);
        words.push((sum, sum_value));
        sums.push(sum);
    }
    set_digest_outputs(&mut context, &sums);

    context
}

/// The 6 schedule gates of the padded "abc" block (`W[8c .. 8c+16] → W[8c+16 .. 8c+24]` for
/// `c < 6`, chained through the wires as in a compression) followed by `N_RANDOM_WINDOWS` gates on
/// random windows, whose outputs are unused. The last "abc" gate's outputs are the digest outputs,
/// so the words of every gate have the same number of uses.
pub fn build_sha256_schedule_context() -> Context<QM31> {
    const N_RANDOM_WINDOWS: usize = 20;
    let mut context = Context::<QM31>::new();

    let block: [u32; 16] = pack_be_u32s(&sha256_pad(b"abc")).try_into().unwrap();
    let mut expected_w = block.to_vec();
    let mut w = block.map(|word| QM31::pack_u32(word).guess(&mut context)).to_vec();
    for c in 0..6 {
        let window: [_; 16] = w[8 * c..8 * c + 16].try_into().unwrap();
        w.extend(sha256_schedule(&mut context, window));
        expected_w.extend(sha256_schedule_u32(expected_w[8 * c..8 * c + 16].try_into().unwrap()));
    }
    let w_values = w.iter().map(|word| context.get(*word.raw()).unpack_u32()).collect::<Vec<_>>();
    assert_eq!(w_values, expected_w);
    // FIPS 180-4 example ("abc"): `W[16] = W[0]`, as the other three terms are zero.
    assert_eq!(w_values[16], 0x61626380);
    set_digest_outputs(&mut context, &w[56..64]);

    let mut rng = SmallRng::seed_from_u64(0);
    for _ in 0..N_RANDOM_WINDOWS {
        let window = std::array::from_fn(|_| QM31::pack_u32(rng.random()).guess(&mut context));
        sha256_schedule(&mut context, window);
    }

    context
}

/// The 16 chained `sha256_rounds` gates of the "abc" compression (every `group`, schedule words
/// from the native reference), whose final working state is the output, and 20 gates on random
/// states, schedule words and groups.
pub fn build_sha256_rounds_context() -> Context<QM31> {
    let mut context = Context::<QM31>::new();

    // The schedule `W[0..64]` of the single "abc" block.
    let mut w = pack_be_u32s(&sha256_pad(b"abc"));
    assert_eq!(w.len(), 16);
    while w.len() < 64 {
        let window = w[w.len() - 16..].try_into().unwrap();
        w.extend(sha256_schedule_u32(window));
    }
    assert_eq!(w.len(), 64);

    let mut expected = SHA256_IV;
    let mut state = SHA256_IV.map(|word| U32Wrapper::const_u32(&mut context, word));
    for (group, w) in w.as_chunks::<SHA256_ROUNDS_PER_GROUP>().0.iter().enumerate() {
        let w_vars = w.map(|word| U32Wrapper::const_u32(&mut context, word));
        state = sha256_rounds(&mut context, state, w_vars, group);
        expected = sha256_rounds_u32(expected, *w, group);
    }
    assert_eq!(state.map(|word| context.get(*word.raw()).unpack_u32()), expected);
    // With the feed-forward, the working state gives the FIPS 180-4 digest of "abc".
    assert_eq!(
        std::array::from_fn(|i| SHA256_IV[i].wrapping_add(expected[i])),
        sha256_bytes(b"abc")
    );

    let mut rng = SmallRng::seed_from_u64(0);
    for _ in 0..20 {
        let state_in = std::array::from_fn(|_| U32Wrapper::const_u32(&mut context, rng.random()));
        let w = std::array::from_fn(|_| U32Wrapper::const_u32(&mut context, rng.random()));
        let group = rng.random_range(0..64 / SHA256_ROUNDS_PER_GROUP);
        sha256_rounds(&mut context, state_in, w, group);
    }
    set_digest_outputs(&mut context, &state);

    context
}

/// Verifies a [`CircuitProof`] using the stwo verifier. Asserts that the proof is valid
/// and that the logup sum is zero.
fn stwo_verify<MC: MerkleChannel>(
    circuit_proof: CircuitProof<MC::H>,
    preprocessed_circuit: &PreprocessedCircuit,
) {
    let CircuitProof {
        claim,
        interaction_claim,
        pcs_config,
        stark_proof: proof,
        interaction_pow_nonce,
        channel_salt,
        circuit_hash: _,
    } = circuit_proof;

    let log_sizes = ComponentLogSizes::from_padded_sizes(&preprocessed_circuit.component_sizes);

    let log_blowup_factor = pcs_config.fri_params.log_blowup_factor;
    let verifier_channel = &mut MC::C::default();
    verifier_channel.mix_felts(&[channel_salt.into()]);
    pcs_config.fri_params.mix_into(verifier_channel);
    let commitment_scheme = &mut CommitmentSchemeVerifier::<MC>::new(pcs_config);

    let [trace_log_sizes, interaction_log_sizes] = column_log_sizes_per_tree(&log_sizes);

    commitment_scheme.commit(
        proof.proof.commitments[0],
        &preprocessed_circuit.preprocessed_trace.log_sizes().values().copied().collect::<Vec<_>>(),
        verifier_channel,
    );
    let preprocessed_root = proof.proof.commitments[0];
    let circuit_hash =
        compute_circuit_hash::<MC::H>(&log_sizes, log_blowup_factor, preprocessed_root);
    MC::mix_hash(verifier_channel, circuit_hash);
    claim.mix_into(verifier_channel);
    commitment_scheme.commit(proof.proof.commitments[1], &trace_log_sizes, verifier_channel);

    verifier_channel.verify_pow_nonce(INTERACTION_POW_BITS, interaction_pow_nonce);

    verifier_channel.mix_u64(interaction_pow_nonce);
    let interaction_elements = CircuitInteractionElements::draw(verifier_channel);

    interaction_claim.mix_into(verifier_channel);

    commitment_scheme.commit(proof.proof.commitments[2], &interaction_log_sizes, verifier_channel);

    // Build components for constraint verification.
    let components = CircuitComponents::new(
        &interaction_elements,
        &interaction_claim,
        &log_sizes,
        &preprocessed_circuit.preprocessed_trace.ids(),
    );
    stwo::core::verifier::verify_ex(
        &components.components(),
        verifier_channel,
        commitment_scheme,
        proof.proof,
        true,
    )
    .unwrap();

    assert_eq!(logup_sum(&claim, &interaction_claim, &interaction_elements,), QM31::zero());
}

/// Proves `context`'s circuit and verifies the proof with the stwo verifier, both under `MC`.
fn prove_and_stark_verify<MC: MerkleChannel>(mut context: FinalizedContext<QM31>)
where
    SimdBackend: BackendForChannel<MC>,
{
    context.validate_circuit();

    let prover = CircuitProver::<MC>::new(&mut context, FriParams::test_params());
    let circuit_proof = prover.prove_circuit(context.values()).unwrap();
    stwo_verify::<MC>(circuit_proof, prover.preprocessed_circuit());
}

#[test]
fn test_prove_and_stark_verify_poseidon252_channel() {
    prove_and_stark_verify::<Poseidon252MerkleChannel>(build_fibonacci_context().finalize(false));
}

#[test]
fn test_prove_and_stark_verify_blake_gate_context() {
    prove_and_stark_verify::<Blake2sMerkleChannel>(build_blake_context().finalize(false));
}

#[test]
fn test_prove_and_stark_verify_permutation_context() {
    prove_and_stark_verify::<Blake2sMerkleChannel>(build_permutation_context().finalize(false));
}

#[test]
fn test_prove_and_stark_verify_fibonacci_context() {
    prove_and_stark_verify::<Blake2sMerkleChannel>(build_fibonacci_context().finalize(false));
}

#[test]
fn test_prove_and_stark_verify_triple_xor_context() {
    prove_and_stark_verify::<Blake2sMerkleChannel>(build_triple_xor_context().finalize(false));
}

#[test]
fn test_prove_and_stark_verify_m31_to_u32_context() {
    prove_and_stark_verify::<Blake2sMerkleChannel>(build_m31_to_u32_context().finalize(false));
}

#[test]
fn test_prove_and_stark_verify_blake_g_gate_context() {
    prove_and_stark_verify::<Blake2sMerkleChannel>(build_blake_g_gate_context().finalize(false));
}

/// 1 and 40 gates pad to a `u32_add` component of 16 and 64 rows.
#[test]
fn test_prove_and_stark_verify_u32_add_context() {
    for (n_gates, expected_log_size) in [(1, 4), (40, 6)] {
        let mut context = build_u32_add_context(n_gates).finalize(false);
        context.validate_circuit();

        let prover =
            CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
        let component_log_sizes = &prover.circuit_config().component_log_sizes;
        assert_eq!(component_log_sizes.get(ComponentId::U32Add), Some(expected_log_size));

        let circuit_proof = prover.prove_circuit(context.values()).unwrap();
        stwo_verify::<Blake2sMerkleChannel>(circuit_proof, prover.preprocessed_circuit());
    }
}

#[test]
fn test_prove_and_stark_verify_sha256_schedule_context() {
    let context = build_sha256_schedule_context().finalize(false);
    assert_eq!(context.circuit().sha256_schedule.len(), 26);
    prove_and_stark_verify::<Blake2sMerkleChannel>(context);
}

#[test]
fn test_prove_and_stark_verify_sha256_rounds_context() {
    prove_and_stark_verify::<Blake2sMerkleChannel>(build_sha256_rounds_context().finalize(false));
}

/// The full SHA-256 of a 1-block ("abc") and a 3-block message: `u32_add`, `sha256_schedule` and
/// `sha256_rounds` together, with the digest as the proof's output.
#[test]
fn test_prove_and_stark_verify_sha256_context() {
    // FIPS 180-4 example "abc".
    assert_eq!(
        sha256_bytes(b"abc"),
        [
            0xba7816bf, 0x8f01cfea, 0x414140de, 0x5dae2223, 0xb00361a3, 0x96177a9c, 0xb410ff61,
            0xf20015ad
        ]
    );
    // 150 bytes: 3 blocks once padded, ending in a partial word.
    let three_block_message: Vec<u8> = (0..150u32).map(|i| (i * 37 + 11) as u8).collect();

    for (message, n_blocks) in [(b"abc".as_slice(), 1), (three_block_message.as_slice(), 3)] {
        let mut context = build_sha256_context(message).finalize(false);
        let circuit = context.circuit();
        assert_eq!(circuit.sha256_rounds.len(), 16 * n_blocks);
        assert_eq!(circuit.sha256_schedule.len(), 6 * n_blocks);
        assert_eq!(circuit.u32_add.len(), 8 * n_blocks);
        context.validate_circuit();

        let prover =
            CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
        // The padded context too.
        context.validate_circuit();
        let circuit_proof = prover.prove_circuit(context.values()).unwrap();
        assert_eq!(circuit_proof.claim.output_digest, sha256_bytes(message));
        stwo_verify::<Blake2sMerkleChannel>(circuit_proof, prover.preprocessed_circuit());
    }
}

/// Verifies a [`CircuitProof`] using the circuit verifier. Requires the expected
/// `preprocessed_root` of the preprocessed trace. Returns the verifier circuit.
pub fn circuit_verify(
    circuit_proof: CircuitProof<Blake2sMerkleHasher>,
    preprocessed_circuit: &PreprocessedCircuit,
    preprocessed_root: [u32; 8],
) -> FinalizedContext<QM31> {
    let circuit_config = CircuitConfig::padded_to(
        circuit_proof.pcs_config.fri_params,
        &preprocessed_circuit.component_sizes,
    );
    assert_eq!(circuit_config.pcs_config(), circuit_proof.pcs_config);
    assert_eq!(
        circuit_config.preprocessed_column_log_sizes(),
        preprocessed_circuit.preprocessed_trace.log_sizes()
    );
    let (proof, public_data) =
        prepare_circuit_proof_for_circuit_verifier(circuit_proof, &circuit_config);
    verify_circuit(circuit_config, preprocessed_root.into(), proof, public_data).unwrap()
}

#[test]
fn test_prove_and_circuit_verify_triple_xor_context() {
    let mut triple_xor_context = build_triple_xor_context().finalize(false);
    triple_xor_context.validate_circuit();

    let prover = CircuitProver::<Blake2sMerkleChannel>::new(
        &mut triple_xor_context,
        FriParams::test_params(),
    );
    let circuit_proof = prover.prove_circuit(triple_xor_context.values()).unwrap();
    let preprocessed_root = preprocessed_root_from_proof(&circuit_proof);
    expect![
        "[3108580124, 1195472639, 406742981, 4043963605, 410011815, 3851714429, 3026550905, \
         53533403]"
    ]
    .assert_eq(&format!("{preprocessed_root:?}"));
    circuit_verify(circuit_proof, prover.preprocessed_circuit(), preprocessed_root);
}

#[test]
fn test_prove_and_circuit_verify_fibonacci_context() {
    let mut fibonacci_context = build_fibonacci_context().finalize(false);
    fibonacci_context.validate_circuit();

    let prover = CircuitProver::<Blake2sMerkleChannel>::new(
        &mut fibonacci_context,
        FriParams::test_params(),
    );
    let circuit_proof = prover.prove_circuit(fibonacci_context.values()).unwrap();
    let preprocessed_root = preprocessed_root_from_proof(&circuit_proof);
    expect![
        "[3839694203, 1426645878, 544260312, 942396420, 1308763733, 2376548999, 3794595096, \
         1471736858]"
    ]
    .assert_eq(&format!("{preprocessed_root:?}"));
    circuit_verify(circuit_proof, prover.preprocessed_circuit(), preprocessed_root);
}

#[test]
fn test_prove_and_circuit_verify_m31_to_u32_context() {
    let mut m31_to_u32_context = build_m31_to_u32_context().finalize(false);
    m31_to_u32_context.validate_circuit();

    let prover = CircuitProver::<Blake2sMerkleChannel>::new(
        &mut m31_to_u32_context,
        FriParams::test_params(),
    );
    let circuit_proof = prover.prove_circuit(m31_to_u32_context.values()).unwrap();
    let preprocessed_root = preprocessed_root_from_proof(&circuit_proof);
    expect![
        "[777941867, 3859282686, 1287707509, 1563625489, 3325596128, 3095231039, 1694856643, \
         153821658]"
    ]
    .assert_eq(&format!("{preprocessed_root:?}"));
    circuit_verify(circuit_proof, prover.preprocessed_circuit(), preprocessed_root);
}

#[test]
fn test_prove_and_circuit_verify_blake_g_gate_context() {
    let mut blake_g_gate_context = build_blake_g_gate_context().finalize(false);
    blake_g_gate_context.validate_circuit();

    let prover = CircuitProver::<Blake2sMerkleChannel>::new(
        &mut blake_g_gate_context,
        FriParams::test_params(),
    );
    let circuit_proof = prover.prove_circuit(blake_g_gate_context.values()).unwrap();
    let preprocessed_root = preprocessed_root_from_proof(&circuit_proof);
    expect![
        "[2845429778, 2218835085, 1205125096, 2501607039, 240595925, 1726247725, 2770929447, \
         238604015]"
    ]
    .assert_eq(&format!("{preprocessed_root:?}"));
    circuit_verify(circuit_proof, prover.preprocessed_circuit(), preprocessed_root);
}

#[test]
fn test_prove_and_circuit_verify_u32_add_context() {
    let mut u32_add_context = build_u32_add_context(40).finalize(false);
    u32_add_context.validate_circuit();

    let prover =
        CircuitProver::<Blake2sMerkleChannel>::new(&mut u32_add_context, FriParams::test_params());
    let circuit_proof = prover.prove_circuit(u32_add_context.values()).unwrap();
    let preprocessed_root = preprocessed_root_from_proof(&circuit_proof);
    expect![
        "[3852528169, 3522646397, 4029261127, 849294899, 2579394953, 3691482953, 1452979516, \
         21284729]"
    ]
    .assert_eq(&format!("{preprocessed_root:?}"));
    circuit_verify(circuit_proof, prover.preprocessed_circuit(), preprocessed_root);
}

#[test]
fn test_pad_context() {
    let mut context = build_fibonacci_context().finalize(false);
    pad_context(&mut context);

    let circuit = context.circuit();
    assert!(circuit.permutation.is_empty());
    let qm31_ops = circuit.n_qm31_ops_rows();
    assert!(qm31_ops.is_power_of_two());
    context.validate_circuit();
}

/// A circuit without SHA-256 gates declares the eleven mandatory components only: its proof
/// has a claimed sum and trace and interaction columns for those eleven, and none for the absent
/// SHA-256 components.
#[test]
fn test_circuit_without_sha256_has_the_eleven_mandatory_components() {
    let mut context = build_fibonacci_context().finalize(false);
    let prover = CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
    let component_log_sizes = &prover.circuit_config().component_log_sizes;
    let mandatory = ComponentId::ALL.into_iter().filter(|id| !id.is_optional()).collect_vec();
    assert_eq!(mandatory.len(), 11);
    assert!(component_log_sizes.ids().eq(mandatory.iter().copied()));

    let circuit_proof = prover.prove_circuit(context.values()).unwrap();
    assert_eq!(circuit_proof.interaction_claim.claimed_sums.len(), 11);
    let evaluators = mandatory.iter().map(|id| id.evaluator::<QM31>()).collect_vec();
    let sampled_values = &circuit_proof.stark_proof.proof.sampled_values;
    assert_eq!(
        sampled_values[1].len(),
        evaluators.iter().map(|e| e.trace_columns()).sum::<usize>()
    );
    assert_eq!(
        sampled_values[2].len(),
        evaluators.iter().map(|e| e.interaction_columns()).sum::<usize>()
    );
}

/// Proves a blinded circuit with SHA-256 gates and verifies the proof with the circuit verifier.
#[test]
fn test_prove_and_circuit_verify_blinded_sha256_context() {
    let mut context = build_sha256_context(b"abc").finalize(false);
    add_zk_blinding(&mut context, [7; 32], 1);
    context.validate_circuit();

    let (circuit_config, preprocessed_root, proof, public_data) =
        prove_for_circuit_verifier(context);
    verify_circuit(circuit_config, preprocessed_root.into(), proof, public_data).unwrap();
}
