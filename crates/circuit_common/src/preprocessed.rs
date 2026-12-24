use std::sync::Arc;

use circuits::circuit::{
    Add, BlakeGGate, Circuit, Eq, Gate, M31ToU32, Mul, Permutation, PointwiseMul, Sha256Rounds,
    Sha256Schedule, Sub, TripleXor, U32Add,
};
use circuits::context::FinalizedContext;
use circuits::ivalue::IValue;
use circuits::sha256::sha256_round_constants;
use circuits_stark_verifier::order_hash_map::OrderedHashMap;
use itertools::{chain, zip_eq};
#[cfg(feature = "prover")]
use stwo::core::channel::MerkleChannel;
#[cfg(feature = "prover")]
use stwo::core::fields::m31::BaseField;
#[cfg(feature = "prover")]
use stwo::core::poly::circle::CanonicCoset;
#[cfg(feature = "prover")]
use stwo::core::vcs_lifted::Hasher;
#[cfg(feature = "prover")]
use stwo::prover::CommitmentTreeProver;
#[cfg(feature = "prover")]
use stwo::prover::backend::simd::SimdBackend;
#[cfg(feature = "prover")]
use stwo::prover::backend::simd::m31::PackedM31;
#[cfg(feature = "prover")]
use stwo::prover::backend::{Backend, BackendForChannel, Col};
#[cfg(feature = "prover")]
use stwo::prover::mempool::BaseColumnPool;
#[cfg(feature = "prover")]
use stwo::prover::poly::BitReversedOrder;
#[cfg(feature = "prover")]
use stwo::prover::poly::circle::{CircleEvaluation, PolyOps};
use stwo_cairo_utils::math_utils::safe_log2;
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;

#[cfg(feature = "prover")]
use crate::N_LANES;
use crate::Qm31OpsTraceGenerator;
use crate::finalize::{ComponentSizes, circuit_component_sizes, pad_context};

#[cfg(feature = "prover")]
#[cfg(test)]
#[path = "preprocessed_test.rs"]
pub mod test;

/// Declares one padded AIR component's preprocessed columns, in commitment order: one column per
/// field, under the field's name as the column id.
///
/// The ids and the fields holding the values they label are one list, so no edit can pair a
/// column with the wrong id.
macro_rules! define_preprocessed_columns {
    ($struct_name:ident, [$($field:ident),+ $(,)?]) => {
        /// Defaults to every column empty, to be filled by the component's gates.
        #[derive(Default)]
        pub struct $struct_name {
            $($field: Vec<usize>),+
        }

        impl $struct_name {
            /// The component's column ids, in commitment order.
            pub const IDS: &'static [&'static str] = &[$(stringify!($field)),+];

            /// Appends one row: `row` holds one value per column, in commitment order. Panics if
            /// it holds more or fewer.
            fn push_row(&mut self, row: impl IntoIterator<Item = usize>) {
                for (column, value) in zip_eq([$(&mut self.$field),+], row) {
                    column.push(value);
                }
            }

            /// Pushes every column under its id, in commitment order.
            fn push_to(self, pp_trace: &mut PreProcessedTrace) {
                for (id, column) in
                    zip_eq($struct_name::IDS.iter().copied(), [$(self.$field),+])
                {
                    pp_trace.push_column(PreProcessedColumnId { id: id.to_owned() }, column);
                }
            }
        }
    };
}

