//! Negative witness tests of the SHA-256 components.
//!
//! Each test proves a small context with cells of one trace row corrupted after the honest witness
//! is computed, and asserts which of the prover's two checks rejects it:
//! - [`Rejection::LogupSum`]: `prove_circuit`'s assertion that the logup sums of all components add
//!   up to zero, i.e. some lookup entry is not matched;
//! - [`Rejection::Constraints`]: `prove_ex`'s check that the composition polynomial agrees with the
//!   trace at the OODS point, i.e. some AIR constraint does not hold on the trace.
//!
//! The corruption hook ([`corruptions`], [`apply`], [`add_range_check_16_inputs`]) is called by the
//! `u32_add`, `sha256_schedule` and `sha256_rounds` witness generators through their `RowHook`, in
//! test builds only. It
//! rewrites a row after the generator computes it honestly and before the generator derives the
//! row's range-check inputs and lookup entries from it, so those follow the corrupted trace as a
//! cheating prover's would: the range-check multiplicities count every in-range limb the corrupted
//! rows use, and a limb outside the table is not counted (it has no entry). A test therefore
//! changes every cell that its corruption makes inconsistent (carries, context values), and the
//! rejection comes from the one check the test targets. The hook is keyed by the address of the
//! context values being proven, so tests proving other values in parallel are unaffected.
//!
//! Coverage of the constraint families of the three components:
//! - behavioural tests here:
//!   - booleanity of the decomposed bits of `sha256_rounds`, in isolation (a bit of `a` set to 2,
//!     recomposition, `Σ0` and `Maj` all preserved);
//!   - the carry equations of `sha256_schedule` (a low carry bit flipped) and of `u32_add` (each
//!     carry bit flipped, and set to 2);
//!   - every `RangeCheck_16` use, in isolation: the limbs of `in0`, `in1` and `out` of `u32_add`,
//!     of `d`, `h` and `w[0..4]` of `sha256_rounds`, and of `window[0]` and `window[9..14)` of
//!     `sha256_schedule`, each word given the non-canonical pair `(lo + 2^16, hi − 1)` (low limb
//!     out of range) and, separately, `(lo, hi + 2^16)` (high limb out of range);
//!   - the `Gate` yields of `sha256_rounds` and `sha256_schedule` (an output limb changed
//!     consistently in the trace and the yield, so the consumers' uses do not match);
//! - not isolated by a behavioural test here:
//!   - booleanity of the `sha256_schedule` bits and of the deduced sum and carry bits of all three
//!     components, and the recompositions of the decomposed words and of the output limbs (the
//!     `Gate` tests above also break the latter, but the logup check rejects first). The airs
//!     `*_shape` tests in `crates/airs/src/circuit/tests.rs` pin only aggregate facts: the total
//!     constraint count of `sha256_rounds` (540) and the maximum constraint degree of each
//!     component (3 for `sha256_rounds` and `sha256_schedule`, 2 for `u32_add`). They do not pin
//!     any of these families on its own;
//!   - the `Σ0`, `Σ1`, `σ0`, `σ1`, `Ch` and `Maj` bit polynomials and the round constants: the airs
//!     run-mode tests (`test_sha256_rounds_rejects_wrong_round_constants`, the
//!     `*_rejects_wrong_output` tests) and the honest proofs of `prover_test.rs`;
//!   - the number of `RangeCheck_16` uses per row: `test_sha256_relation_uses` in
//!     `crates/circuit_verifier/src/statement_test.rs` and the airs `*_shape` tests.

use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

use circuit_verifier::circuit_components::ComponentId;
use circuits::circuit::Circuit;
use circuits::context::{Context, FinalizedContext, Var};
use circuits::hash::HashValue;
use circuits::ivalue::IValue;
use circuits::ops::{eq, guess};
use circuits::sha256::{SHA256_K, sha256_round_u32, sha256_rounds, sha256_schedule, u32_add};
use circuits::wrappers::U32Wrapper;
use num_traits::One;
use stwo::core::fields::m31::M31;
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
use stwo::prover::ProvingError;
use stwo::prover::backend::simd::m31::{N_LANES, PackedM31};

use crate::prover::CircuitProver;
use crate::test_utils::{build_sha256_context, panic_message};
use crate::witness::components::range_check_16;

/// Rewrites the cells of one trace row, given as all the component's trace columns from 0.
type CorruptRow = Arc<dyn Fn(&mut [M31]) + Send + Sync>;

/// A corruption of row `row` of `component`'s trace, when proving the context values at address
/// `values`.
#[derive(Clone)]
pub struct Corruption {
    values: usize,
    component: ComponentId,
    row: usize,
    corrupt: CorruptRow,
}

