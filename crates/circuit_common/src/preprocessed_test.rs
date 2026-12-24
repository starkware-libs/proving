use circuits::circuit::{
    Add, BlakeGGate, Circuit, Eq, M31ToU32, Mul, Output, PointwiseMul, Sha256Schedule, Sub,
    TripleXor, U32Add,
};
use circuits::context::FinalizedContext;
use circuits::sha256::SHA256_K;
use expect_test::expect;
use itertools::{Itertools, zip_eq};
use stwo::core::fields::qm31::QM31;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
use stwo::prover::backend::Column;
use stwo::prover::backend::simd::SimdBackend;
use stwo_constraint_framework::preprocessed_columns::PreProcessedColumnId;

use crate::finalize::test::sha256_context;
use crate::finalize::{circuit_component_sizes, pad_context};
use crate::preprocessed::{
    PreProcessedTrace, PreprocessedCircuit, add_sha256_schedule_to_preprocessed_trace,
    fixed_column_layout, fixed_column_values, layout_from_component_sizes,
};

/// A small circuit with power-of-two row counts in every component: 2 eq, 8 qm31_ops (binary
/// only), and 16 each of triple_xor, m31_to_u32 and blake_g_gate.
fn sample_circuit() -> Circuit {
    let mut circuit = Circuit::default();
    circuit.add.push(Add { in0: 0, in1: 1, out: 2 });
    circuit.add.push(Add { in0: 3, in1: 4, out: 5 });
    circuit.sub.push(Sub { in0: 6, in1: 7, out: 8 });
    circuit.sub.push(Sub { in0: 9, in1: 10, out: 11 });
    circuit.mul.push(Mul { in0: 12, in1: 13, out: 14 });
    circuit.mul.push(Mul { in0: 15, in1: 16, out: 17 });
    circuit.pointwise_mul.push(PointwiseMul { in0: 18, in1: 19, out: 20 });
    circuit.pointwise_mul.push(PointwiseMul { in0: 21, in1: 22, out: 23 });
    circuit.eq.push(Eq { in0: 0, in1: 1 });
    circuit.eq.push(Eq { in0: 0, in1: 2 });
    for i in 0..16 {
        circuit.triple_xor.push(TripleXor { input_a: 0, input_b: 1, input_c: 2, out: 56 + i });
    }
    for i in 0..16 {
        let o = 88 + 4 * i;
        circuit.blake_g_gate.push(BlakeGGate {
            input_a: 0,
            input_b: 1,
            input_c: 2,
            input_d: 3,
            input_f0: 4,
            input_f1: 5,
            out_a: o,
            out_b: o + 1,
            out_c: o + 2,
            out_d: o + 3,
        });
    }
    for i in 0..16 {
        circuit.m31_to_u32.push(M31ToU32 { input: 0, out: 72 + i });
    }
    circuit.n_vars = 152;
    // A circuit must always have at least one output.
    circuit.output.push(Output { in0: 0 });
    circuit
}