define_preprocessed_columns!(EqColumns, [eq_in0_address, eq_in1_address]);
define_preprocessed_columns!(
    Qm31OpsColumns,
    [
        qm_31_ops_add_flag,
        qm_31_ops_sub_flag,
        qm_31_ops_mul_flag,
        qm_31_ops_pointwise_mul_flag,
        qm_31_ops_in_0_address,
        qm_31_ops_in_1_address,
        qm_31_ops_out_address,
        qm_31_ops_mults
    ]
);
define_preprocessed_columns!(
    TripleXorColumns,
    [
        triple_xor_input_addr_0,
        triple_xor_input_addr_1,
        triple_xor_input_addr_2,
        triple_xor_output_addr,
        triple_xor_multiplicity
    ]
);
define_preprocessed_columns!(
    M31ToU32Columns,
    [m31_to_u32_input_addr, m31_to_u32_output_addr, m31_to_u32_multiplicity]
);
define_preprocessed_columns!(
    BlakeGGateColumns,
    [
        blake_g_gate_input_addr_a,
        blake_g_gate_input_addr_b,
        blake_g_gate_input_addr_c,
        blake_g_gate_input_addr_d,
        blake_g_gate_input_addr_f0,
        blake_g_gate_input_addr_f1,
        blake_g_gate_output_addr_a,
        blake_g_gate_output_addr_b,
        blake_g_gate_output_addr_c,
        blake_g_gate_output_addr_d,
        blake_g_gate_multiplicity
    ]
);
define_preprocessed_columns!(
    U32AddColumns,
    [u32_add_in0_addr, u32_add_in1_addr, u32_add_out_addr, u32_add_multiplicity]
);
define_preprocessed_columns!(
    Sha256ScheduleColumns,
    [
        sha256_schedule_window_addr_0,
        sha256_schedule_window_addr_1,
        sha256_schedule_window_addr_2,
        sha256_schedule_window_addr_3,
        sha256_schedule_window_addr_4,
        sha256_schedule_window_addr_5,
        sha256_schedule_window_addr_6,
        sha256_schedule_window_addr_7,
        sha256_schedule_window_addr_8,
        sha256_schedule_window_addr_9,
        sha256_schedule_window_addr_10,
        sha256_schedule_window_addr_11,
        sha256_schedule_window_addr_12,
        sha256_schedule_window_addr_13,
        sha256_schedule_window_addr_14,
        sha256_schedule_window_addr_15,
        sha256_schedule_out_addr_0,
        sha256_schedule_out_addr_1,
        sha256_schedule_out_addr_2,
        sha256_schedule_out_addr_3,
        sha256_schedule_out_addr_4,
        sha256_schedule_out_addr_5,
        sha256_schedule_out_addr_6,
        sha256_schedule_out_addr_7,
        sha256_schedule_multiplicity
    ]
);
define_preprocessed_columns!(
    Sha256RoundsColumns,
    [
        sha256_rounds_state_in_addr_0,
        sha256_rounds_state_in_addr_1,
        sha256_rounds_state_in_addr_2,
        sha256_rounds_state_in_addr_3,
        sha256_rounds_state_in_addr_4,
        sha256_rounds_state_in_addr_5,
        sha256_rounds_state_in_addr_6,
        sha256_rounds_state_in_addr_7,
        sha256_rounds_w_addr_0,
        sha256_rounds_w_addr_1,
        sha256_rounds_w_addr_2,
        sha256_rounds_w_addr_3,
        sha256_rounds_state_out_addr_0,
        sha256_rounds_state_out_addr_1,
        sha256_rounds_state_out_addr_2,
        sha256_rounds_state_out_addr_3,
        sha256_rounds_state_out_addr_4,
        sha256_rounds_state_out_addr_5,
        sha256_rounds_state_out_addr_6,
        sha256_rounds_state_out_addr_7,
        sha256_rounds_multiplicity,
        sha256_rounds_k_lo_0,
        sha256_rounds_k_lo_1,
        sha256_rounds_k_lo_2,
        sha256_rounds_k_lo_3,
        sha256_rounds_k_hi_0,
        sha256_rounds_k_hi_1,
        sha256_rounds_k_hi_2,
        sha256_rounds_k_hi_3
    ]
);

/// Bit widths of the bitwise-XOR lookup tables (three columns each; a table of `n` bits has
/// `2^(2n)` rows).
const XOR_TABLE_N_BITS: [u32; 5] = [4, 7, 8, 9, 10];
/// Log size of the sequence column (`0..2^n`, used by `range_check_16`).
const SEQ_LOG_SIZE: u32 = 16;
/// Columns per bitwise-XOR table: `rhs`, `lhs`, and their XOR.
const N_XOR_TABLE_COLUMNS: usize = 3;