static CORRUPTIONS: Mutex<Vec<Corruption>> = Mutex::new(Vec::new());

/// The corruptions registered for `component` when proving `context_values`.
pub fn corruptions(context_values: &[QM31], component: ComponentId) -> Vec<Corruption> {
    let values = context_values.as_ptr() as usize;
    CORRUPTIONS
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c.values == values && c.component == component)
        .cloned()
        .collect()
}

/// Applies the corruptions of the rows in packed row `packed_row` to its columns `columns` (the
/// component's trace columns from 0, or a prefix of them).
pub fn apply(corruptions: &[Corruption], packed_row: usize, columns: &mut [PackedM31]) {
    for c in corruptions.iter().filter(|c| c.row / N_LANES == packed_row) {
        let lane = c.row % N_LANES;
        let mut row: Vec<M31> = columns.iter().map(|column| column.to_array()[lane]).collect();
        (c.corrupt)(&mut row);
        for (column, value) in columns.iter_mut().zip(row) {
            let mut lanes = column.to_array();
            lanes[lane] = value;
            *column = PackedM31::from_array(lanes);
        }
    }
}

/// Adds a component's range-check inputs `inputs` to `state`, as
/// [`range_check_16::ClaimGenerator::add_packed_inputs`] does when `corruptions` is empty.
/// Otherwise only the limbs below 2^16 are counted: the table has no entry for a larger limb, so
/// the use of a corrupted out-of-range limb stays unmatched, and every in-range limb the corrupted
/// rows use is counted, as a cheating prover would count it.
pub fn add_range_check_16_inputs(
    state: &range_check_16::ClaimGenerator,
    inputs: &[range_check_16::PackedInputType],
    corruptions: &[Corruption],
) {
    if corruptions.is_empty() {
        state.add_packed_inputs(inputs, 0);
        return;
    }
    for [limbs] in inputs {
        for limb in limbs.to_array() {
            if limb.0 < 1 << 16 {
                state.mults[0].increase_at(limb.0);
            }
        }
    }
}

/// The corruption of the single cell `column` of a row by `corrupt`.
fn cell(column: usize, corrupt: fn(M31) -> M31) -> impl Fn(&mut [M31]) + Send + Sync + 'static {
    move |cells: &mut [M31]| cells[column] = corrupt(cells[column])
}

/// The check of the prover that rejected a corrupted witness.
#[derive(Debug, PartialEq, Eq)]
enum Rejection {
    LogupSum,
    Constraints,
}

/// Proves `values` with row `row` of `component` corrupted by `corrupt` and returns the check that
/// rejected the witness. Panics if the prover produces a proof.
fn prove_corrupted(
    prover: &CircuitProver<Blake2sMerkleChannel>,
    values: &[QM31],
    component: ComponentId,
    row: usize,
    corrupt: impl Fn(&mut [M31]) + Send + Sync + 'static,
) -> Rejection {
    let address = values.as_ptr() as usize;
    let corrupt = Arc::new(corrupt);
    CORRUPTIONS.lock().unwrap().push(Corruption { values: address, component, row, corrupt });
    let result = catch_unwind(AssertUnwindSafe(|| prover.prove_circuit(values)));
    CORRUPTIONS.lock().unwrap().retain(|c| c.values != address);

    match result {
        Ok(Ok(_)) => panic!("the prover proved a corrupted witness"),
        Ok(Err(ProvingError::ConstraintsNotSatisfied)) => Rejection::Constraints,
        Ok(Err(error)) => panic!("unexpected proving error: {error}"),
        Err(payload) => {
            let message = panic_message(payload);
            // The logup-sum assertion of `prove_circuit`.
            assert!(message.contains("the logup sum is not zero"), "unexpected panic: {message}");
            Rejection::LogupSum
        }
    }
}

/// Proves `sha256_u32s("abc")` with row `row` of `component` corrupted by `corrupt` and returns the
/// check that rejected it.
fn prove_corrupted_abc(
    component: ComponentId,
    row: usize,
    corrupt: impl Fn(&mut [M31]) + Send + Sync + 'static,
) -> Rejection {
    let mut context = build_sha256_context(b"abc").finalize(false);
    let prover = CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
    prove_corrupted(&prover, context.values(), component, row, corrupt)
}