#[test]
fn test_preprocess_circuit() {
    let preprocessed_trace = PreprocessedCircuit::from_finalized_circuit(&sample_circuit())
        .preprocessed_trace
        .get_trace::<SimdBackend>();

    assert_eq!(preprocessed_trace.len(), 45);
    let lengths = preprocessed_trace.iter().map(|column| column.values.len()).collect_vec();
    expect![[r#"
        [
            2,
            2,
            8,
            8,
            8,
            8,
            8,
            8,
            8,
            8,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            16,
            256,
            256,
            256,
            16384,
            16384,
            16384,
            65536,
            65536,
            65536,
            65536,
            262144,
            262144,
            262144,
            1048576,
            1048576,
            1048576,
        ]
    "#]]
    .assert_debug_eq(&lengths);
}

/// [`layout_from_component_sizes`] must reproduce a real preprocessed trace's layout — ids, log
/// sizes and commitment order (`OrderedHashMap` equality is order-sensitive) — for a circuit
/// whose components have exactly those sizes.
#[test]
fn test_layout_from_component_sizes_matches_preprocessed_trace() {
    let circuit = sample_circuit();
    let sizes = circuit_component_sizes(&circuit);
    let preprocessed_circuit = PreprocessedCircuit::from_finalized_circuit(&circuit);
    assert_eq!(preprocessed_circuit.component_sizes, sizes);
    let real = preprocessed_circuit.preprocessed_trace;
    assert_eq!(real.log_sizes(), layout_from_component_sizes(&sizes));
}

/// The two halves of the fixed-column definition must agree: one column of values per layout
/// entry, each as long as the log size the layout declares — the layout is what
/// [`layout_from_component_sizes`] promises about columns it never builds.
#[test]
fn test_fixed_column_values_match_layout() {
    let layout = fixed_column_layout().collect_vec();
    let values = fixed_column_values().collect_vec();
    assert_eq!(layout.len(), values.len(), "one column of values per layout entry");
    for ((id, log_size), column) in zip_eq(layout, values) {
        assert_eq!(column.len(), 1 << log_size, "length of column {id}");
    }
}

/// Whether `id` is a column of one of the three SHA-256 components.
fn is_sha256_column(id: &PreProcessedColumnId) -> bool {
    id.id.starts_with("u32_add_") || id.id.starts_with("sha256_")
}

/// A circuit without SHA-256 gates has none of their columns, neither in the real preprocessed
/// trace nor in [`layout_from_component_sizes`], and the two agree.
#[test]
fn test_no_sha256_gates_no_sha256_columns() {
    let circuit = sample_circuit();
    let layout = layout_from_component_sizes(&circuit_component_sizes(&circuit));
    assert!(!layout.keys().any(is_sha256_column));
    assert_eq!(layout.len(), 45);

    let real = PreprocessedCircuit::from_finalized_circuit(&circuit).preprocessed_trace;
    assert_eq!(real.log_sizes(), layout);
}

/// A circuit whose only SHA-256 gates are `u32_add` gates has the four `u32_add` columns and no
/// `sha256_schedule` or `sha256_rounds` column, in both the real trace and the layout.
#[test]
fn test_only_u32_add_gates_only_u32_add_columns() {
    let mut circuit = sample_circuit();
    for i in 0..16 {
        circuit.u32_add.push(U32Add { in0: 0, in1: 1, out: circuit.n_vars + i });
    }
    circuit.n_vars += 16;
    let sizes = circuit_component_sizes(&circuit);
    assert_eq!((sizes.u32_add, sizes.sha256_schedule, sizes.sha256_rounds), (16, 0, 0));

    let layout = layout_from_component_sizes(&sizes);
    let sha256_ids =
        layout.keys().filter(|id| is_sha256_column(id)).map(|id| id.id.as_str()).collect_vec();
    assert_eq!(
        sha256_ids,
        ["u32_add_in0_addr", "u32_add_in1_addr", "u32_add_out_addr", "u32_add_multiplicity"]
    );
    assert_eq!(layout.len(), 45 + 4);

    let real = PreprocessedCircuit::from_finalized_circuit(&circuit).preprocessed_trace;
    assert_eq!(real.log_sizes(), layout);
}

/// The preprocessed trace of a circuit without SHA-256 gates has no SHA-256 column: the column ids
/// and log sizes in commitment order, and the commitment root, are the pinned eleven-component
/// ones.
#[test]
fn test_preprocessed_trace_without_sha256_unchanged() {
    let preprocessed = PreprocessedCircuit::from_finalized_circuit(&sample_circuit());
    let layout = preprocessed
        .preprocessed_trace
        .log_sizes()
        .iter()
        .map(|(id, log_size)| format!("{} {log_size}", id.id))
        .collect_vec();
    expect![[r#"
        [
            "eq_in0_address 1",
            "eq_in1_address 1",
            "qm_31_ops_add_flag 3",
            "qm_31_ops_sub_flag 3",
            "qm_31_ops_mul_flag 3",
            "qm_31_ops_pointwise_mul_flag 3",
            "qm_31_ops_in_0_address 3",
            "qm_31_ops_in_1_address 3",
            "qm_31_ops_out_address 3",
            "qm_31_ops_mults 3",
            "triple_xor_input_addr_0 4",
            "triple_xor_input_addr_1 4",
            "triple_xor_input_addr_2 4",
            "triple_xor_output_addr 4",
            "triple_xor_multiplicity 4",
            "m31_to_u32_input_addr 4",
            "m31_to_u32_output_addr 4",
            "m31_to_u32_multiplicity 4",
            "blake_g_gate_input_addr_a 4",
            "blake_g_gate_input_addr_b 4",
            "blake_g_gate_input_addr_c 4",
            "blake_g_gate_input_addr_d 4",
            "blake_g_gate_input_addr_f0 4",
            "blake_g_gate_input_addr_f1 4",
            "blake_g_gate_output_addr_a 4",
            "blake_g_gate_output_addr_b 4",
            "blake_g_gate_output_addr_c 4",
            "blake_g_gate_output_addr_d 4",
            "blake_g_gate_multiplicity 4",
            "bitwise_xor_4_0 8",
            "bitwise_xor_4_1 8",
            "bitwise_xor_4_2 8",
            "bitwise_xor_7_0 14",
            "bitwise_xor_7_1 14",
            "bitwise_xor_7_2 14",
            "seq_16 16",
            "bitwise_xor_8_0 16",
            "bitwise_xor_8_1 16",
            "bitwise_xor_8_2 16",
            "bitwise_xor_9_0 18",
            "bitwise_xor_9_1 18",
            "bitwise_xor_9_2 18",
            "bitwise_xor_10_0 20",
            "bitwise_xor_10_1 20",
            "bitwise_xor_10_2 20",
        ]
    "#]]
    .assert_debug_eq(&layout);
    expect!["e12c23a2b831b5fdf1c70778dd50d6cfbd7aa80c4e417ef09a7191d70ea39900"]
        .assert_eq(&format!("{:?}", preprocessed.preprocessed_root::<Blake2sMerkleChannel>(1)));
}

/// [`sha256_context`] padded with [`pad_context`].
fn padded_sha256_context(n_blocks: usize) -> FinalizedContext<QM31> {
    let mut context = sha256_context(n_blocks);
    pad_context(&mut context);
    context
}

/// The preprocessed column `id` of `pp_trace`.
fn column<'a>(pp_trace: &'a PreProcessedTrace, id: &str) -> &'a Vec<usize> {
    pp_trace.get_column(&PreProcessedColumnId { id: id.to_owned() })
}

/// The round constants `K[0..64]` of FIPS 180-4 §4.2.2, computed independently of
/// [`SHA256_K`]: `K[i]` is the first 32 bits of the fractional part of the cube root of the
/// `i`-th prime, i.e. `floor(cbrt(p · 2^96)) mod 2^32`, with an exact integer cube root.
fn fips_round_constants() -> [u32; 64] {
    let primes = (2_u128..).filter(|n| (2..*n).all(|d| n % d != 0)).take(64).collect_vec();
    std::array::from_fn(|i| {
        let n = primes[i] << 96;
        // The largest `x` with `x^3 <= n`; `n < 2^105`, so `x < 2^36` and `x^3` fits in a u128.
        let (mut lo, mut hi) = (0_u128, 1_u128 << 36);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if mid * mid * mid <= n { lo = mid } else { hi = mid }
        }
        lo as u32
    })
}

#[test]
fn test_sha256_k_matches_fips() {
    assert_eq!(SHA256_K, fips_round_constants());
}

/// Checks every SHA-256 preprocessed column of `circuit` against its gate list: addresses are the
/// gates' wires, multiplicities the yields' use counts, and the `K` limbs of each rounds row are
/// the FIPS 180-4 round constants of the gate's `group`.
fn check_sha256_columns(circuit: &Circuit) {
    let pp_trace = PreprocessedCircuit::from_finalized_circuit(circuit).preprocessed_trace;
    let multiplicities = circuit.compute_multiplicities().0;
    let k = fips_round_constants();

    let u32_add = &circuit.u32_add;
    let addrs = |f: fn(&U32Add) -> usize| u32_add.iter().map(f).collect_vec();
    assert_eq!(*column(&pp_trace, "u32_add_in0_addr"), addrs(|g| g.in0));
    assert_eq!(*column(&pp_trace, "u32_add_in1_addr"), addrs(|g| g.in1));
    assert_eq!(*column(&pp_trace, "u32_add_out_addr"), addrs(|g| g.out));
    assert_eq!(
        *column(&pp_trace, "u32_add_multiplicity"),
        u32_add.iter().map(|g| multiplicities[g.out]).collect_vec()
    );

    let schedule = &circuit.sha256_schedule;
    for i in 0..16 {
        let id = format!("sha256_schedule_window_addr_{i}");
        assert_eq!(*column(&pp_trace, &id), schedule.iter().map(|g| g.window[i]).collect_vec());
    }
    for i in 0..8 {
        let id = format!("sha256_schedule_out_addr_{i}");
        assert_eq!(*column(&pp_trace, &id), schedule.iter().map(|g| g.out[i]).collect_vec());
    }
    let mults = column(&pp_trace, "sha256_schedule_multiplicity");
    for (row, (gate, mult)) in zip_eq(schedule, mults).enumerate() {
        for (word, out) in gate.out.iter().enumerate() {
            assert_eq!(multiplicities[*out], *mult, "sha256_schedule row {row}, out word {word}");
        }
    }

    let rounds = &circuit.sha256_rounds;
    for i in 0..8 {
        let id = format!("sha256_rounds_state_in_addr_{i}");
        assert_eq!(*column(&pp_trace, &id), rounds.iter().map(|g| g.state_in[i]).collect_vec());
        let id = format!("sha256_rounds_state_out_addr_{i}");
        assert_eq!(*column(&pp_trace, &id), rounds.iter().map(|g| g.state_out[i]).collect_vec());
    }
    for i in 0..4 {
        let id = format!("sha256_rounds_w_addr_{i}");
        assert_eq!(*column(&pp_trace, &id), rounds.iter().map(|g| g.w[i]).collect_vec());
    }
    let mults = column(&pp_trace, "sha256_rounds_multiplicity");
    for (row, (gate, mult)) in zip_eq(rounds, mults).enumerate() {
        for (word, out) in gate.state_out.iter().enumerate() {
            assert_eq!(
                multiplicities[*out], *mult,
                "sha256_rounds row {row}, state_out word {word}"
            );
        }
    }
    for r in 0..4 {
        let k_lo = column(&pp_trace, &format!("sha256_rounds_k_lo_{r}"));
        let k_hi = column(&pp_trace, &format!("sha256_rounds_k_hi_{r}"));
        for (row, (gate, (lo, hi))) in zip_eq(rounds, zip_eq(k_lo, k_hi)).enumerate() {
            let k = usize::try_from(k[4 * gate.group + r]).unwrap();
            assert_eq!(
                (*lo, *hi),
                (k & 0xffff, k >> 16),
                "sha256_rounds row {row} (group {}), round {r}",
                gate.group
            );
        }
    }

    // The real trace's layout is the one computed from the component sizes.
    assert_eq!(
        pp_trace.log_sizes(),
        layout_from_component_sizes(&circuit_component_sizes(circuit))
    );
}

/// One block fills the rounds component exactly: row `g` runs group `g`, so its `K` columns hold
/// `K[4g..4g+4]`.
#[test]
fn test_sha256_columns_one_block() {
    let context = padded_sha256_context(1);
    let circuit = context.circuit();
    assert_eq!(
        (circuit.u32_add.len(), circuit.sha256_schedule.len(), circuit.sha256_rounds.len()),
        (16, 16, 16)
    );
    assert_eq!(circuit.sha256_rounds.iter().map(|g| g.group).collect_vec(), (0..16).collect_vec());
    check_sha256_columns(circuit);

    let pp_trace = PreprocessedCircuit::from_finalized_circuit(circuit).preprocessed_trace;
    for r in 0..4 {
        let k_lo = column(&pp_trace, &format!("sha256_rounds_k_lo_{r}"));
        let k_hi = column(&pp_trace, &format!("sha256_rounds_k_hi_{r}"));
        for g in 0..16 {
            let k = usize::try_from(SHA256_K[4 * g + r]).unwrap();
            assert_eq!((k_lo[g], k_hi[g]), (k & 0xffff, k >> 16), "row {g}, round {r}");
        }
    }
}

/// Three blocks pad the rounds component from 48 to 64 rows; the padding rows run group 0, so
/// their `K` columns hold `K[0..4]`.
#[test]
fn test_sha256_columns_padding_rows() {
    let context = padded_sha256_context(3);
    let circuit = context.circuit();
    assert_eq!(circuit.sha256_rounds.len(), 64);
    check_sha256_columns(circuit);

    let pp_trace = PreprocessedCircuit::from_finalized_circuit(circuit).preprocessed_trace;
    for (r, k) in SHA256_K[..4].iter().enumerate() {
        let k = usize::try_from(*k).unwrap();
        let k_lo = column(&pp_trace, &format!("sha256_rounds_k_lo_{r}"));
        let k_hi = column(&pp_trace, &format!("sha256_rounds_k_hi_{r}"));
        for (row, (lo, hi)) in zip_eq(k_lo, k_hi).enumerate().skip(48) {
            assert_eq!((*lo, *hi), (k & 0xffff, k >> 16), "row {row}, round {r}");
        }
    }
}

/// The schedule component has one multiplicity column for all eight outputs of a gate, so a gate
/// whose outputs are used unevenly is rejected.
#[test]
#[should_panic(expected = "Sha256Schedule output multiplicities must be identical")]
fn test_sha256_schedule_uneven_multiplicities() {
    let mut circuit = Circuit::default();
    circuit
        .sha256_schedule
        .push(Sha256Schedule { window: [0; 16], out: std::array::from_fn(|i| i + 1) });
    // Output 1 is used once, the other seven outputs not at all.
    circuit.eq.push(Eq { in0: 1, in1: 0 });
    circuit.n_vars = 9;
    let multiplicities = circuit.compute_multiplicities().0;
    add_sha256_schedule_to_preprocessed_trace(
        &circuit.sha256_schedule,
        &multiplicities,
        &mut PreProcessedTrace::default(),
    );
}