/// The ids and log sizes of the fixed lookup-table columns, in commitment order: the sequence
/// column, then the three columns of the bitwise-XOR table of each bit width.
fn fixed_column_layout() -> impl Iterator<Item = (String, u32)> {
    chain!(
        [(format!("seq_{SEQ_LOG_SIZE}"), SEQ_LOG_SIZE)],
        XOR_TABLE_N_BITS.into_iter().flat_map(|n_bits| {
            (0..N_XOR_TABLE_COLUMNS).map(move |i| (format!("bitwise_xor_{n_bits}_{i}"), 2 * n_bits))
        }),
    )
}

/// The values of the fixed lookup-table columns, in the same order as [`fixed_column_layout`].
fn fixed_column_values() -> impl Iterator<Item = Vec<usize>> {
    chain!(
        [(0..1_usize << SEQ_LOG_SIZE).collect()],
        XOR_TABLE_N_BITS.into_iter().flat_map(xor_table_columns),
    )
}

/// The three columns of the `bitwise_xor_{n_bits}` table, over its `2^(2 * n_bits)` rows: row `i`
/// holds `rhs = i >> n_bits`, `lhs = i & (2^n_bits - 1)`, and their XOR — every ordered pair of
/// `n_bits`-bit values.
fn xor_table_columns(n_bits: u32) -> [Vec<usize>; N_XOR_TABLE_COLUMNS] {
    let size = 1_usize << (2 * n_bits);
    let mask = (1_usize << n_bits) - 1;
    let mut columns: [Vec<usize>; N_XOR_TABLE_COLUMNS] =
        std::array::from_fn(|_| Vec::with_capacity(size));
    for row in 0..size {
        let (rhs, lhs) = (row >> n_bits, row & mask);
        columns[0].push(rhs);
        columns[1].push(lhs);
        columns[2].push(rhs ^ lhs);
    }
    columns
}

/// The preprocessed-trace layout of a circuit whose components are padded to `sizes` (powers of
/// two, except that an absent SHA-256 component has size 0 and no columns), without building it:
/// each column's log size, in commitment order. Matches what
/// [`PreprocessedCircuit::preprocess_circuit`] produces for such a circuit — both take the ids
/// and their order from the same generated lists, and each component's columns are as long as
/// the component.
pub fn layout_from_component_sizes(
    sizes: &ComponentSizes,
) -> OrderedHashMap<PreProcessedColumnId, u32> {
    let mut entries: Vec<(String, u32)> = vec![];
    let mut push = |ids: &[&str], size: usize| {
        assert!(size.is_power_of_two());
        entries.extend(ids.iter().map(|id| (id.to_string(), size.ilog2())));
    };
    // Order of components here must match `PreprocessedCircuit::from_finalized_circuit`.
    push(EqColumns::IDS, sizes.eq);
    push(Qm31OpsColumns::IDS, sizes.qm31_ops);
    push(TripleXorColumns::IDS, sizes.triple_xor);
    push(M31ToU32Columns::IDS, sizes.m31_to_u32);
    push(BlakeGGateColumns::IDS, sizes.blake_g_gate);
    // An absent SHA-256 component (0 rows) has no columns.
    for (ids, size) in [
        (U32AddColumns::IDS, sizes.u32_add),
        (Sha256ScheduleColumns::IDS, sizes.sha256_schedule),
        (Sha256RoundsColumns::IDS, sizes.sha256_rounds),
    ] {
        if size > 0 {
            push(ids, size);
        }
    }
    entries.extend(fixed_column_layout());
    // The same order as `PreProcessedTrace::sort_by_size` (stable, so ties keep insertion order).
    entries.sort_by_key(|(_, log_size)| *log_size);
    entries.into_iter().map(|(id, log_size)| (PreProcessedColumnId { id }, log_size)).collect()
}

#[derive(Copy, Clone, PartialEq)]
enum OpCode {
    Add,
    Sub,
    Mul,
    PointwiseMul,
}

