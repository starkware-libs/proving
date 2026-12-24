use air_infra::core::air_body::{AirBody, AirBodyComponent};
use air_infra::core::air_fn::AirFn;
use air_infra::core::air_fn_registry::AirFnRegistry;
use air_infra::core::expressions::felt_expr::FeltExpr;
use air_infra::core::expressions::uint32_expr::UInt32Expr;
use air_infra::core::variables::{AirVarImplInfo, AsProverType};
use air_infra::{const_expr, const_u32_expr};
use expect_test::expect;
use indexmap::IndexMap;
use stwo_cairo_common::prover_types::cpu::QM31;

use super::blake::blake_gate::*;
use super::blake::blake_output::*;
use super::blake::create_blake_round_input::IV;
use super::qm_31_ops::*;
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

/// Pins the operands of the `RangeCheck_16` lookups of `U32Add`: one on each of the 6 wire limb
/// columns, in order. Counting the lookups alone would accept a gate that range-checks an input
/// limb twice and skips an output limb, whose equations then also accept the non-canonical output
/// `(out_lo + 2^16, out_hi − 1)`.
///
/// The run-mode tests cannot feed that output: a `UInt32Expr` input holds a `u32` and its limbs
/// are derived from it, so every row they build has canonical limbs. The bindings are therefore
/// asserted on the built AIR body.
#[test]
fn test_u32_add_range_checks_every_limb() {
    let func = U32Add {};
    let (_, entry) = AirFnRegistry::new(&func);
    let state_names = entry.state.get_state_names();
    let state_felts: Vec<String> = entry.state.get_felts().iter().map(|f| f.to_string()).collect();

    let checked_cols: Vec<&str> = entry
        .air_body
        .0
        .iter()
        .filter_map(|c| match c {
            AirBodyComponent::LookupTerm { relation_name, felts, .. }
                if relation_name == "RangeCheck_16" =>
            {
                // The first felt is the relation id.
                let [_, operand] = felts.as_slice() else {
                    panic!("a RangeCheck_16 lookup has a single operand");
                };
                let index = state_felts
                    .iter()
                    .position(|f| *f == operand.to_string())
                    .expect("range-checked operand is a state column");
                Some(state_names[index].as_str())
            }
            _ => None,
        })
        .collect();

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
}
