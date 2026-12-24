//! Witness generation for the `sha_256_rounds` component.
//!
//! Each row runs SHA-256 rounds `4·group .. 4·group + 4` on the working state `a..h`. The trace
//! columns and lookup entries mirror the generated evaluator
//! `circuit_air::components::sha_256_rounds` (from the `Sha256Rounds` air-fn) one for one:
//!
//! - columns `0..40`: the (low, high) 16-bit limbs of `state_in[0..8]`, `w[0..4]`,
//!   `state_out[0..8]`;
//! - columns `40..232`: the 32 bits (least significant first) of `a, b, c, e, f, g`;
//! - per round, 76 columns: the new `e = d + T1` (6 terms), then the new `a = T1 + T2` (7 terms),
//!   each as 16 low sum bits, 3 low carry bits, 16 high sum bits and 3 high carry bits.
//!
//! Lookup entries, in the evaluator's order and summed in consecutive pairs: 12 `RangeCheck_16`
//! entries (both limbs of `d`, `h`, `w[0..4]`), 12 `Gate` uses (`state_in`, `w`) and 8 `Gate`
//! yields (`state_out`) with multiplicity `−sha256_rounds_multiplicity`.

use circuit_common::preprocessed::Sha256RoundsColumns;
use circuit_verifier::circuit_components::ComponentId;
use circuits::sha256::{SHA256_ROUNDS_PER_GROUP, big_sigma0, big_sigma1, ch, maj};
use itertools::zip_eq;
use stwo_air_utils::par_iter_ext::IndexedParallelIteratorExt;

use crate::circuit_air::components::sha_256_rounds::{Claim, InteractionClaim, N_TRACE_COLUMNS};
use crate::witness::components::prelude::*;
use crate::witness::components::range_check_16;

const N_STATE_WORDS: usize = 8;
/// The wire words of a row: `state_in[0..8]`, `w[0..4]`, `state_out[0..8]`.
const N_WORDS: usize = 2 * N_STATE_WORDS + SHA256_ROUNDS_PER_GROUP;
const W_START: usize = N_STATE_WORDS;
const STATE_OUT_START: usize = N_STATE_WORDS + SHA256_ROUNDS_PER_GROUP;
/// The number of input words read by the row (`state_in`, `w`), each a `Gate` use.
const N_USES: usize = STATE_OUT_START;
const N_BITS_IN_WORD: usize = 32;
/// The carry bits of each half of the two additions of a round (6 and 7 terms, carries ≤ 6).
const N_CARRY_BITS: usize = 3;
/// The words whose limbs are range-checked, in the evaluator's entry order: `d` (`state_in[3]`),
/// `h` (`state_in[7]`) and `w[0..4]`.
const RANGE_CHECKED_WORDS: [usize; 6] = [3, 7, W_START, W_START + 1, W_START + 2, W_START + 3];
const N_RANGE_CHECKS: usize = 2 * RANGE_CHECKED_WORDS.len();

/// The preprocessed columns: the address columns of the row's words, the multiplicity, then the
/// low and the high limbs of the round constants.
const N_PREPROCESSED_COLUMNS: usize = N_WORDS + 1 + 2 * SHA256_ROUNDS_PER_GROUP;
const MULTIPLICITY_COLUMN: usize = N_WORDS;
const K_LO_START: usize = N_WORDS + 1;
const K_HI_START: usize = K_LO_START + SHA256_ROUNDS_PER_GROUP;

type InputType = [u32; N_WORDS];

/// Retrieves the component's wire words from the context values, using the addresses provided in
/// the preprocessed trace.
fn extract_component_inputs(
    address_columns: &[&[usize]; N_WORDS],
    context_values: &[QM31],
) -> Vec<InputType> {
    let n_rows = address_columns[0].len();
    assert!(address_columns.iter().all(|column| column.len() == n_rows));
    (0..n_rows)
        .into_par_iter()
        .map(|row| from_fn(|i| decode_word(context_values[address_columns[i][row]])))
        .collect()
}