/// Column of bit 0 of the decomposed word `a` in a `sha256_rounds` row (after the 40 limb
/// columns).
const ROUNDS_A_BIT_0: usize = 40;
/// Column of the low limb of `state_out[0]` (the new `a`) in a `sha256_rounds` row: after the
/// limbs of `state_in[0..8]` and `w[0..4]`.
const ROUNDS_STATE_OUT_0_LO: usize = 24;
/// First column of round 0 in a `sha256_rounds` row: after the 40 limb columns and the 192 bits of
/// `a, b, c, e, f, g`.
const ROUNDS_ROUND_0: usize = 232;
/// The columns of one addition of a round (16 low sum bits, 3 low carry bits, 16 high sum bits, 3
/// high carry bits); a round is the new `e`, then the new `a`.
const ROUNDS_SUM_COLUMNS: usize = 38;
/// Column of the first low carry bit of the first new word `W[t]` in a `sha256_schedule` row:
/// after the 48 limb columns, the 320 bits of the 10 decomposed window words and the 16 low bits
/// of `W[t]`.
const SCHEDULE_W0_CARRY_LO_BIT_0: usize = 384;
/// The columns of one new word of a `sha256_schedule` row (16 low bits, 2 low carry bits, 16 high
/// bits, 2 high carry bits).
const SCHEDULE_OUT_COLUMNS: usize = 36;
/// Column of the low limb of `out[0]` in a `sha256_schedule` row: after the limbs of
/// `window[0..16]`.
const SCHEDULE_OUT_0_LO: usize = 32;
/// The columns of a `u32_add` row: the limbs of `in0`, `in1`, `out`, then the low and high carry
/// bits.
const U32_ADD_IN0_LO: usize = 0;
const U32_ADD_IN1_LO: usize = 2;
const U32_ADD_OUT_LO: usize = 4;
const U32_ADD_CARRY_LO: usize = 6;
const U32_ADD_CARRY_HI: usize = 7;

/// The low carry bit columns of the new `e` (`new_a` false) or the new `a` of round `round` of a
/// `sha256_rounds` row.
fn rounds_carry_lo(round: usize, new_a: bool) -> Range<usize> {
    let start = ROUNDS_ROUND_0
        + 2 * ROUNDS_SUM_COLUMNS * round
        + if new_a { ROUNDS_SUM_COLUMNS } else { 0 }
        + 16;
    start..start + 3
}

/// The high carry bit columns of the new `e` (`new_a` false) or the new `a` of round `round` of a
/// `sha256_rounds` row: after the low carry bits and the 16 high sum bits.
fn rounds_carry_hi(round: usize, new_a: bool) -> Range<usize> {
    let start = rounds_carry_lo(round, new_a).end + 16;
    start..start + 3
}

/// The low carry bit columns of `out[i]` of a `sha256_schedule` row.
fn schedule_carry_lo(i: usize) -> Range<usize> {
    let start = SCHEDULE_W0_CARRY_LO_BIT_0 + SCHEDULE_OUT_COLUMNS * i;
    start..start + 2
}

/// The high carry bit columns of `out[i]` of a `sha256_schedule` row: after the low carry bits and
/// the 16 high bits.
fn schedule_carry_hi(i: usize) -> Range<usize> {
    let start = schedule_carry_lo(i).end + 16;
    start..start + 2
}

/// Adds `delta` to the carry held in the bit columns `bits` (least significant first) of `row`.
/// Panics unless the bits are boolean and the new carry fits in them.
fn add_to_carry(row: &mut [M31], bits: Range<usize>, delta: i64) {
    let carry: i64 = bits
        .clone()
        .enumerate()
        .map(|(k, column)| {
            let bit = row[column].0;
            assert!(bit <= 1, "carry bit {column} is {bit}");
            i64::from(bit) << k
        })
        .sum();
    let carry = carry + delta;
    assert!((0..1 << bits.len()).contains(&carry), "carry {carry} does not fit in {bits:?}");
    for (k, column) in bits.enumerate() {
        row[column] = M31::from(((carry >> k) & 1) as u32);
    }
}

/// The limb that [`prove_non_canonical_word`] takes out of the 16-bit range.
#[derive(Clone, Copy, Debug)]
enum Limb {
    /// The pair `(lo + 2^16, hi − 1)`.
    Low,
    /// The pair `(lo, hi + 2^16)`.
    High,
}

