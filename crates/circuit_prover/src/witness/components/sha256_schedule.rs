//! Witness generation for the `sha256_schedule` gate component.
//!
//! Each row computes `W[t .. t+8]` from the window `W[t-16 .. t]`. The trace columns and the lookup
//! entries follow the generated evaluator `circuit_air::components::sha_256_schedule` exactly:
//!
//! - columns `0..32`: the low and high limbs of `window[0..16]`; `32..48`: those of `out[0..8]`;
//! - columns `48..368`: the 32 bits (least significant first) of each of `window[1..9]`,
//!   `window[14]`, `window[15]`;
//! - for each `i < 8`, 36 columns from `368 + 36·i`: bits `0..16` of `W[t+i]`, 2 low carry bits,
//!   bits `16..32` of `W[t+i]`, 2 high carry bits;
//! - lookups, summed in consecutive pairs: 12 `RangeCheck_16` uses (both limbs of `window[0]`,
//!   `window[9..14]`), 16 `Gate` uses (`window`), 8 `Gate` yields (`out`) with the shared
//!   multiplicity.

use circuit_common::preprocessed::Sha256ScheduleColumns;
use circuit_verifier::circuit_components::ComponentId;
use circuits::sha256::{small_sigma0, small_sigma1};
use itertools::zip_eq;
use rayon::slice::ParallelSlice;
use stwo_air_utils::par_iter_ext::IndexedParallelIteratorExt;

use crate::circuit_air::components::sha_256_schedule::{Claim, InteractionClaim, N_TRACE_COLUMNS};
use crate::witness::components::prelude::*;
use crate::witness::components::range_check_16;

/// The number of words in a row's window, `W[t-16 .. t]`.
const WINDOW_SIZE: usize = 16;
/// The number of schedule words a row computes, `W[t .. t+8]`.
const N_OUT: usize = 8;
/// The words of one gate row: the window words followed by the output words.
const N_WORDS: usize = WINDOW_SIZE + N_OUT;
/// The window words decomposed into bits: the σ0 inputs and the first two σ1 inputs.
const DECOMPOSED_WINDOW_WORDS: [usize; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 14, 15];
/// The window words used additively only, whose limbs are range-checked.
const RANGE_CHECKED_WINDOW_WORDS: [usize; 6] = [0, 9, 10, 11, 12, 13];
const N_RANGE_CHECKS: usize = 2 * RANGE_CHECKED_WINDOW_WORDS.len();
/// The number of carry bits per half of each new word: 4 terms, so each carry is `≤ 3`.
const N_CARRY_BITS: usize = 2;

/// The window words followed by the output words of one gate.
type InputType = [u32; N_WORDS];

/// Retrieves the component's inputs from the context values, using the addresses provided in the
/// preprocessed trace.
fn extract_component_inputs(addrs: [&[usize]; N_WORDS], context_values: &[QM31]) -> Vec<InputType> {
    let n_rows = addrs[0].len();
    assert!(addrs.iter().all(|col| col.len() == n_rows));

    (0..n_rows)
        .into_par_iter()
        .map(|row| from_fn(|j| decode_word(context_values[addrs[j][row]])))
        .collect()
}

/// The trace row of one gate, in the generated evaluator's column order (see the module doc).
///
/// The new words are computed from the window; `out` is only written to its limb columns, and the
/// constraints tie it to the computed bits.
fn row_values(words: &InputType) -> [u32; N_TRACE_COLUMNS] {
    let mut row = [0; N_TRACE_COLUMNS];
    let mut n = 0;
    for word in words {
        row[n] = word & 0xffff;
        row[n + 1] = word >> 16;
        n += 2;
    }
    for j in DECOMPOSED_WINDOW_WORDS {
        push_bits(&mut row, &mut n, words[j], 32);
    }

    // `w[k]` = `W[t-16+k]`.
    let mut w = [0u32; N_WORDS];
    w[..WINDOW_SIZE].copy_from_slice(&words[..WINDOW_SIZE]);
    for k in WINDOW_SIZE..N_WORDS {
        let terms = [small_sigma1(w[k - 2]), w[k - 7], small_sigma0(w[k - 15]), w[k - 16]];
        w[k] = push_sum(&mut row, &mut n, &terms, N_CARRY_BITS);
        debug_assert_eq!(w[k], words[k], "sha256_schedule output {} is wrong", k - WINDOW_SIZE);
    }
    assert_eq!(n, N_TRACE_COLUMNS);
    row
}