impl Qm31OpsColumns {
    /// Appends a row: the one-hot op-code flags, set for `op_code` and clear elsewhere, then the
    /// two input addresses, the output address and the multiplicity.
    fn push_op_row(&mut self, op_code: OpCode, addresses_and_mult: [usize; 4]) {
        let flags = [OpCode::Add, OpCode::Sub, OpCode::Mul, OpCode::PointwiseMul]
            .map(|op| usize::from(op == op_code));
        self.push_row(chain!(flags, addresses_and_mult));
    }
}

/// Adds the binary operation gates to the qm31 ops preprocessed trace.
fn fill_binary_op_columns<G: Gate>(
    gates: &[G],
    op_code: OpCode,
    multiplicities: &[usize],
    columns: &mut Qm31OpsColumns,
) {
    for gate in gates.iter() {
        let [in0, in1] = gate.uses()[..] else { panic!("Expected 2 uses for gate") };
        let [out] = gate.yields()[..] else { panic!("Expected 1 yield for gate") };
        // TODO(Gali): Consider negating the multiplicities.
        columns.push_op_row(op_code, [in0, in1, out, multiplicities[out]]);
    }
}

/// Implements a permutation gate with n inputs and n outputs using 2n Add gates.
///
/// Process:
/// 1. First n gates: Write inputs to permutation wire
///    - `permutation_wire = Add(0, input_i)` for each input i
/// 2. Next n gates: Read outputs from permutation wire
///    - `output_i = Add(0, permutation_wire)` for each output i
///
/// Using the same wire address for all the inputs with multiplicity 1 ensures that the outputs
/// are a permutation of the inputs.
fn fill_permutation_columns(
    gates: &[Permutation],
    multiplicities: &[usize],
    columns: &mut Qm31OpsColumns,
    first_unused_address: usize,
) {
    for (permutation_address, gate) in (first_unused_address..).zip(gates) {
        let inputs = gate.uses();
        let outputs = gate.yields();

        // TODO(alonf): Parallelize.
        for (input, output) in zip_eq(inputs, outputs) {
            // Input row.
            columns.push_op_row(OpCode::Add, [0, input, permutation_address, 1]);
            // Output row.
            columns
                .push_op_row(OpCode::Add, [0, permutation_address, output, multiplicities[output]]);
        }
    }
}

/// The circuit gates that map onto the qm31_ops component.
struct Qm31OpsGates<'a> {
    add: &'a [Add],
    sub: &'a [Sub],
    mul: &'a [Mul],
    pointwise_mul: &'a [PointwiseMul],
    permutation: &'a [Permutation],
}

/// Adds the preprocessed columns of qm31_ops component to the preprocessed trace. If the component
/// is empty, no columns are added. Preprocessed columns are in the following format:
/// | add_flag | sub_flag | mul_flag | pointwise_mul_flag | in0_address | in1_address | out_address | mults |
///
/// `n_vars` is the total number of circuit variables, used as the first unused wire address for the
/// permutation columns.
fn add_qm31_ops_to_preprocessed_trace(
    gates: Qm31OpsGates<'_>,
    n_vars: usize,
    multiplicities: &[usize],
    pp_trace: &mut PreProcessedTrace,
) -> Qm31OpsTraceGenerator {
    let Qm31OpsGates { add, sub, mul, pointwise_mul, permutation } = gates;
    let mut columns = Qm31OpsColumns::default();
    fill_binary_op_columns(add, OpCode::Add, multiplicities, &mut columns);
    fill_binary_op_columns(sub, OpCode::Sub, multiplicities, &mut columns);
    fill_binary_op_columns(mul, OpCode::Mul, multiplicities, &mut columns);
    fill_binary_op_columns(pointwise_mul, OpCode::PointwiseMul, multiplicities, &mut columns);
    // Every column is as long as the binary-op rows written so far; the flags are one such column.
    let qm31_ops_trace_generator =
        Qm31OpsTraceGenerator { first_permutation_row: columns.qm_31_ops_add_flag.len() };

    fill_permutation_columns(permutation, multiplicities, &mut columns, n_vars);

    columns.push_to(pp_trace);
    qm31_ops_trace_generator
}

