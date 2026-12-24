//! Witness generation for the `u_32_add` gate component.
//!
//! Each row adds two words, `out = in0 + in1 mod 2^32`. The trace columns and the lookup entries
//! follow the generated evaluator `circuit_air::components::u_32_add` exactly:
//!
//! - columns `0..6`: the low and high limbs of `in0`, `in1`, `out`; columns `6`, `7`: the low and
//!   high carry bits;
//! - lookups: 6 `RangeCheck_16` uses (the six limbs) and 2 `Gate` uses (`in0`, `in1`), summed in
//!   consecutive pairs, then the `Gate` yield of `out` with the multiplicity.

use circuit_common::preprocessed::U32AddColumns;
use circuit_verifier::circuit_components::ComponentId;
use itertools::zip_eq;

use crate::circuit_air::components::u_32_add::{Claim, InteractionClaim, N_TRACE_COLUMNS};
use crate::witness::components::prelude::*;
use crate::witness::components::range_check_16;

/// The wire words of a row: `in0`, `in1`, `out`.
const N_WORDS: usize = 3;
/// The range-checked limbs of a row: both limbs of every word.
const N_RANGE_CHECKS: usize = 2 * N_WORDS;

/// `[in0, in1, out]`.
type InputType = [UInt32; N_WORDS];
type PackedInputType = [PackedUInt32; N_WORDS];

/// Retrieves the component's inputs from the context values, using the addresses provided in the
/// preprocessed trace.
fn extract_component_inputs(
    addresses: [&[usize]; N_WORDS],
    context_values: &[QM31],
) -> Vec<InputType> {
    let n_rows = addresses[0].len();
    assert!(addresses.iter().all(|column| column.len() == n_rows));
    (0..n_rows)
        .into_par_iter()
        .map(|row| {
            let [in0, in1, out] = addresses.map(|column| decode_word(context_values[column[row]]));
            debug_assert_eq!(out, in0.wrapping_add(in1));
            [in0, in1, out].map(UInt32::from)
        })
        .collect()
}

