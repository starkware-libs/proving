use std::collections::BTreeSet;

use air_common::UseOrYield;
use air_infra::core::air_body::{AirBody, AirBodyComponent};
use air_infra::core::air_fn::AirFn;
use air_infra::core::air_fn_registry::AirFnRegistry;
use air_infra::core::expressions::felt_expr::FeltExpr;
use air_infra::core::expressions::uint32_expr::UInt32Expr;
use air_infra::core::state::State;
use air_infra::core::variables::{AirVarImplInfo, AsProverType};
use air_infra::{const_expr, const_u32_expr};
use expect_test::expect;
use indexmap::IndexMap;
use stwo_cairo_common::prover_types::cpu::QM31;

use super::blake::blake_gate::*;
use super::blake::blake_output::*;
use super::blake::create_blake_round_input::IV;
use super::qm_31_ops::*;
use crate::circuit::sha256::schedule::{M, Sha256Schedule, WINDOW_SIZE};
use crate::circuit::sha256::u32_add::U32Add;

#[test]
fn test_add_mul_gate() {
    let op0 = [1, 2, 3, 4];
    let op1 = [0x12345678, 0x7fedcba9, 0x1033c4d6, 0x0fedcba9];
    let dst = (QM31::from_u32_unchecked(op0[0], op0[1], op0[2], op0[3])
        * QM31::from_u32_unchecked(op1[0], op1[1], op1[2], op1[3]))
    .to_m31_array();

    let func = Qm31Ops {};
    let (registry, _) = AirFnRegistry::new(&func);
    let (state, _) = registry.run_air(
        &func,
        (),
        [
            [const_expr!(op0[0]), const_expr!(op0[1]), const_expr!(op0[2]), const_expr!(op0[3])],
            [const_expr!(op1[0]), const_expr!(op1[1]), const_expr!(op1[2]), const_expr!(op1[3])],
            [
                const_expr!(dst[0].0),
                const_expr!(dst[1].0),
                const_expr!(dst[2].0),
                const_expr!(dst[3].0),
            ],
        ],
    );

    expect![[r#"
        (1, "input_op0_limb0"),
        (2, "input_op0_limb1"),
        (3, "input_op0_limb2"),
        (4, "input_op0_limb3"),
        (305419896, "input_op1_limb0"),
        (2146290601, "input_op1_limb1"),
        (271828182, "input_op1_limb2"),
        (267242409, "input_op1_limb3"),
        (59279500, "input_dst_limb0"),
        (1986757919, "input_dst_limb1"),
        (658375236, "input_dst_limb2"),
        (2028999219, "input_dst_limb3"),
    "#]]
    .assert_eq(&state.to_string());
}

#[test]
fn test_blake_gate() {
    let message: [u32; 16] = [
        876098866, 6998120, 13470920, 26317257, 58954531, 212272678, 420334798, 840571289,
        1684353892, 13158510, 25742556, 26845577, 51783203, 116180710, 215583885, 429404441,
    ];
    let state_before: [u32; 8] =
        [IV[0] ^ 0x01010020, IV[1], IV[2], IV[3], IV[4], IV[5], IV[6], IV[7]];
    let state_after: [u32; 8] = [
        3425822922, 1886818505, 958016992, 1751539680, 2591581574, 923412807, 4068093030,
        1030609454,
    ];

    let func = BlakeGate {};
    let (mut registry, _entry) = AirFnRegistry::new(&func);
    registry.run_air(
        &func,
        (),
        (
            [state_before.map(|f| const_u32_expr!(f)), state_after.map(|f| const_u32_expr!(f))],
            message.map(|f| const_expr!(f)),
        ),
    );

    let func = BlakeOutput {};
    let _ = registry.add_entry(&func);
    let (_, output) = registry.run_air(&func, (), state_after.map(|f| const_u32_expr!(f)));

    let expected_output = [
        const_u32_expr!(1278339275),
        const_u32_expr!(1886818505),
        const_u32_expr!(958016992),
        const_u32_expr!(1751539680),
        const_u32_expr!(444097927),
        const_u32_expr!(923412807),
        const_u32_expr!(1920609383),
        const_u32_expr!(1030609454),
    ];
    for (out, exp_out) in output.into_iter().zip(expected_output) {
        assert_eq!(out.calc(), exp_out.calc());
    }
}

/// Runs `U32Add` on `in0 + in1 = out` and returns the row.
fn run_u32_add(in0: u32, in1: u32, out: u32) -> String {
    let func = U32Add {};
    let (registry, _) = AirFnRegistry::new(&func);
    let (state, _) = registry.run_air(&func, (), [in0, in1, out].map(|w| const_u32_expr!(w)));
    state.to_string()
}

/// A SplitMix64-style mixer with a fixed `seed`, returning the high 32 bits of each output. Its
/// first multiplier differs from the published constant; the snapshots of the tests that use it
/// pin this stream.
fn split_mix(mut seed: u64) -> impl FnMut() -> u32 {
    move || {
        seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce5_e9b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 32) as u32
    }
}

/// The lookup column counts `(relation, n)` as the stats of a component report them.
fn lookup_cols(cols: &[(&str, usize)]) -> IndexMap<String, usize> {
    cols.iter().map(|(name, n)| (name.to_string(), *n)).collect()
}

/// The degree of every constraint of `air_body`, in order.
fn constraint_degrees(air_body: &AirBody) -> Vec<usize> {
    air_body
        .0
        .iter()
        .filter_map(|c| match c {
            AirBodyComponent::Constraint(expr, _) => Some(expr.deg_in_state().unwrap()),
            _ => None,
        })
        .collect()
}

#[test]
fn test_u32_add_random_pairs() {
    let mut next_u32 = split_mix(0x5348_4132_3536_d200);
    let rows: Vec<String> = (0..100)
        .map(|_| {
            let (a, b) = (next_u32(), next_u32());
            run_u32_add(a, b, a.wrapping_add(b))
        })
        .collect();

    expect![[r#"
        (40635, "input_in0_limb_0"),
        (33154, "input_in0_limb_1"),
        (53333, "input_in1_limb_0"),
        (21090, "input_in1_limb_1"),
        (28432, "input_out_limb_0"),
        (54245, "input_out_limb_1"),
        (1, "carry_lo_bit"),
        (0, "carry_hi_bit"),
    "#]]
    .assert_eq(&rows[0]);
}

#[test]
fn test_u32_add_carry_edge_cases() {
    expect![[r#"
        (65535, "input_in0_limb_0"),
        (0, "input_in0_limb_1"),
        (1, "input_in1_limb_0"),
        (0, "input_in1_limb_1"),
        (0, "input_out_limb_0"),
        (1, "input_out_limb_1"),
        (1, "carry_lo_bit"),
        (0, "carry_hi_bit"),
    "#]]
    .assert_eq(&run_u32_add(0xffff, 1, 0x1_0000));
    expect![[r#"
        (65535, "input_in0_limb_0"),
        (65535, "input_in0_limb_1"),
        (1, "input_in1_limb_0"),
        (0, "input_in1_limb_1"),
        (0, "input_out_limb_0"),
        (0, "input_out_limb_1"),
        (1, "carry_lo_bit"),
        (1, "carry_hi_bit"),
    "#]]
    .assert_eq(&run_u32_add(0xffff_ffff, 1, 0));
    expect![[r#"
        (65535, "input_in0_limb_0"),
        (65535, "input_in0_limb_1"),
        (65535, "input_in1_limb_0"),
        (65535, "input_in1_limb_1"),
        (65534, "input_out_limb_0"),
        (65535, "input_out_limb_1"),
        (1, "carry_lo_bit"),
        (1, "carry_hi_bit"),
    "#]]
    .assert_eq(&run_u32_add(0xffff_ffff, 0xffff_ffff, 0xffff_fffe));
}

#[test]
#[should_panic(expected = "Added incorrect constraint")]
fn test_u32_add_rejects_wrong_sum() {
    run_u32_add(0x1234_5678, 0x1111_1111, 0x2345_678a);
}

#[test]
#[should_panic(expected = "Added incorrect constraint")]
fn test_u32_add_rejects_dropped_low_carry() {
    run_u32_add(0xffff, 1, 0);
}

/// Pins the shape of the component: 6 wire limbs + 2 carry bits, 2 `Gate` uses, 1 `Gate`
/// yield and a `RangeCheck_16` use on each of the 6 limbs, constraints of
/// degree 2 (booleanity) at most.
#[test]
fn test_u32_add_shape() {
    let func = U32Add {};
    let (registry, entry) = AirFnRegistry::new(&func);

    let stats = registry.collect_stats();
    let stat = &stats[&func.name()];
    assert_eq!(stat.num_state_cols, 8);
    assert_eq!(stat.use_lookup_cols, lookup_cols(&[("Gate", 2), ("RangeCheck_16", 6)]));
    assert_eq!(stat.yield_lookup_cols, lookup_cols(&[("Gate", 1)]));
    assert_eq!(constraint_degrees(&entry.air_body).into_iter().max(), Some(2));
}

/// Pins the operands of the lookups of `U32Add`, in lookup order:
/// - the 6 `RangeCheck_16` uses are on the 6 wire limb columns, in order. Counting the lookups
///   alone would accept a gate that range-checks an input limb twice and skips an output limb,
///   whose equations then also accept the non-canonical output `(out_lo + 2^16, out_hi − 1)`;
/// - the 2 `Gate` uses bind `in0` and `in1` (low limb, high limb) to their address columns
///   `u32_add_in0_addr` and `u32_add_in1_addr`, with multiplicity 1;
/// - the `Gate` yield binds `out` to `u32_add_out_addr`, with the multiplicity column.
///
/// The run-mode tests cannot feed a non-canonical output: a `UInt32Expr` input holds a `u32` and
/// its limbs are derived from it, so every row they build has canonical limbs. Run mode does not
/// balance the lookups either, so a gate that pairs a word with the wrong address would also pass
/// them. The bindings are therefore asserted on the built AIR body.
#[test]
fn test_u32_add_lookup_operands() {
    let func = U32Add {};
    let (_, entry) = AirFnRegistry::new(&func);
    let state_names = entry.state.get_state_names();
    let checked_cols = range_checked_columns(&entry.air_body, &entry.state);

    let wire_limbs = [
        "input_in0_limb_0",
        "input_in0_limb_1",
        "input_in1_limb_0",
        "input_in1_limb_1",
        "input_out_limb_0",
        "input_out_limb_1",
    ];
    assert_eq!(checked_cols, state_names[..wire_limbs.len()]);
    for (col, limb) in checked_cols.iter().zip(wire_limbs) {
        assert!(col.starts_with(&format!("{limb}_")), "{col} is not the column of {limb}");
    }

    let gate_terms = lookup_terms(&entry.air_body, &entry.state, "Gate");
    let expected_gate_terms = [
        (UseOrYield::Use, "u32_add_in0_addr", "in0"),
        (UseOrYield::Use, "u32_add_in1_addr", "in1"),
        (UseOrYield::Yield, "u32_add_out_addr", "out"),
    ];
    assert_eq!(gate_terms.len(), expected_gate_terms.len());
    for (term, (use_or_yield, addr, word)) in gate_terms.iter().zip(expected_gate_terms) {
        assert_eq!(term.use_or_yield, use_or_yield, "the lookup of {word}");
        let [addr_col, lo_col, hi_col] = term.operands.as_slice() else {
            panic!("the lookup of {word} has operands {:?}", term.operands);
        };
        assert_eq!(*addr_col, addr, "the address of {word}");
        assert!(lo_col.starts_with(&format!("input_{word}_limb_0_")), "{lo_col} is not {word}.lo");
        assert!(hi_col.starts_with(&format!("input_{word}_limb_1_")), "{hi_col} is not {word}.hi");
        match use_or_yield {
            UseOrYield::Use => {
                assert!(term.multiplicity.is_const(), "the multiplicity of {word}");
                assert_eq!(term.multiplicity.to_string(), const_expr!(1).to_string());
            }
            UseOrYield::Yield => assert_eq!(
                term.multiplicity.external_states(),
                BTreeSet::from(["u32_add_multiplicity".to_string()]),
                "the multiplicity of {word}"
            ),
        }
    }
}

/// The names of the state columns that the `RangeCheck_16` lookups of `air_body` check, in lookup
/// order.
fn range_checked_columns(air_body: &AirBody, state: &State) -> Vec<String> {
    lookup_terms(air_body, state, "RangeCheck_16")
        .into_iter()
        .map(|term| {
            let [operand] = term.operands.as_slice() else {
                panic!("a RangeCheck_16 lookup has a single operand");
            };
            operand.clone()
        })
        .collect()
}

/// A lookup term of a built AIR body, with its operands named.
struct NamedLookupTerm {
    use_or_yield: UseOrYield,
    /// The operands after the relation id: a state column by its name, an external column by its
    /// id.
    operands: Vec<String>,
    multiplicity: FeltExpr,
}

/// The lookup terms of `air_body` in `relation_name`, in lookup order.
fn lookup_terms(air_body: &AirBody, state: &State, relation_name: &str) -> Vec<NamedLookupTerm> {
    let state_names = state.get_state_names();
    let state_felts: Vec<String> = state.get_felts().iter().map(|f| f.to_string()).collect();
    let operand_name = |operand: &FeltExpr| {
        if let Some(index) = state_felts.iter().position(|f| *f == operand.to_string()) {
            return state_names[index].clone();
        }
        let external = operand.external_states();
        let [column_id]: [String; 1] =
            Vec::from_iter(external).try_into().unwrap_or_else(|external| {
                panic!("{operand} is neither a state column nor one external column: {external:?}")
            });
        column_id
    };
    air_body
        .0
        .iter()
        .filter_map(|c| match c {
            AirBodyComponent::LookupTerm {
                relation_name: name,
                felts,
                use_or_yield,
                multiplicity,
            } if name == relation_name => {
                // The first felt is the relation id.
                Some(NamedLookupTerm {
                    use_or_yield: *use_or_yield,
                    operands: felts[1..].iter().map(operand_name).collect(),
                    multiplicity: multiplicity.clone(),
                })
            }
            _ => None,
        })
        .collect()
}

/// Native `σ0`, `σ1` (FIPS 180-4 §4.1.2), duplicated here because `airs` does not depend on
/// `circuits`.
fn native_small_sigma_0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}
fn native_small_sigma_1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}

/// Native message schedule (FIPS 180-4 §6.2.2 step 1): `W[t] = σ1(W[t−2]) + W[t−7] +
/// σ0(W[t−15]) + W[t−16]` for `16 ≤ t < 64`.
fn native_schedule(block: [u32; 16]) -> [u32; 64] {
    let mut w = [0; 64];
    w[..16].copy_from_slice(&block);
    for t in 16..64 {
        w[t] = native_small_sigma_1(w[t - 2])
            .wrapping_add(w[t - 7])
            .wrapping_add(native_small_sigma_0(w[t - 15]))
            .wrapping_add(w[t - 16]);
    }
    w
}

/// The `M` words that follow `window` in the schedule.
fn native_schedule_row(window: [u32; WINDOW_SIZE]) -> [u32; M] {
    native_schedule(window)[WINDOW_SIZE..WINDOW_SIZE + M].try_into().unwrap()
}

/// The padded one-block message "abc" (FIPS 180-4 example), as big-endian words.
fn abc_block() -> [u32; 16] {
    let mut block = [0u32; 16];
    block[0] = 0x6162_6380;
    block[15] = 0x18;
    block
}

/// Runs `Sha256Schedule` on `window ++ out` and returns the row.
fn run_sha256_schedule(window: [u32; WINDOW_SIZE], out: [u32; M]) -> String {
    let func = Sha256Schedule {};
    let (registry, _) = AirFnRegistry::new(&func);
    let input: [u32; WINDOW_SIZE + M] =
        std::array::from_fn(|j| if j < WINDOW_SIZE { window[j] } else { out[j - WINDOW_SIZE] });
    let (state, _) = registry.run_air(&func, (), input.map(|w| const_u32_expr!(w)));
    state.to_string()
}

/// The carries `c_lo + 4·c_hi` of the 8 new words of a row, as hex digits.
fn schedule_row_carries(row: &str) -> String {
    let carry_bits: Vec<u32> = row
        .lines()
        .filter(|line| line.contains("carry_"))
        .map(|line| line.trim().trim_start_matches('(').split(',').next().unwrap().parse().unwrap())
        .collect();
    assert_eq!(carry_bits.len(), M * 4);
    carry_bits.chunks(4).map(|c| format!("{:x}", c[0] + 2 * c[1] + 4 * (c[2] + 2 * c[3]))).collect()
}

/// The 6 schedule rows of the one-block message "abc" (FIPS 180-4 example, `W[16..64]`).
#[test]
fn test_sha256_schedule_abc() {
    let w = native_schedule(abc_block());
    // Spot-check the reference against words of the FIPS 180-4 message schedule of the "abc"
    // block.
    assert_eq!(w[16], 0x6162_6380);
    assert_eq!(w[17], 0x000f_0000);
    assert_eq!(w[31], 0xd3b7_973b);
    assert_eq!(w[47], 0x065c_43da);
    assert_eq!(w[63], 0x12b1_edeb);

    let rows: Vec<String> = (0..6)
        .map(|c| {
            let window: [u32; WINDOW_SIZE] = w[8 * c..8 * c + 16].try_into().unwrap();
            let out: [u32; M] = w[8 * c + 16..8 * c + 24].try_into().unwrap();
            assert_eq!(native_schedule_row(window), out);
            schedule_row_carries(&run_sha256_schedule(window, out))
        })
        .collect();
    expect![[r#"
        [
            "00000000",
            "00051155",
            "a455d69b",
            "9699995a",
            "966a9569",
            "59669a59",
        ]
    "#]]
    .assert_debug_eq(&rows);
}

#[test]
fn test_sha256_schedule_random_windows() {
    let mut next_u32 = split_mix(0x5348_4132_3536_d300);
    let rows: Vec<String> = (0..20)
        .map(|_| {
            let window: [u32; WINDOW_SIZE] = std::array::from_fn(|_| next_u32());
            let out = native_schedule_row(window);
            let carries = schedule_row_carries(&run_sha256_schedule(window, out));
            format!("{:08x} {carries}", out[M - 1])
        })
        .collect();
    expect![[r#"
        [
            "0baf7d48 666a55a9",
            "573e6a23 6569546a",
            "ad50d4e7 a65999a6",
            "9d8bbd04 2f9968a5",
            "e764ec1d 65359aa5",
            "f133f39c daaaaa51",
            "a663265d 5585e5da",
            "924f30a0 5959912a",
            "d9d48659 9a7555a6",
            "6928b6c0 651a5599",
            "cfbb240a 5595569a",
            "8a2859a0 969a5597",
            "40f18689 1a966a9d",
            "65163198 949964d6",
            "f31712f6 9a555aa6",
            "18b66e3b 99a99aae",
            "4d862439 56663476",
            "361f4d61 e165a97b",
            "10eafcd3 59665b9a",
            "b887de3a 65525a99",
        ]
    "#]]
    .assert_debug_eq(&rows);
}

#[test]
#[should_panic(expected = "Added incorrect constraint")]
fn test_sha256_schedule_rejects_wrong_output() {
    let window: [u32; WINDOW_SIZE] =
        std::array::from_fn(|j| 0x0101_0101 * u32::try_from(j).unwrap());
    let mut out = native_schedule_row(window);
    out[M - 1] ^= 1 << 20;
    run_sha256_schedule(window, out);
}

/// Like `test_sha256_schedule_rejects_wrong_output`, with the wrong bit in the low limb.
#[test]
#[should_panic(expected = "Added incorrect constraint")]
fn test_sha256_schedule_rejects_wrong_output_low_limb() {
    let window: [u32; WINDOW_SIZE] =
        std::array::from_fn(|j| 0x0101_0101 * u32::try_from(j).unwrap());
    let mut out = native_schedule_row(window);
    out[M - 1] ^= 1;
    run_sha256_schedule(window, out);
}

/// Pins the operands of the lookups of `Sha256Schedule`, in lookup order:
/// - the 12 `RangeCheck_16` uses are on the two limb columns of `window[0]` and `window[9..14)`.
///   These are the window words that are only added, not decomposed into bits, and the `< 2^16`
///   bound on their limbs keeps the carry equations exact over the integers;
/// - the 16 `Gate` uses bind `window[j]` (low limb, high limb) to its address column
///   `sha256_schedule_window_addr_j`, with multiplicity 1;
/// - the 8 `Gate` yields bind `out[i]` to `sha256_schedule_out_addr_i`, with the multiplicity
///   column.
///
/// Run-mode rows always have canonical limbs and run mode does not balance the lookups, so a gate
/// that checks one limb twice and skips another, or that pairs a word with the wrong address,
/// would pass every run-mode test; the bindings are therefore asserted on the built AIR body.
#[test]
fn test_sha256_schedule_lookup_operands() {
    let func = Sha256Schedule {};
    let (_, entry) = AirFnRegistry::new(&func);
    let checked_cols = range_checked_columns(&entry.air_body, &entry.state);

    let expected: Vec<String> = [0, 9, 10, 11, 12, 13]
        .into_iter()
        .flat_map(|j| (0..2).map(move |limb| format!("input_window_{j}_limb_{limb}_")))
        .collect();
    assert_eq!(checked_cols.len(), expected.len(), "{checked_cols:?}");
    for (i, (col, prefix)) in checked_cols.iter().zip(&expected).enumerate() {
        assert!(col.starts_with(prefix), "range check {i} is on {col}, expected {prefix}*");
    }

    let gate_terms = lookup_terms(&entry.air_body, &entry.state, "Gate");
    let expected_gate_terms = (0..WINDOW_SIZE)
        .map(|j| {
            (UseOrYield::Use, format!("sha256_schedule_window_addr_{j}"), format!("window_{j}"))
        })
        .chain((0..M).map(|i| {
            (UseOrYield::Yield, format!("sha256_schedule_out_addr_{i}"), format!("out_{i}"))
        }));
    assert_eq!(gate_terms.len(), WINDOW_SIZE + M);
    for (term, (use_or_yield, addr, word)) in gate_terms.iter().zip(expected_gate_terms) {
        assert_eq!(term.use_or_yield, use_or_yield, "the lookup of {word}");
        let [addr_col, lo_col, hi_col] = term.operands.as_slice() else {
            panic!("the lookup of {word} has operands {:?}", term.operands);
        };
        assert_eq!(*addr_col, addr, "the address of {word}");
        assert!(lo_col.starts_with(&format!("input_{word}_limb_0_")), "{lo_col} is not {word}.lo");
        assert!(hi_col.starts_with(&format!("input_{word}_limb_1_")), "{hi_col} is not {word}.hi");
        match use_or_yield {
            UseOrYield::Use => {
                assert!(term.multiplicity.is_const(), "the multiplicity of {word}");
                assert_eq!(term.multiplicity.to_string(), const_expr!(1).to_string());
            }
            UseOrYield::Yield => assert_eq!(
                term.multiplicity.external_states(),
                BTreeSet::from(["sha256_schedule_multiplicity".to_string()]),
                "the multiplicity of {word}"
            ),
        }
    }
}

/// Pins the shape of the component: 656 trace columns (48 wire limbs, 320 bits of the 10
/// decomposed window words, 8 × (32 bits + 4 carry bits)), 25 external columns, 72 interaction
/// columns (36 lookups: 16 `Gate` uses, 8 `Gate` yields, 12 `RangeCheck_16` uses on the limbs of
/// `window[0]`, `window[9..14)`), constraints of degree 3 at most.
#[test]
fn test_sha256_schedule_shape() {
    let func = Sha256Schedule {};
    let (registry, entry) = AirFnRegistry::new(&func);

    let stats = registry.collect_stats();
    let stat = &stats[&func.name()];
    assert_eq!(stat.num_state_cols, 656);
    assert_eq!(stat.total_num_trace_cols - stat.num_state_cols, 72);
    assert_eq!(stat.use_lookup_cols, lookup_cols(&[("RangeCheck_16", 12), ("Gate", 16)]));
    assert_eq!(stat.yield_lookup_cols, lookup_cols(&[("Gate", 8)]));
    assert_eq!(registry.compile()[&func.name()].external_states.len(), 25);
    assert_eq!(constraint_degrees(&entry.air_body).into_iter().max(), Some(3));
}