/// Adds the preprocessed columns of eq component to the preprocessed trace. If the component
/// is empty, no columns are added. Preprocessed columns are in the following format:
/// | in0_address | in1_address |
fn add_eq_to_preprocessed_trace(eq: &[Eq], pp_trace: &mut PreProcessedTrace) {
    let mut columns = EqColumns::default();
    for Eq { in0, in1 } in eq {
        columns.push_row([*in0, *in1]);
    }

    columns.push_to(pp_trace);
}

/// Adds TripleXor gates to the preprocessed trace. Preprocessed columns are in the format:
/// | input_addr_0 | input_addr_1 | input_addr_2 | output_addr | multiplicity |
fn add_triple_xor_to_preprocessed_trace(
    triple_xor: &[TripleXor],
    multiplicities: &[usize],
    pp_trace: &mut PreProcessedTrace,
) {
    let mut columns = TripleXorColumns::default();
    for TripleXor { input_a, input_b, input_c, out } in triple_xor.iter() {
        columns.push_row([*input_a, *input_b, *input_c, *out, multiplicities[*out]]);
    }

    columns.push_to(pp_trace);
}

/// Adds M31ToU32 gates to the preprocessed trace. Preprocessed columns are in the format:
/// | input_address | output_address | multiplicity |
fn add_m31_to_u32_to_preprocessed_trace(
    m31_to_u32: &[M31ToU32],
    multiplicities: &[usize],
    pp_trace: &mut PreProcessedTrace,
) {
    let mut columns = M31ToU32Columns::default();
    for M31ToU32 { input, out } in m31_to_u32.iter() {
        columns.push_row([*input, *out, multiplicities[*out]]);
    }

    columns.push_to(pp_trace);
}

/// Adds BlakeGGate gates to the preprocessed trace. Preprocessed columns are in the format:
/// | input_addr_a | input_addr_b | input_addr_c | input_addr_d | input_addr_f0 | input_addr_f1 |
/// | output_addr_a | output_addr_b | output_addr_c | output_addr_d | multiplicity |
fn add_blake_g_gate_to_preprocessed_trace(
    blake_g_gate: &[BlakeGGate],
    multiplicities: &[usize],
    pp_trace: &mut PreProcessedTrace,
) {
    let mut columns = BlakeGGateColumns::default();
    for BlakeGGate {
        input_a,
        input_b,
        input_c,
        input_d,
        input_f0,
        input_f1,
        out_a,
        out_b,
        out_c,
        out_d,
    } in blake_g_gate.iter()
    {
        let outputs = [*out_a, *out_b, *out_c, *out_d];
        // All four outputs of a Blake G gate share one multiplicity column. In the Blake
        // construction, each G output is consumed exactly once (by another G step or by the
        // triple-XOR).
        let mult = shared_multiplicity(&outputs, multiplicities, "BlakeGGate");
        columns.push_row(chain!(
            [*input_a, *input_b, *input_c, *input_d, *input_f0, *input_f1],
            outputs,
            [mult]
        ));
    }

    columns.push_to(pp_trace);
}

/// The multiplicity shared by all the words a gate yields: their common number of uses. Panics if
/// the words are used unevenly, as the component has one multiplicity column for all of them
/// (the SHA-256 builders wire every word of one gate to the same number of gates).
fn shared_multiplicity(outputs: &[usize], multiplicities: &[usize], gate_name: &str) -> usize {
    let mult = multiplicities[outputs[0]];
    for y in &outputs[1..] {
        assert_eq!(multiplicities[*y], mult, "{gate_name} output multiplicities must be identical");
    }
    mult
}

/// Adds U32Add gates to the preprocessed trace. Preprocessed columns are in the format:
/// | in0_addr | in1_addr | out_addr | multiplicity |
fn add_u32_add_to_preprocessed_trace(
    u32_add: &[U32Add],
    multiplicities: &[usize],
    pp_trace: &mut PreProcessedTrace,
) {
    let mut columns = U32AddColumns::default();
    for U32Add { in0, in1, out } in u32_add.iter() {
        columns.push_row([*in0, *in1, *out, multiplicities[*out]]);
    }

    columns.push_to(pp_trace);
}