pub fn write_trace(
    context_values: &[QM31],
    preprocessed_trace: &PreProcessedTrace,
    range_check_16_state: &range_check_16::ClaimGenerator,
) -> (ComponentTrace<N_TRACE_COLUMNS>, Claim, InteractionClaimGenerator) {
    // The window addresses, the output addresses, then the multiplicity.
    let column_ids: [&str; N_WORDS + 1] =
        Sha256ScheduleColumns::IDS.try_into().expect("the address columns and the multiplicity");
    let column_ids = column_ids.map(|id| PreProcessedColumnId { id: id.to_owned() });
    let address_columns: [&[usize]; N_WORDS] =
        from_fn(|j| preprocessed_trace.get_column(&column_ids[j]).as_slice());
    let inputs = extract_component_inputs(address_columns, context_values);

    let n_rows = inputs.len();
    assert!(
        n_rows.is_power_of_two() && n_rows >= N_LANES,
        "unpadded sha256_schedule: {n_rows} rows"
    );
    let log_size = n_rows.ilog2();

    let hook = RowHook::new(context_values, ComponentId::Sha256Schedule);
    let packed_columns = column_ids.each_ref().map(|id| preprocessed_trace.get_packed_column(id));
    let (trace, lookup_data, range_check_16_inputs) =
        write_trace_simd(&inputs, &packed_columns, &hook);
    for inputs in range_check_16_inputs.range_check_16 {
        hook.add_range_checks(range_check_16_state, &inputs);
    }

    (trace, Claim { log_size }, InteractionClaimGenerator { log_size, lookup_data })
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct RangeCheck16Inputs {
    range_check_16: [Vec<range_check_16::PackedInputType>; N_RANGE_CHECKS],
}

/// Writes the trace and the lookup entries of the rows `inputs`. `packed_columns` are the
/// preprocessed window and output address columns, then the multiplicity column.
fn write_trace_simd(
    inputs: &[InputType],
    packed_columns: &[Vec<PackedM31>; N_WORDS + 1],
    hook: &RowHook,
) -> (ComponentTrace<N_TRACE_COLUMNS>, LookupData, RangeCheck16Inputs) {
    let log_n_packed_rows = (inputs.len() / N_LANES).ilog2();
    let log_size = log_n_packed_rows + LOG_N_LANES;
    // SAFETY: The buffers hold plain `Copy` values, and the parallel loop below writes every cell
    // of every packed row before anything reads them: all `N_TRACE_COLUMNS` trace columns, the
    // `N_RANGE_CHECKS` range-check inputs and entries, the `WINDOW_SIZE` gate uses, the `N_OUT`
    // gate yields and the multiplicity.
    let (mut trace, mut lookup_data, mut range_check_16_inputs) = unsafe {
        (
            ComponentTrace::<N_TRACE_COLUMNS>::uninitialized(log_size),
            LookupData::uninitialized(log_n_packed_rows),
            RangeCheck16Inputs::uninitialized(log_n_packed_rows),
        )
    };

    let gate_relation_id = PackedM31::broadcast(relations::GATE_RELATION_ID);
    let range_check_16_relation_id = PackedM31::broadcast(relations::RANGE_CHECK_16_RELATION_ID);
    let (addresses, multiplicity) = packed_columns.split_at(N_WORDS);

    (
        trace.par_iter_mut(),
        lookup_data.par_iter_mut(),
        range_check_16_inputs.par_iter_mut(),
        inputs.par_chunks_exact(N_LANES),
    )
        .into_par_iter()
        .enumerate()
        .for_each_noinline(
            |(packed_row, (row, lookup_data, range_check_16_inputs, lane_inputs))| {
                // `for_each_noinline` keeps these stack arrays (16 × 656 × 4 B = 41,984 B each,
                // 83,968 B together) out of rayon's recursive split frames, where `for_each` under
                // LTO can overflow a 2 MiB worker stack.
                let lane_rows: [[u32; N_TRACE_COLUMNS]; N_LANES] =
                    from_fn(|lane| row_values(&lane_inputs[lane]));
                let mut columns = transpose_lanes(&lane_rows);
                hook.apply(packed_row, &mut columns);
                for (dst, value) in zip_eq(row, columns) {
                    *dst = value;
                }

                // The limbs of word `j` (window then out) are columns `2j`, `2j + 1`.
                let limbs = |j: usize| [columns[2 * j], columns[2 * j + 1]];
                for ((rc_input, entry), limb) in zip_eq(
                    zip_eq(range_check_16_inputs.range_check_16, lookup_data.range_check_16),
                    RANGE_CHECKED_WINDOW_WORDS.into_iter().flat_map(limbs),
                ) {
                    *rc_input = [limb];
                    *entry = [range_check_16_relation_id, limb];
                }
                let gate_entry = |j: usize| {
                    let [lo, hi] = limbs(j);
                    [gate_relation_id, addresses[j][packed_row], lo, hi]
                };
                for (j, entry) in lookup_data.gate_uses.into_iter().enumerate() {
                    *entry = gate_entry(j);
                }
                for (i, entry) in lookup_data.gate_yields.into_iter().enumerate() {
                    *entry = gate_entry(WINDOW_SIZE + i);
                }
                *lookup_data.mults = multiplicity[0][packed_row];
            },
        );

    (trace, lookup_data, range_check_16_inputs)
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct LookupData {
    range_check_16: [Vec<[PackedM31; 2]>; N_RANGE_CHECKS],
    gate_uses: [Vec<[PackedM31; 4]>; WINDOW_SIZE],
    gate_yields: [Vec<[PackedM31; 4]>; N_OUT],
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
        let LookupData { range_check_16, gate_uses, gate_yields, mults } = &self.lookup_data;

        // Sum logup terms in pairs, in the evaluator's order: range checks, gate uses (both with
        // multiplicity 1), then gate yields (multiplicity `-mults`).
        write_pairs(&mut logup_gen, common_lookup_elements, range_check_16, None);
        write_pairs(&mut logup_gen, common_lookup_elements, gate_uses, None);
        write_pairs(&mut logup_gen, common_lookup_elements, gate_yields, Some(mults.as_slice()));

        let (trace, claimed_sum) = logup_gen.finalize_last();

        (trace, InteractionClaim { claimed_sum })
    }
}