/// Proves `context` honestly, then with the word on wire `var` replaced by a non-canonical pair
/// whose `limb` is out of range in the context values and in row `find_row(circuit)` of
/// `component` (limb columns `limb_column`, `limb_column + 1`), with `delta` added to each carry
/// `carries` of that row, and returns the check that rejected it.
///
/// - [`Limb::Low`]: the pair `(lo + 2^16, hi − 1)` encodes the same integer. Where the word is a
///   term of a sum, its low limb is `2^16` higher, so the low carry is one higher (`delta = 1`),
///   and the high limb one lower compensates it in the high equation; where it is the output of a
///   sum, the low carry is one lower (`delta = −1`).
/// - [`Limb::High`]: the pair `(lo, hi + 2^16)` encodes the integer plus `2^32`. Where the word is
///   a term of a sum, the high carry, which the sum discards (it is mod `2^32`), is one higher
///   (`delta = 1`); where it is the output of a sum, it is one lower (`delta = −1`).
///
/// The generators decode their wires as `lo | hi << 16` in `u32`, which maps either pair back to
/// the honest word (for [`Limb::Low`] because `hi` is odd, which the caller must ensure), so they
/// compute the honest row before the corruption.
fn prove_non_canonical_word(
    mut context: FinalizedContext<QM31>,
    component: ComponentId,
    find_row: impl Fn(&Circuit) -> usize,
    var: usize,
    limb_column: usize,
    limb: Limb,
    carries: Vec<(Range<usize>, i64)>,
) -> Rejection {
    let prover = CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
    let row = find_row(context.circuit());

    // The honest witness proves.
    prover.prove_circuit(context.values()).unwrap();

    let mut values = context.values().clone();
    let [lo, hi, ..] = values[var].to_m31_array().map(|limb| limb.0);
    let (bad_lo, bad_hi) = match limb {
        Limb::Low => {
            assert_eq!(hi % 2, 1, "the high limb must be odd");
            (lo + (1 << 16), hi - 1)
        }
        Limb::High => (lo, hi + (1 << 16)),
    };
    assert_eq!(bad_lo | (bad_hi << 16), lo | (hi << 16));
    values[var] = QM31::from_u32_unchecked(bad_lo, bad_hi, 0, 0);

    let corrupt = move |cells: &mut [M31]| {
        assert_eq!((cells[limb_column].0, cells[limb_column + 1].0), (lo, hi));
        cells[limb_column] = M31::from(bad_lo);
        cells[limb_column + 1] = M31::from(bad_hi);
        for (bits, delta) in &carries {
            add_to_carry(cells, bits.clone(), *delta);
        }
    };
    prove_corrupted(&prover, &values, component, row, corrupt)
}

/// Guesses `word` as one unconstrained QM31 wire `(lo, hi, 0, 0)`. A `U32Wrapper` guess would be
/// two range-constrained `u16` guesses recombined by a QM31 gate, whose constraint pins the
/// canonical encoding; the only gate on this wire is the trivial `x + 0 = x` that yields its
/// context value, so only the range checks of its readers can reject a non-canonical pair.
fn guess_word(context: &mut Context<QM31>, word: u32) -> U32Wrapper<Var> {
    U32Wrapper::new_unsafe(guess(context, *QM31::pack_u32(word).raw()))
}

/// A context with one `u32_add` gate `in0 + in1` on guessed words (see [`guess_word`]). Its output
/// is read by an `Eq` gate, and the digest is another guessed word, so none of the three wires is
/// an output (whose canonical encoding the claim pins). Returns the context and the wires `[in0,
/// in1, out]`.
fn u32_add_context(in0: u32, in1: u32) -> (FinalizedContext<QM31>, [usize; 3]) {
    let mut context = Context::<QM31>::new();
    let x = guess_word(&mut context, in0);
    let y = guess_word(&mut context, in1);
    let z = u32_add(&mut context, x, y);
    eq(&mut context, *z.raw(), *z.raw());
    let digest = guess_word(&mut context, 0);
    context.set_outputs(&HashValue([digest; 8]));
    (context.finalize(false), [x, y, z].map(|word| word.raw().idx))
}

/// The row of the `u32_add` gate whose output is `out`.
fn u32_add_row(out: usize) -> impl Fn(&Circuit) -> usize {
    move |circuit| circuit.u32_add.iter().position(|gate| gate.out == out).unwrap()
}

/// The guessed input of [`rounds_context`]: `state_in` (`a..h`) then `w[0..4]`. The high limbs of
/// `d`, `h` and `w[0..4]` are odd (see [`prove_non_canonical_word`]); the words also satisfy the
/// conditions of [`test_sha256_rounds_bit_set_to_two_is_rejected`] for bit [`BOOLEANITY_BIT`].
const ROUNDS_INPUT: [u32; 12] = [
    0x2c4a3698, 0x5dfbd3d1, 0x8c7e134f, 0xe1fbb9d7, 0xb3fa7aa7, 0xc69d4bd8, 0xacab1a6b, 0xbcfbb050,
    0x5fed898f, 0x1623bd79, 0x705fca16, 0xa9ed0806,
];