/// Adds Sha256Schedule gates to the preprocessed trace. Preprocessed columns are in the format:
/// | window_addr_0..15 | out_addr_0..7 | multiplicity |
fn add_sha256_schedule_to_preprocessed_trace(
    sha256_schedule: &[Sha256Schedule],
    multiplicities: &[usize],
    pp_trace: &mut PreProcessedTrace,
) {
    let mut columns = Sha256ScheduleColumns::default();
    for Sha256Schedule { window, out } in sha256_schedule.iter() {
        let mult = shared_multiplicity(out, multiplicities, "Sha256Schedule");
        columns.push_row(chain!(*window, *out, [mult]));
    }

    columns.push_to(pp_trace);
}

/// Adds Sha256Rounds gates to the preprocessed trace. Preprocessed columns are in the format:
/// | state_in_addr_0..7 | w_addr_0..3 | state_out_addr_0..7 | multiplicity | k_lo_0..3 | k_hi_0..3 |
///
/// The `K` columns of a gate's row hold its round constants `K[4·group + r]` (FIPS 180-4 §4.2.2)
/// for `r` in `0..4`, split into 16-bit limbs `k_lo_r = K & 0xffff` and `k_hi_r = K >> 16`. The
/// AIR reads them unconstrained, so these values alone fix the constants the proof uses.
fn add_sha256_rounds_to_preprocessed_trace(
    sha256_rounds: &[Sha256Rounds],
    multiplicities: &[usize],
    pp_trace: &mut PreProcessedTrace,
) {
    let mut columns = Sha256RoundsColumns::default();
    for Sha256Rounds { state_in, w, group, state_out } in sha256_rounds.iter() {
        let mult = shared_multiplicity(state_out, multiplicities, "Sha256Rounds");
        // Panics unless `group < 16`.
        let k = sha256_round_constants(*group);
        columns.push_row(chain!(
            *state_in,
            *w,
            *state_out,
            [mult],
            k.map(|k| usize::try_from(k & 0xffff).unwrap()),
            k.map(|k| usize::try_from(k >> 16).unwrap())
        ));
    }

    columns.push_to(pp_trace);
}

/// A collection of preprocessed columns, whose values are publicly acknowledged, and independent of
/// the proof.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreProcessedTrace {
    columns: OrderedHashMap<PreProcessedColumnId, Vec<usize>>,
}

/// Log2 of a preprocessed column's length. Panics if the length is not a power of two.
fn column_log_size(id: &PreProcessedColumnId, column: &[usize]) -> u32 {
    safe_log2(column.len() as u128).unwrap_or_else(|| {
        panic!("Preprocessed column {id:?} has a non-power-of-two length {}", column.len())
    })
}

impl PreProcessedTrace {
    fn push_column(&mut self, id: PreProcessedColumnId, column: Vec<usize>) {
        assert!(
            self.columns.insert(id.clone(), column).is_none(),
            "Duplicate preprocessed column id: {id:?}"
        );
    }

    /// Sorts preprocessed columns by size (ascending), preserving original order for ties.
    fn sort_by_size(&mut self) {
        // `IndexMap::sort_by` is a stable sort, so ties keep insertion order.
        self.columns.sort_by(|_, c1, _, c2| c1.len().cmp(&c2.len()));
    }
    /// Adds preprocessed columns that are fixed lookup tables, independent of the circuit's gates.
    ///
    /// Unlike the per-component helpers (e.g. `add_eq_to_preprocessed_trace`), these columns do not
    /// depend on the circuit gates or their multiplicities. They provide constant lookup
    /// infrastructure referenced by certain components:
    /// - `seq_16`: the sequence `0..2^16`, used by `range_check_16`.
    /// - `bitwise_xor_{n}_{0,1,2}`: three columns per bit width n, where `_0` and `_1` run over
    ///   every ordered pair of n-bit values (`rhs`, `lhs`) and `_2` holds their XOR, used by the
    ///   `VerifyBitwiseXor` components.
    fn add_fixed_preprocessed_columns(pp_trace: &mut PreProcessedTrace) {
        for ((id, _log_size), column) in zip_eq(fixed_column_layout(), fixed_column_values()) {
            pp_trace.push_column(PreProcessedColumnId { id }, column);
        }
    }