/// The trace row of a gate with wire words `words` and round constants `k`, column for column as
/// the evaluator reads it (see the module documentation).
fn sha256_rounds_row(
    words: &InputType,
    k: [u32; SHA256_ROUNDS_PER_GROUP],
) -> [u32; N_TRACE_COLUMNS] {
    let mut row = [0; N_TRACE_COLUMNS];
    let mut n = 0;
    for word in words {
        row[n] = word & 0xffff;
        row[n + 1] = word >> 16;
        n += 2;
    }
    let state_in: [u32; N_STATE_WORDS] = words[..W_START].try_into().unwrap();
    let [a, b, c, _, e, f, g, _] = state_in;
    for word in [a, b, c, e, f, g] {
        push_bits(&mut row, &mut n, word, N_BITS_IN_WORD);
    }

    // FIPS 180-4 §6.2.2 step 3, as `circuits::sha256::sha256_round_u32`.
    let mut state = state_in;
    for (k, w) in k.into_iter().zip(&words[W_START..STATE_OUT_START]) {
        let [a, b, c, d, e, f, g, h] = state;
        let (sigma_1, ch) = (big_sigma1(e), ch(e, f, g));
        let new_e = push_sum(&mut row, &mut n, &[d, h, sigma_1, ch, k, *w], N_CARRY_BITS);
        let new_a = push_sum(
            &mut row,
            &mut n,
            &[h, sigma_1, ch, k, *w, big_sigma0(a), maj(a, b, c)],
            N_CARRY_BITS,
        );
        state = [new_a, a, b, c, new_e, e, f, g];
    }
    debug_assert_eq!(state, words[STATE_OUT_START..], "state_out is not the rounds' output");
    debug_assert_eq!(n, N_TRACE_COLUMNS);
    row
}