/// A context with one `sha256_rounds` gate (group 0) on the guessed words [`ROUNDS_INPUT`] (see
/// [`guess_word`]), its
/// output as the digest. Returns the context, the wires of `state_in[0..8]` then `w[0..4]`, and
/// the wire of `state_out[0]`.
fn rounds_context() -> (FinalizedContext<QM31>, [usize; 12], usize) {
    let mut context = Context::<QM31>::new();
    let words = ROUNDS_INPUT.map(|word| guess_word(&mut context, word));
    let state = std::array::from_fn(|i| words[i]);
    let w = std::array::from_fn(|i| words[8 + i]);
    let state_out = sha256_rounds(&mut context, state, w, 0);
    context.set_outputs(&HashValue(state_out));
    (context.finalize(false), words.map(|word| word.raw().idx), state_out[0].raw().idx)
}

/// The row of the `sha256_rounds` gate of [`rounds_context`] (whose `state_out[0]` is `out`).
fn rounds_row(out: usize) -> impl Fn(&Circuit) -> usize {
    move |circuit| circuit.sha256_rounds.iter().position(|gate| gate.state_out[0] == out).unwrap()
}

/// The guessed window of [`schedule_context`]. The high limbs of `window[0]` and `window[9..14)`
/// are odd (see [`prove_non_canonical_word`]), and the low and high carries of `out[0..5]` are at
/// most 2, so one more still fits in their 2 bits.
const SCHEDULE_WINDOW: [u32; 16] = [
    0x52e7b438, 0xc43c4de4, 0x269e0d37, 0x6513270e, 0xa6a3a450, 0x0c5c7fd0, 0x128b2f33, 0xd23f0824,
    0x892f902b, 0x1819e811, 0x5d9dc9f8, 0x9531985d, 0x0ed90475, 0xe8e35d94, 0x81e74ef5, 0x36f675cc,
];

/// A context with one `sha256_schedule` gate on the guessed window [`SCHEDULE_WINDOW`] (see
/// [`guess_word`]), its output
/// as the digest. Returns the context, the wires of the window and the wire of `out[0]`.
fn schedule_context() -> (FinalizedContext<QM31>, [usize; 16], usize) {
    let mut context = Context::<QM31>::new();
    let window = SCHEDULE_WINDOW.map(|word| guess_word(&mut context, word));
    let out = sha256_schedule(&mut context, window);
    context.set_outputs(&HashValue(out));
    (context.finalize(false), window.map(|word| word.raw().idx), out[0].raw().idx)
}

/// The row of the `sha256_schedule` gate of [`schedule_context`] (whose `out[0]` is `out`).
fn schedule_row(out: usize) -> impl Fn(&Circuit) -> usize {
    move |circuit| circuit.sha256_schedule.iter().position(|gate| gate.out[0] == out).unwrap()
}

/// The bit of `a` that [`test_sha256_rounds_bit_set_to_two_is_rejected`] sets to 2.
const BOOLEANITY_BIT: usize = 8;