    pub fn log_sizes(&self) -> OrderedHashMap<PreProcessedColumnId, u32> {
        self.columns.iter().map(|(id, column)| (id.clone(), column_log_size(id, column))).collect()
    }

    /// Log2 of the trace size: the largest column's log size.
    pub fn trace_log_size(&self) -> u32 {
        *self.log_sizes().values().max().expect("the preprocessed trace is non-empty")
    }

    pub fn ids(&self) -> Vec<PreProcessedColumnId> {
        self.columns.keys().cloned().collect()
    }

    pub fn n_columns(&self) -> usize {
        self.columns.len()
    }

    #[cfg(feature = "prover")]
    pub fn get_trace<B: Backend>(&self) -> Vec<CircleEvaluation<B, BaseField, BitReversedOrder>> {
        let to_evaluation = |id: &PreProcessedColumnId, vec: &[usize]| {
            let col = Col::<B, BaseField>::from_iter(vec.iter().cloned().map(BaseField::from));
            CircleEvaluation::new(CanonicCoset::new(column_log_size(id, vec)).circle_domain(), col)
        };

        self.columns.iter().map(|(id, c)| to_evaluation(id, c)).collect()
    }

    pub fn get_column(&self, id: &PreProcessedColumnId) -> &Vec<usize> {
        self.columns.get(id).unwrap_or_else(|| panic!("Missing preprocessed column {id:?}"))
    }

    #[cfg(feature = "prover")]
    pub fn get_packed_column(&self, id: &PreProcessedColumnId) -> Vec<PackedM31> {
        let column = self.get_column(id);
        column
            .as_chunks::<N_LANES>()
            .0
            .iter()
            .map(|c| PackedM31::from_array(c.map(BaseField::from)))
            .collect::<Vec<_>>()
    }
}

/// A finalized circuit ready for proving: its fixed preprocessed trace together with the
/// parameters derived from the circuit's structure.
#[derive(Debug, PartialEq)]
pub struct PreprocessedCircuit {
    /// The fixed preprocessed trace columns, shared (via `Arc`) between the prover and the
    /// components that read them during witness generation.
    pub preprocessed_trace: Arc<PreProcessedTrace>,
    /// Index of the first permutation row in the qm31_ops component, i.e. the number of
    /// (non-permutation) binary-op rows that precede the permutation rows.
    pub first_permutation_row: usize,
    /// Number of public output values of the circuit (excluding the output gate of the `u` wire).
    pub n_outputs: usize,
    /// The row count of each sized AIR component of the circuit it was built from: the padded
    /// sizes when built by [`Self::preprocess_circuit`] (which pads first), the raw counts when
    /// [`Self::from_finalized_circuit`] is called on an unpadded circuit. Only padded sizes
    /// determine the preprocessed layout (see [`layout_from_component_sizes`]).
    pub component_sizes: ComponentSizes,
}

impl PreprocessedCircuit {
    /// Finalizes the context, then builds the preprocessed circuit.
    pub fn preprocess_circuit(context: &mut FinalizedContext<impl IValue>) -> Self {
        pad_context(context);
        Self::from_finalized_circuit(context.circuit())
    }

    /// Log2 of the circuit's base trace size: the largest preprocessed column's log size.
    pub fn trace_log_size(&self) -> u32 {
        self.preprocessed_trace.trace_log_size()
    }