pub fn write_trace(
    context_values: &[QM31],
    preprocessed_trace: &PreProcessedTrace,
    range_check_16_state: &range_check_16::ClaimGenerator,
) -> (ComponentTrace<N_TRACE_COLUMNS>, Claim, InteractionClaimGenerator) {
    let column_ids: [&str; N_PREPROCESSED_COLUMNS] =
        Sha256RoundsColumns::IDS.try_into().expect("the sha256_rounds preprocessed columns");
    let column_ids = column_ids.map(|id| PreProcessedColumnId { id: id.to_owned() });
    let column = |i: usize| preprocessed_trace.get_column(&column_ids[i]);
    let address_columns = from_fn(|i| column(i).as_slice());
    let inputs = extract_component_inputs(&address_columns, context_values);
    // `K[4·group + r]`, as the preprocessed columns the evaluator reads hold it.
    let k_lo: [_; SHA256_ROUNDS_PER_GROUP] = from_fn(|r| column(K_LO_START + r));
    let k_hi: [_; SHA256_ROUNDS_PER_GROUP] = from_fn(|r| column(K_HI_START + r));

    let n_rows = inputs.len();
    assert!(n_rows.is_power_of_two() && n_rows >= N_LANES, "unpadded sha256_rounds: {n_rows}");
    let log_size = n_rows.ilog2();
    let log_n_packed_rows = log_size - LOG_N_LANES;

    let packed_addresses: [_; N_WORDS] =
        from_fn(|i| preprocessed_trace.get_packed_column(&column_ids[i]));
    let packed_multiplicity =
        preprocessed_trace.get_packed_column(&column_ids[MULTIPLICITY_COLUMN]);

    // SAFETY: The buffers hold plain `Copy` values, and the parallel loop below writes every cell
    // of every packed row before anything reads them: all `N_TRACE_COLUMNS` trace columns, the
    // `N_RANGE_CHECKS` range-check inputs and entries, the `N_USES` gate uses, the `N_STATE_WORDS`
    // gate yields and the multiplicity.
    let (mut trace, mut lookup_data, mut range_check_16_inputs) = unsafe {
        (
            ComponentTrace::<N_TRACE_COLUMNS>::uninitialized(log_size),
            LookupData::uninitialized(log_n_packed_rows),
            RangeCheck16Inputs::uninitialized(log_n_packed_rows),
        )
    };
    let gate_relation_id = PackedM31::broadcast(relations::GATE_RELATION_ID);
    let hook = RowHook::new(context_values, ComponentId::Sha256Rounds);
    let range_check_16_relation_id = PackedM31::broadcast(relations::RANGE_CHECK_16_RELATION_ID);

    (trace.par_iter_mut(), lookup_data.par_iter_mut(), range_check_16_inputs.par_iter_mut())
        .into_par_iter()
        .enumerate()
        .for_each_noinline(|(packed_row, (row, lookup_data, range_check_16_inputs))| {
            // `for_each_noinline` keeps these stack arrays (16 × 536 × 4 B = 34,304 B each,
            // 68,608 B together) out of rayon's recursive split frames, where `for_each` under LTO
            // can overflow a 2 MiB worker stack.
            let lanes: [[u32; N_TRACE_COLUMNS]; N_LANES] = from_fn(|lane| {
                let i = packed_row * N_LANES + lane;
                let k = from_fn(|r| {
                    u32::try_from(k_lo[r][i] | (k_hi[r][i] << 16))
                        .expect("the round constant limbs are 16-bit")
                });
                sha256_rounds_row(&inputs[i], k)
            });
            let mut columns = transpose_lanes(&lanes);
            hook.apply(packed_row, &mut columns);
            for (dst, value) in zip_eq(row, columns) {
                *dst = value;
            }

            // The limbs of word `j` are columns `2j`, `2j + 1`.
            let limbs = |word: usize| [columns[2 * word], columns[2 * word + 1]];
            for ((rc_input, entry), limb) in zip_eq(
                zip_eq(range_check_16_inputs.range_check_16, lookup_data.range_check_16),
                RANGE_CHECKED_WORDS.into_iter().flat_map(limbs),
            ) {
                *rc_input = [limb];
                *entry = [range_check_16_relation_id, limb];
            }
            let gate_entry = |word: usize| {
                let [lo, hi] = limbs(word);
                [gate_relation_id, packed_addresses[word][packed_row], lo, hi]
            };
            for (word, entry) in lookup_data.gate_use.into_iter().enumerate() {
                *entry = gate_entry(word);
            }
            for (j, entry) in lookup_data.gate_yield.into_iter().enumerate() {
                *entry = gate_entry(STATE_OUT_START + j);
            }
            *lookup_data.mults = packed_multiplicity[packed_row];
        });

    for inputs in range_check_16_inputs.range_check_16 {
        hook.add_range_checks(range_check_16_state, &inputs);
    }

    (trace, Claim { log_size }, InteractionClaimGenerator { log_size, lookup_data })
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct RangeCheck16Inputs {
    range_check_16: [Vec<range_check_16::PackedInputType>; N_RANGE_CHECKS],
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct LookupData {
    range_check_16: [Vec<[PackedM31; 2]>; N_RANGE_CHECKS],
    gate_use: [Vec<[PackedM31; 4]>; N_USES],
    gate_yield: [Vec<[PackedM31; 4]>; N_STATE_WORDS],
    mults: Vec<PackedM31>,
}

pub struct InteractionClaimGenerator {
    log_size: u32,
    lookup_data: LookupData,
}
impl InteractionClaimGenerator {
    pub fn write_interaction_trace(
        self,
        common_lookup_elements: &relations::CommonLookupElements,
    ) -> (Vec<CircleEvaluation<SimdBackend, M31, BitReversedOrder>>, InteractionClaim) {
        // SAFETY: Every LogUp column is written for every packed row and finalized by
        // `write_pair` below before `finalize_last` is called.
        let mut logup_gen = unsafe { LogupTraceGenerator::uninitialized(self.log_size) };
        let LookupData { range_check_16, gate_use, gate_yield, mults } = &self.lookup_data;

        // Sum logup terms in pairs, in the evaluator's order: range checks, uses, yields.
        write_pairs(&mut logup_gen, common_lookup_elements, range_check_16, None);
        write_pairs(&mut logup_gen, common_lookup_elements, gate_use, None);
        write_pairs(&mut logup_gen, common_lookup_elements, gate_yield, Some(mults.as_slice()));

        let (trace, claimed_sum) = logup_gen.finalize_last();

        (trace, InteractionClaim { claimed_sum })
    }
}