/// Booleanity, in isolation: in the `sha256_rounds` row of [`rounds_context`], bit `i =
/// BOOLEANITY_BIT` of `a` (honestly 0) is set to 2 and bit `i + 1` (honestly 1) to 0, which keeps
/// the recomposition `a = Σ 2^k a_k`.
///
/// The bits of `a` also feed `Σ0(a)` in round 0 and `Maj` in rounds 0, 1, 2 (as `a`, then `b`,
/// then `c`), evaluated by the AIR as polynomials of the bits. The input words are chosen so that
/// the recomposed limbs of those terms are unchanged, so every other constraint still holds:
/// - `Σ0` bit `j = i − r` (one per rotation `r` of 2, 13, 22) has `a_i` and two other bits with XOR
///   `s`, and bit `j + 1` has `a_{i+1}` and two others with XOR `s'`; `xor3(2, ·) − xor3(0, ·) = 2
///   − 4s` and `xor3(0, ·) − xor3(1, ·) = 2s' − 1`, so the limb changes by `2^{j+2}(s' − s)`, which
///   is 0 when `s = s'` and `j`, `j + 1` are in the same limb;
/// - `Maj(2, p, q) − Maj(0, p, q) = 2(p ⊕ q)` and `Maj(0, p', q') − Maj(1, p', q') = −(p' ⊕ q')`,
///   so the limb changes by `2^{i+1}((p_i ⊕ q_i) − (p_{i+1} ⊕ q_{i+1}))`, 0 when the XORs agree.
///
/// The test asserts these conditions on the words. Bits are in no lookup, so only the booleanity
/// constraint of bit `i` rejects; without it a "bit" 2 would let the prover pick the outputs of
/// the bitwise functions elsewhere.
#[test]
fn test_sha256_rounds_bit_set_to_two_is_rejected() {
    let i = BOOLEANITY_BIT;
    let bit = |x: u32, k: usize| (x >> (k % 32)) & 1;
    let state: [u32; 8] = std::array::from_fn(|k| ROUNDS_INPUT[k]);
    let [a, b, c, ..] = state;
    let state_1 = sha256_round_u32(state, SHA256_K[0], ROUNDS_INPUT[8]);
    let state_2 = sha256_round_u32(state_1, SHA256_K[1], ROUNDS_INPUT[9]);
    let (a1, a2) = (state_1[0], state_2[0]);
    assert_eq!((bit(a, i), bit(a, i + 1)), (0, 1));
    assert_ne!(i % 16, 15, "bits i and i + 1 must be in the same limb");
    let rotations = [2, 13, 22];
    for r in rotations {
        let j = (i + 32 - r) % 32;
        assert_ne!(j % 16, 15, "Σ0 bits j and j + 1 must be in the same limb");
        let others = |j: usize| {
            rotations.iter().filter(|&&r2| r2 != r).map(|&r2| bit(a, j + r2)).fold(0, |x, y| x ^ y)
        };
        assert_eq!(others(j), others(j + 1), "Σ0 rotation {r}");
    }
    for (p, q) in [(b, c), (a1, b), (a2, a1)] {
        assert_eq!(bit(p, i) ^ bit(q, i), bit(p, i + 1) ^ bit(q, i + 1), "Maj");
    }

    let (mut context, _, out) = rounds_context();
    let prover = CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
    let row = rounds_row(out)(context.circuit());
    // The honest witness proves.
    prover.prove_circuit(context.values()).unwrap();

    let corrupt = move |cells: &mut [M31]| {
        let column = ROUNDS_A_BIT_0 + i;
        assert_eq!((cells[column].0, cells[column + 1].0), (0, 1));
        cells[column] = M31::from(2);
        cells[column + 1] = M31::from(0);
    };
    let rejection =
        prove_corrupted(&prover, context.values(), ComponentId::Sha256Rounds, row, corrupt);
    assert_eq!(rejection, Rejection::Constraints);
}

/// The carry equations of `sha256_schedule`: the low carry bit 0 of the first new word in the
/// first `sha256_schedule` row is flipped.
///
/// The schedule's limb equations `Σ terms_lo = W_lo + 2^16·carry_lo` and its high counterpart are
/// what make `W[t]` the sum mod 2^32; without them the carry bits are free and `W[t]` is any
/// word. Carries are not in any lookup, so the AIR constraints reject.
#[test]
fn test_sha256_schedule_carry_bit_flipped_is_rejected() {
    let rejection = prove_corrupted_abc(
        ComponentId::Sha256Schedule,
        0,
        cell(SCHEDULE_W0_CARRY_LO_BIT_0, |bit| M31::one() - bit),
    );
    assert_eq!(rejection, Rejection::Constraints);
}

/// The carry equations of `u32_add`: each carry bit of a `u32_add` row (both honestly 0) is
/// flipped, and separately set to 2.
///
/// Either way the carry is off by 1 or 2 in an equation `Σ t = out + 2^16·c` whose other terms
/// are unchanged, so that equation fails (and booleanity too for 2); carries are in no lookup, so
/// the AIR constraints reject. Without the equations, `out` would be any word.
#[test]
fn test_u32_add_carry_corrupted_is_rejected() {
    let corruptions: [fn(M31) -> M31; 2] = [|bit| M31::one() - bit, |_| M31::from(2)];
    for column in [U32_ADD_CARRY_LO, U32_ADD_CARRY_HI] {
        for corrupt in corruptions {
            let (mut context, [_, _, out]) = u32_add_context(0x0003_0002, 0x0001_0004);
            let prover =
                CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
            let row = u32_add_row(out)(context.circuit());
            let rejection = prove_corrupted(
                &prover,
                context.values(),
                ComponentId::U32Add,
                row,
                cell(column, corrupt),
            );
            assert_eq!(rejection, Rejection::Constraints, "column {column}");
        }
    }
}