    /// The Merkle root of this circuit's preprocessed trace under `MC`, committed exactly as
    /// [`stwo::prover::CommitmentTreeProver`] does inside the circuit prover, so the result equals
    /// tree 0's commitment in a proof of this circuit committed with that channel.
    ///
    /// `log_blowup_factor` is the circuit prover's blowup (the one in the proof's `PcsConfig`),
    /// which also fixes the lifting log size at `trace_log_size + log_blowup_factor`.
    #[cfg(feature = "prover")]
    pub fn preprocessed_root<MC: MerkleChannel>(
        &self,
        log_blowup_factor: u32,
    ) -> <MC::H as Hasher>::Hash
    where
        SimdBackend: BackendForChannel<MC>,
    {
        let lifting_log_size = self.trace_log_size() + log_blowup_factor;
        let twiddles = SimdBackend::precompute_twiddles(
            CanonicCoset::new(lifting_log_size).circle_domain().half_coset,
        );
        let preprocessed_trace = self.preprocessed_trace.get_trace::<SimdBackend>();
        let preprocessed_trace_polys =
            SimdBackend::interpolate_columns(preprocessed_trace, &twiddles);
        let preprocessed_tree = CommitmentTreeProver::<SimdBackend, MC>::new(
            preprocessed_trace_polys,
            log_blowup_factor,
            &twiddles,
            true,
            lifting_log_size,
            &BaseColumnPool::<SimdBackend>::new(),
        );
        preprocessed_tree.commitment.root()
    }

    /// Builds the preprocessed circuit data (trace + params) from a finalized circuit.
    pub fn from_finalized_circuit(circuit: &Circuit) -> Self {
        let mut pp_trace = PreProcessedTrace::default();

        // Adjust multiplicities to account for the use of the constant 0 in the permutation gate
        // implementation. See `fill_permutation_columns` for details.
        let mut multiplicities = circuit.compute_multiplicities().0;
        let additional_zero_multiplicity: usize =
            circuit.permutation.iter().map(|gate| gate.inputs.len() + gate.outputs.len()).sum();
        multiplicities[0] += additional_zero_multiplicity;

        let Circuit {
            n_vars,
            add,
            sub,
            mul,
            pointwise_mul,
            permutation,
            eq,
            triple_xor,
            m31_to_u32,
            blake_g_gate,
            u32_add,
            sha256_schedule,
            sha256_rounds,
            output,
        } = circuit;

        // Add Eq columns.
        add_eq_to_preprocessed_trace(eq, &mut pp_trace);
        // Add QM31 operations columns.
        let qm31_ops_trace_generator = add_qm31_ops_to_preprocessed_trace(
            Qm31OpsGates { add, sub, mul, pointwise_mul, permutation },
            *n_vars,
            &multiplicities,
            &mut pp_trace,
        );
        // Add TripleXor columns.
        add_triple_xor_to_preprocessed_trace(triple_xor, &multiplicities, &mut pp_trace);
        // Add M31ToU32 columns.
        add_m31_to_u32_to_preprocessed_trace(m31_to_u32, &multiplicities, &mut pp_trace);
        // Add BlakeGGate columns.
        add_blake_g_gate_to_preprocessed_trace(blake_g_gate, &multiplicities, &mut pp_trace);
        // An absent SHA-256 component (no gates) gets no columns, as in
        // `layout_from_component_sizes`.
        // Add U32Add columns.
        if !u32_add.is_empty() {
            add_u32_add_to_preprocessed_trace(u32_add, &multiplicities, &mut pp_trace);
        }
        // Add Sha256Schedule columns.
        if !sha256_schedule.is_empty() {
            add_sha256_schedule_to_preprocessed_trace(
                sha256_schedule,
                &multiplicities,
                &mut pp_trace,
            );
        }
        // Add Sha256Rounds columns.
        if !sha256_rounds.is_empty() {
            add_sha256_rounds_to_preprocessed_trace(sha256_rounds, &multiplicities, &mut pp_trace);
        }

        PreProcessedTrace::add_fixed_preprocessed_columns(&mut pp_trace);
        pp_trace.sort_by_size();

        Self {
            preprocessed_trace: Arc::new(pp_trace),
            first_permutation_row: qm31_ops_trace_generator.first_permutation_row,
            // Discard the output gate of the `u` wire.
            n_outputs: output.len() - 1,
            component_sizes: circuit_component_sizes(circuit),
        }
    }
}
