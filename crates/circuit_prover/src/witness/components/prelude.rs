pub use std::array::from_fn;
pub use std::collections::HashMap;
pub use std::sync::Arc;

pub use circuit_common::Qm31OpsTraceGenerator;
pub use circuit_common::preprocessed::PreProcessedTrace;
pub use circuit_verifier::circuit_claim::{ClaimedSum, ComponentLogSize};
pub use circuit_verifier::relations;
pub use itertools::Itertools;
pub use num_traits::{One, Zero};
pub use rayon::iter::{
    IndexedParallelIterator, IntoParallelIterator, IntoParallelRefIterator,
    IntoParallelRefMutIterator, ParallelIterator,
};
pub use stwo::core::fields::m31::M31;
pub use stwo::core::fields::qm31::{QM31, SecureField};
pub use stwo::core::poly::circle::CanonicCoset;
pub use stwo::prover::backend::Col;
pub use stwo::prover::backend::simd::SimdBackend;
pub use stwo::prover::backend::simd::column::BaseColumn;
pub use stwo::prover::backend::simd::conversion::Unpack;
pub use stwo::prover::backend::simd::m31::{LOG_N_LANES, N_LANES, PackedM31};
pub use stwo::prover::backend::simd::qm31::PackedQM31;
pub use stwo::prover::poly::BitReversedOrder;
pub use stwo::prover::poly::circle::CircleEvaluation;
pub use stwo_air_utils::trace::component_trace::ComponentTrace;
pub use stwo_air_utils_derive::{IterMut, ParIterMut, Uninitialized};
pub use stwo_cairo_common::preprocessed_columns::preprocessed_trace::PreProcessedColumn;
pub use stwo_cairo_common::prover_types::cpu::{UInt16, UInt32};
pub use stwo_cairo_common::prover_types::simd::{PackedM31Type, PackedUInt16, PackedUInt32};
pub use stwo_cairo_prover::witness::utils::AtomicMultiplicityColumn;
pub use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;
pub use stwo_constraint_framework::{LogupTraceGenerator, Relation};

pub use crate::witness::utils::pack_values;

/// Create the input_to_row map used in const-size components.
///
/// `preprocessed_trace` - The preprocessed trace.
/// `column_ids` - PreProcessedColumnId for each input column of the component.
///
/// Returns a mapping from input tuple to its row number. Used to find
/// out which multiplicity value to update for a given input.
pub fn make_input_to_row<const N: usize>(
    preprocessed_trace: &PreProcessedTrace,
    column_ids: [PreProcessedColumnId; N],
) -> HashMap<[M31; N], usize> {
    let mut result: HashMap<[M31; N], usize> = HashMap::new();

    let columns = column_ids.iter().map(|id| preprocessed_trace.get_column(id)).collect_vec();
    let log_size = columns[0].len().ilog2();
    assert!(
        columns.iter().all(|c| c.len().ilog2() == log_size),
        "input_to_row columns of different sizes"
    );

    for packed_row in 0..(1 << (log_size - LOG_N_LANES)) {
        let row_offset = packed_row * N_LANES;
        for i in 0..N_LANES {
            let key: [M31; N] = columns
                .iter()
                .map(|column| M31::from(column[row_offset + i]))
                .collect_vec()
                .try_into()
                .expect("Unexpected number of column values");
            result.insert(key, row_offset + i);
        }
    }

    result
}

pub fn pack_preprocessed_column(column: &[usize]) -> Vec<PackedM31> {
    let values: Vec<M31> = column.par_iter().map(|&v| M31::from(v)).collect();
    pack_values(&values)
}

/// Decodes a wire word `(lo, hi, 0, 0)` as `lo | hi << 16`. The limbs are not checked to be below
/// 2^16: the components range-check or bit-decompose them, so a non-canonical wire makes the
/// witness unprovable rather than the decoding fail.
pub fn decode_word(value: QM31) -> u32 {
    let [lo, hi, ..] = value.to_m31_array();
    lo.0 | (hi.0 << 16)
}

/// Writes the interaction column of two lookup entries per packed row: `1/denom0 + 1/denom1` (both
/// with multiplicity 1, for uses and range checks; `mults` is `None`) or
/// `-mults·(1/denom0 + 1/denom1)` (a pair of yields).
pub fn write_pair<const N: usize>(
    logup_gen: &mut LogupTraceGenerator,
    common_lookup_elements: &relations::CommonLookupElements,
    values0: &[[PackedM31; N]],
    values1: &[[PackedM31; N]],
    mults: Option<&[PackedM31]>,
) {
    let mut col_gen = logup_gen.new_col();
    (col_gen.par_iter_mut(), values0, values1).into_par_iter().enumerate().for_each(
        |(packed_row, (writer, values0, values1))| {
            let denom0: PackedQM31 = common_lookup_elements.combine(values0);
            let denom1: PackedQM31 = common_lookup_elements.combine(values1);
            let numerator = match mults {
                None => denom0 + denom1,
                Some(mults) => -(denom0 + denom1) * mults[packed_row],
            };
            writer.write_frac(numerator, denom0 * denom1);
        },
    );
    col_gen.finalize_col();
}

/// Writes the interaction columns of a group of `M` lookup entries per packed row, two entries per
/// column in order (see [`write_pair`]). `M` must be even, so that no entry is left out.
pub fn write_pairs<const N: usize, const M: usize>(
    logup_gen: &mut LogupTraceGenerator,
    common_lookup_elements: &relations::CommonLookupElements,
    group: &[Vec<[PackedM31; N]>; M],
    mults: Option<&[PackedM31]>,
) {
    const { assert!(M % 2 == 0, "lookup entries are summed in pairs") };
    for [values0, values1] in group.as_chunks::<2>().0 {
        write_pair(logup_gen, common_lookup_elements, values0, values1, mults);
    }
}