/// The `Gate` relation (`sha256_rounds` yield): the low limb of `state_out[0]` of the first
/// `sha256_rounds` row is changed (bit 0 flipped, so it stays a 16-bit limb), consistently in the
/// trace and in the row's `Gate` yield.
///
/// The row yields a word that is not the one the next rounds row uses at that address, so the
/// `Gate` relation no longer balances; without it the rows of a compression would not be chained
/// and the digest would be unconstrained. (The output limb is also no longer the recomposition of
/// the row's sum bits, which the AIR constraints would reject next.)
#[test]
fn test_sha256_rounds_output_limb_changed_is_rejected() {
    let rejection = prove_corrupted_abc(
        ComponentId::Sha256Rounds,
        0,
        cell(ROUNDS_STATE_OUT_0_LO, |limb| M31::from(limb.0 ^ 1)),
    );
    assert_eq!(rejection, Rejection::LogupSum);
}

/// The `Gate` relation (`sha256_schedule` yield): the low limb of `out[0]` (`W[16]`) of the first
/// `sha256_schedule` row is changed (bit 0 flipped, so it stays a 16-bit limb), consistently in
/// the trace and in the row's `Gate` yield.
///
/// The row yields a word that is not the one its consumers (the rounds row of group 4 and the
/// window of the next schedule row) use at that address, so the `Gate` relation no longer
/// balances; without it the schedule words the rounds read would be unconstrained. (The output
/// limb is also no longer the recomposition of the row's bits of `W[16]`, which the AIR
/// constraints would reject next.)
#[test]
fn test_sha256_schedule_output_limb_changed_is_rejected() {
    let rejection = prove_corrupted_abc(
        ComponentId::Sha256Schedule,
        0,
        cell(SCHEDULE_OUT_0_LO, |limb| M31::from(limb.0 ^ 1)),
    );
    assert_eq!(rejection, Rejection::LogupSum);
}

/// The range checks of the `u32_add` output: the output is replaced by the non-canonical pair
/// `(lo + 2^16, hi − 1)` with the low carry one lower, then by `(lo, hi + 2^16)` with the high
/// carry one lower, and the context value of the output wire is the matching QM31 (`(lo + 2^16, hi
/// − 1, 0, 0)`, then `(lo, hi + 2^16, 0, 0)`; see [`prove_non_canonical_word`]).
///
/// Each pair satisfies both carry equations and booleanity, and every reader of the wire reads the
/// same value, so the `Gate` relation balances: only the range check of the out-of-range output
/// limb rejects it. Without that range check the output wire is a different QM31 value than the
/// honest sum, which a consumer that does not decode it (an `Eq`, an `Add`, a Blake hash) accepts
/// as is.
///
/// The context is a single gate whose output is read by an `Eq` gate, not "abc": there the sums
/// are the digest outputs, whose canonical encoding the claim pins, so the `Gate` relation would
/// also reject and the test would not isolate the range check.
#[test]
fn test_u32_add_non_canonical_output_is_rejected() {
    // `0x8000 + 0x8000` carries out of the low limb: `out = (lo, hi) = (0, 1)`, `carry_lo = 1`.
    let (context, [_, _, out]) = u32_add_context(0x8000, 0x8000);
    let rejection = prove_non_canonical_word(
        context,
        ComponentId::U32Add,
        u32_add_row(out),
        out,
        U32_ADD_OUT_LO,
        Limb::Low,
        vec![(U32_ADD_CARRY_LO..U32_ADD_CARRY_LO + 1, -1)],
    );
    assert_eq!(rejection, Rejection::LogupSum, "low limb");

    // `0x8000_0000 + 0x8000_0000` carries out of the high limb: `out = (0, 0)`, `carry_hi = 1`.
    let (context, [_, _, out]) = u32_add_context(0x8000_0000, 0x8000_0000);
    let rejection = prove_non_canonical_word(
        context,
        ComponentId::U32Add,
        u32_add_row(out),
        out,
        U32_ADD_OUT_LO,
        Limb::High,
        vec![(U32_ADD_CARRY_HI..U32_ADD_CARRY_HI + 1, -1)],
    );
    assert_eq!(rejection, Rejection::LogupSum, "high limb");
}