pub fn write_trace(
    context_values: &[QM31],
    preprocessed_trace: &PreProcessedTrace,
    range_check_16_state: &range_check_16::ClaimGenerator,
) -> (ComponentTrace<N_TRACE_COLUMNS>, Claim, InteractionClaimGenerator) {
    let column_ids: [&str; N_WORDS + 1] =
        U32AddColumns::IDS.try_into().expect("the address columns and the multiplicity");
    let column_ids = column_ids.map(|id| PreProcessedColumnId { id: id.to_owned() });
    let [in0_addr, in1_addr, out_addr, _] =
        column_ids.each_ref().map(|id| preprocessed_trace.get_column(id).as_slice());
    let inputs = extract_component_inputs([in0_addr, in1_addr, out_addr], context_values);

    let n_rows = inputs.len();
    assert!(n_rows.is_power_of_two() && n_rows >= N_LANES, "unpadded u32_add: {n_rows} rows");
    let log_size = n_rows.ilog2();

    let hook = RowHook::new(context_values, ComponentId::U32Add);
    let packed_columns = column_ids.each_ref().map(|id| preprocessed_trace.get_packed_column(id));
    let (trace, lookup_data, range_check_16_inputs) =
        write_trace_simd(pack_values(&inputs), &packed_columns, &hook);
    for inputs in range_check_16_inputs.range_check_16 {
        hook.add_range_checks(range_check_16_state, &inputs);
    }

    (trace, Claim { log_size }, InteractionClaimGenerator { log_size, lookup_data })
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct RangeCheck16Inputs {
    range_check_16: [Vec<range_check_16::PackedInputType>; N_RANGE_CHECKS],
}

/// Writes the trace and the lookup entries of the packed rows `inputs`. `packed_columns` are the
/// preprocessed address columns of `in0`, `in1`, `out`, then the multiplicity column.
fn write_trace_simd(
    inputs: Vec<PackedInputType>,
    packed_columns: &[Vec<PackedM31>; N_WORDS + 1],
    hook: &RowHook,
) -> (ComponentTrace<N_TRACE_COLUMNS>, LookupData, RangeCheck16Inputs) {
    let log_n_packed_rows = inputs.len().ilog2();
    let log_size = log_n_packed_rows + LOG_N_LANES;
    // SAFETY: The buffers hold plain `Copy` values, and the parallel loop below writes every cell
    // of every packed row before anything reads them: the 8 trace columns, the 6 range-check inputs
    // and entries, the 3 gate entries and the multiplicity.
    let (mut trace, mut lookup_data, mut range_check_16_inputs) = unsafe {
        (
            ComponentTrace::<N_TRACE_COLUMNS>::uninitialized(log_size),
            LookupData::uninitialized(log_n_packed_rows),
            RangeCheck16Inputs::uninitialized(log_n_packed_rows),
        )
    };

    // 2^-16: a carry is `(limb sum - out limb) / 2^16`, exact since the difference is 0 or 2^16.
    let inv_2_16 = PackedM31::broadcast(M31::from(1 << 16).inverse());
    let gate_relation_id = PackedM31::broadcast(relations::GATE_RELATION_ID);
    let range_check_16_relation_id = PackedM31::broadcast(relations::RANGE_CHECK_16_RELATION_ID);
    let (addresses, multiplicity) = packed_columns.split_at(N_WORDS);

    (
        trace.par_iter_mut(),
        lookup_data.par_iter_mut(),
        range_check_16_inputs.par_iter_mut(),
        inputs.into_par_iter(),
    )
        .into_par_iter()
        .enumerate()
        .for_each(|(packed_row, (row, lookup_data, range_check_16_inputs, input))| {
            let [in0, in1, out] = input;
            let limbs = [in0.low(), in0.high(), in1.low(), in1.high(), out.low(), out.high()]
                .map(|limb| limb.as_m31());
            let carry_lo = (limbs[0] + limbs[2] - limbs[4]) * inv_2_16;
            let carry_hi = (limbs[1] + limbs[3] + carry_lo - limbs[5]) * inv_2_16;
            let mut columns: [PackedM31; N_TRACE_COLUMNS] =
                [limbs[0], limbs[1], limbs[2], limbs[3], limbs[4], limbs[5], carry_lo, carry_hi];
            hook.apply(packed_row, &mut columns);
            for (dst, value) in zip_eq(row, columns) {
                *dst = value;
            }

            // The limbs of word `j` are columns `2j`, `2j + 1`.
            for ((rc_input, entry), limb) in zip_eq(
                zip_eq(range_check_16_inputs.range_check_16, lookup_data.range_check_16),
                &columns[..N_RANGE_CHECKS],
            ) {
                *rc_input = [*limb];
                *entry = [range_check_16_relation_id, *limb];
            }
            let gate_entry = |word: usize| {
                [
                    gate_relation_id,
                    addresses[word][packed_row],
                    columns[2 * word],
                    columns[2 * word + 1],
                ]
            };
            for (word, entry) in lookup_data.gate_use.into_iter().enumerate() {
                *entry = gate_entry(word);
            }
            *lookup_data.gate_yield = gate_entry(N_WORDS - 1);
            *lookup_data.mults = multiplicity[0][packed_row];
        });

    (trace, lookup_data, range_check_16_inputs)
}

#[derive(Uninitialized, IterMut, ParIterMut)]
struct LookupData {
    range_check_16: [Vec<[PackedM31; 2]>; N_RANGE_CHECKS],
    gate_use: [Vec<[PackedM31; 4]>; N_WORDS - 1],
    gate_yield: Vec<[PackedM31; 4]>,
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
        // SAFETY: Every LogUp column is written for every packed row and finalized (`new_col`,
        // then `finalize_col`) before `finalize_last` is called.
        let mut logup_gen = unsafe { LogupTraceGenerator::uninitialized(self.log_size) };
        let LookupData { range_check_16, gate_use, gate_yield, mults } = &self.lookup_data;

        // Sum logup terms in pairs, in the evaluator's order: the six range checks, then the two
        // gate uses. The output's yield is the last term, alone.
        write_pairs(&mut logup_gen, common_lookup_elements, range_check_16, None);
        write_pairs(&mut logup_gen, common_lookup_elements, gate_use, None);
        let mut col_gen = logup_gen.new_col();
        (col_gen.par_iter_mut(), gate_yield, mults).into_par_iter().for_each(
            |(writer, values, &mults)| {
                let denom = common_lookup_elements.combine(values);
                writer.write_frac(-PackedQM31::one() * mults, denom);
            },
        );
        col_gen.finalize_col();

        let (trace, claimed_sum) = logup_gen.finalize_last();

        (trace, InteractionClaim { claimed_sum })
    }
}