/// The range checks of the `u32_add` inputs: `in0`, then `in1`, a guessed word read only by the
/// gate, is replaced by the non-canonical pair `(lo + 2^16, hi − 1)` with the low carry one higher,
/// then by `(lo, hi + 2^16)` with the high carry one higher (each from 0 to 1), in the row and in
/// the context value of its wire (see [`prove_non_canonical_word`]).
///
/// Both carry equations and booleanity hold, and the guessed wire's `Gate` yield (by the trivial
/// `x + 0 = x` gate of [`guess_word`], which reads the context value) matches the row's use, so
/// only the range check of the input's out-of-range limb rejects it. Without it the carry equations
/// would accept an input that is not the wire's canonical word.
#[test]
fn test_u32_add_non_canonical_input_is_rejected() {
    let limbs = [(Limb::Low, U32_ADD_CARRY_LO), (Limb::High, U32_ADD_CARRY_HI)];
    for (input, limb_column) in [(0, U32_ADD_IN0_LO), (1, U32_ADD_IN1_LO)] {
        for (limb, carry) in limbs {
            // No carry out of either limb; both high limbs are odd.
            let (context, wires) = u32_add_context(0x0003_0002, 0x0001_0004);
            let rejection = prove_non_canonical_word(
                context,
                ComponentId::U32Add,
                u32_add_row(wires[2]),
                wires[input],
                limb_column,
                limb,
                vec![(carry..carry + 1, 1)],
            );
            assert_eq!(rejection, Rejection::LogupSum, "in{input}, {limb:?} limb");
        }
    }
}

/// The range checks of the `sha256_rounds` words used additively only: `d` (`state_in[3]`), then
/// `h` (`state_in[7]`), then each `w[r]`, a guessed word read only by the gate of
/// [`rounds_context`], is replaced by the non-canonical pair `(lo + 2^16, hi − 1)`, then by `(lo,
/// hi + 2^16)`, in the row and in the context value of its wire (see
/// [`prove_non_canonical_word`]).
///
/// `d` is a term of the new `e` of round 0 only, `h` of the new `e` and the new `a` of round 0,
/// and `w[r]` of both additions of round `r`; the low carry (for the first pair) or the high carry
/// (for the second) of each of those additions is one higher (it fits: at most 5 + 1 and 6 + 1 in
/// 3 bits). These words are not decomposed and are not in `state_out`, so every constraint holds
/// and the guessed wire's `Gate` yield matches the row's use: only the range check of the word's
/// out-of-range limb rejects it. Without it a word with an out-of-range limb would enter the
/// additions, whose equations then no longer hold over the integers.
#[test]
fn test_sha256_rounds_non_canonical_input_is_rejected() {
    // `(word index in the row, the additions it is a term of as (round, new_a))`.
    let mut cases: Vec<(usize, Vec<(usize, bool)>)> =
        vec![(3, vec![(0, false)]), (7, vec![(0, false), (0, true)])];
    cases.extend((0..4).map(|r| (8 + r, vec![(r, false), (r, true)])));
    for (word, sums) in cases {
        for limb in [Limb::Low, Limb::High] {
            let carry_bits = match limb {
                Limb::Low => rounds_carry_lo,
                Limb::High => rounds_carry_hi,
            };
            let (context, wires, out) = rounds_context();
            let carries =
                sums.iter().map(|&(round, new_a)| (carry_bits(round, new_a), 1)).collect();
            let rejection = prove_non_canonical_word(
                context,
                ComponentId::Sha256Rounds,
                rounds_row(out),
                wires[word],
                2 * word,
                limb,
                carries,
            );
            assert_eq!(rejection, Rejection::LogupSum, "word {word}, {limb:?} limb");
        }
    }
}

/// The range checks of the `sha256_schedule` words used additively only: `window[0]` (the term
/// `W[t−16]` of `out[0]`), then each `window[9 + i]` (the term `W[t+i−7]` of `out[i]`, `i < 5`), a
/// guessed word read only by the gate of [`schedule_context`], is replaced by the non-canonical
/// pair `(lo + 2^16, hi − 1)` with the low carry of that output one higher, then by `(lo, hi +
/// 2^16)` with its high carry one higher, in the row and in the context value of its wire (see
/// [`prove_non_canonical_word`]).
///
/// These words are not decomposed and are terms of that one addition only, so every constraint
/// holds and the guessed wire's `Gate` yield matches the row's use: only the range check of the
/// word's out-of-range limb rejects it.
#[test]
fn test_sha256_schedule_non_canonical_input_is_rejected() {
    let cases = [(0, 0)].into_iter().chain((0..5).map(|i| (9 + i, i)));
    for (word, out) in cases {
        for limb in [Limb::Low, Limb::High] {
            let carry_bits = match limb {
                Limb::Low => schedule_carry_lo,
                Limb::High => schedule_carry_hi,
            };
            let (context, wires, out_0) = schedule_context();
            let rejection = prove_non_canonical_word(
                context,
                ComponentId::Sha256Schedule,
                schedule_row(out_0),
                wires[word],
                2 * word,
                limb,
                vec![(carry_bits(out), 1)],
            );
            assert_eq!(rejection, Rejection::LogupSum, "window[{word}], {limb:?} limb");
        }
    }
}
