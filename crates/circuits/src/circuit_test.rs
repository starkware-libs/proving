use itertools::chain;
use stwo::core::fields::qm31::QM31;

use crate::circuit::{
    Add, Circuit, Eq, Gate, Mul, Output, Permutation, Sha256Rounds, Sha256Schedule, Sub, U32Add,
};
use crate::ivalue::qm31_from_u32s;
use crate::sha256::{sha256_rounds_u32, sha256_schedule_u32};

#[test]
fn circuit_add() {
    let mut c = Circuit { n_vars: 3, ..Circuit::default() };
    c.add.push(Add { in0: 0, in1: 1, out: 2 });
    c.check(&[1.into(), 2.into(), 3.into()]).unwrap();
    assert_eq!(
        c.check(&[1.into(), 2.into(), 4.into()]).unwrap_err(),
        "(3 + 0i) + (0 + 0i)u != (4 + 0i) + (0 + 0i)u"
    );
    assert_eq!(c.compute_multiplicities(), (vec![1, 1, 0], vec![0, 0, 1]));
}

#[test]
fn circuit_sub() {
    let mut c = Circuit::default();
    c.sub.push(Sub { in0: 0, in1: 1, out: 3 });
    c.check(&[10.into(), 7.into(), 0.into(), 3.into()]).unwrap();
    assert_eq!(
        c.check(&[10.into(), 7.into(), 0.into(), 4.into()]).unwrap_err(),
        "(3 + 0i) + (0 + 0i)u != (4 + 0i) + (0 + 0i)u"
    );
}

#[test]
fn circuit_mul() {
    let mut c = Circuit::default();
    c.mul.push(Mul { in0: 1, in1: 1, out: 2 });
    c.check(&[1.into(), 4.into(), 16.into()]).unwrap();
    assert_eq!(
        c.check(&[1.into(), 5.into(), 16.into()]).unwrap_err(),
        "(25 + 0i) + (0 + 0i)u != (16 + 0i) + (0 + 0i)u"
    );
}

#[test]
fn circuit_eq() {
    let mut c = Circuit { n_vars: 3, ..Circuit::default() };
    c.eq.push(Eq { in0: 1, in1: 2 });
    c.check(&[1.into(), 2.into(), 2.into()]).unwrap();
    assert_eq!(
        c.check(&[1.into(), 1.into(), 2.into()]).unwrap_err(),
        "(1 + 0i) + (0 + 0i)u != (2 + 0i) + (0 + 0i)u"
    );
    assert_eq!(c.compute_multiplicities(), (vec![0, 1, 1], vec![0, 0, 0]));
}

#[test]
fn circuit_permutation() {
    let mut c = Circuit { n_vars: 6, ..Circuit::default() };
    c.permutation.push(Permutation { inputs: vec![0, 1, 2], outputs: vec![3, 4, 5] });
    c.check(&[1.into(), 2.into(), 2.into(), 2.into(), 1.into(), 2.into()]).unwrap();
    assert_eq!(
        c.check(&[1.into(), 2.into(), 2.into(), 2.into(), 2.into(), 2.into()]).unwrap_err(),
        "Permutation is not valid"
    );
}

#[test]
fn circuit_output() {
    let mut c = Circuit { n_vars: 3, ..Circuit::default() };
    c.output.push(Output { in0: 1 });
    c.check(&[1.into(), 2.into(), 2.into()]).unwrap();
    assert_eq!(c.compute_multiplicities(), (vec![0, 1, 0], vec![0, 0, 0]));
}

#[test]
fn u32_add_gate() {
    let gate = U32Add { in0: 0, in1: 1, out: 2 };
    assert_eq!(gate.uses(), vec![0, 1]);
    assert_eq!(gate.yields(), vec![2]);

    for (a, b) in [(1, 2), (0x1234_5678, 0x9abc_def0), (0xffff_ffff, 2), (0xffff, 1)] {
        let values = u32_wires(&[a, b, a.wrapping_add(b)]);
        gate.check(&values).unwrap();

        // Tampered output.
        let tampered = u32_wires(&[a, b, a.wrapping_add(b) ^ 1]);
        let err = gate.check(&tampered).unwrap_err();
        assert!(err.contains("U32Add: out[0]"), "{err}");

        for var in 0..3 {
            assert_rejects_non_canonical_wire(&gate, &values, var);
        }
    }

    // `lo = 2^16` in an input, with the output computed from its integer value.
    let values = vec![
        qm31_from_u32s(1 << 16, 0, 0, 0),
        qm31_from_u32s(0, 0, 0, 0),
        qm31_from_u32s(0, 1, 0, 0),
    ];
    let err = gate.check(&values).unwrap_err();
    assert!(err.contains("U32Add: in0 is not of the form"), "{err}");
    // `lo = 2^16` in the output.
    let values = vec![
        qm31_from_u32s(0, 1, 0, 0),
        qm31_from_u32s(0, 0, 0, 0),
        qm31_from_u32s(1 << 16, 0, 0, 0),
    ];
    let err = gate.check(&values).unwrap_err();
    assert!(err.contains("U32Add: out[0] is not of the form"), "{err}");
}

#[test]
fn sha256_schedule_gate() {
    let gate =
        Sha256Schedule { window: std::array::from_fn(|i| i), out: std::array::from_fn(|i| 16 + i) };
    assert_eq!(gate.uses().len(), 16);
    assert_eq!(gate.yields().len(), 8);
    assert_eq!(gate.uses(), (0..16).collect::<Vec<_>>());
    assert_eq!(gate.yields(), (16..24).collect::<Vec<_>>());

    for seed in 0..8 {
        let window = pseudo_random_words::<16>(seed);
        let out = sha256_schedule_u32(window);
        let values = u32_wires(&[window.as_slice(), out.as_slice()].concat());
        gate.check(&values).unwrap();

        // Tampered output word.
        for i in 0..8 {
            let mut tampered = values.clone();
            tampered[16 + i] = u32_wires(&[out[i].wrapping_add(1)])[0];
            let err = gate.check(&tampered).unwrap_err();
            assert!(err.contains(&format!("Sha256Schedule: out[{i}]")), "{err}");
        }

        for var in [0, 9, 15, 16, 23] {
            assert_rejects_non_canonical_wire(&gate, &values, var);
        }
    }
}

#[test]
fn sha256_rounds_gate() {
    let gate = |group| Sha256Rounds {
        state_in: std::array::from_fn(|i| i),
        w: std::array::from_fn(|i| 8 + i),
        group,
        state_out: std::array::from_fn(|i| 12 + i),
    };
    assert_eq!(gate(0).uses().len(), 12);
    assert_eq!(gate(0).yields().len(), 8);
    assert_eq!(gate(0).uses(), (0..12).collect::<Vec<_>>());
    assert_eq!(gate(0).yields(), (12..20).collect::<Vec<_>>());

    for group in 0..16 {
        let gate = gate(group);
        let state = pseudo_random_words::<8>(group as u32);
        let w = pseudo_random_words::<4>(100 + group as u32);
        let out = sha256_rounds_u32(state, w, group);
        let values = u32_wires(&[state.as_slice(), w.as_slice(), out.as_slice()].concat());
        gate.check(&values).unwrap();

        // The round constants depend on `group`: the same values fail for another group.
        gate_with_group_rejects(&gate, (group + 1) % 16, &values);

        // Tampered output word.
        for i in 0..8 {
            let mut tampered = values.clone();
            tampered[12 + i] = u32_wires(&[out[i] ^ (1 << 31)])[0];
            let err = gate.check(&tampered).unwrap_err();
            assert!(err.contains(&format!("Sha256Rounds: state_out[{i}]")), "{err}");
        }

        for var in [0, 3, 7, 8, 11, 12, 19] {
            assert_rejects_non_canonical_wire(&gate, &values, var);
        }
    }
}

#[test]
fn sha256_rounds_gate_group_out_of_range() {
    let gate = Sha256Rounds {
        state_in: std::array::from_fn(|i| i),
        w: std::array::from_fn(|i| 8 + i),
        group: 16,
        state_out: std::array::from_fn(|i| 12 + i),
    };
    assert_eq!(
        gate.check(&u32_wires(&[0; 20])).unwrap_err(),
        "Sha256Rounds: group must be < 16, got 16"
    );
}

#[test]
fn circuit_sha256_gates() {
    // `in0`, `in1` -> `sum`; window (16 words, the first two being `in0` and `sum`) -> 8 schedule
    // words; state (8 words) + 4 of the schedule words -> 8 state words.
    let mut c = Circuit { n_vars: 2 + 1 + 14 + 8 + 8 + 8, ..Circuit::default() };
    let (in0, in1, sum) = (0, 1, 2);
    let window: [usize; 16] = std::array::from_fn(|i| match i {
        0 => in0,
        1 => sum,
        _ => 3 + i - 2,
    });
    let schedule_out: [usize; 8] = std::array::from_fn(|i| 17 + i);
    let state_in: [usize; 8] = std::array::from_fn(|i| 25 + i);
    let state_out: [usize; 8] = std::array::from_fn(|i| 33 + i);
    let w: [usize; 4] = std::array::from_fn(|i| schedule_out[i]);
    c.u32_add.push(U32Add { in0, in1, out: sum });
    c.sha256_schedule.push(Sha256Schedule { window, out: schedule_out });
    c.sha256_rounds.push(Sha256Rounds { state_in, w, group: 5, state_out });
    assert_eq!(c.all_gates().count(), 3);

    let mut words = vec![0u32; c.n_vars];
    let inputs = pseudo_random_words::<{ 2 + 14 + 8 }>(7);
    words[in0] = inputs[0];
    words[in1] = inputs[1];
    words[sum] = words[in0].wrapping_add(words[in1]);
    words[3..17].copy_from_slice(&inputs[2..16]);
    words[25..33].copy_from_slice(&inputs[16..24]);
    let out = sha256_schedule_u32(window.map(|v| words[v]));
    for (&var, word) in schedule_out.iter().zip(out) {
        words[var] = word;
    }
    let out = sha256_rounds_u32(state_in.map(|v| words[v]), w.map(|v| words[v]), 5);
    for (&var, word) in state_out.iter().zip(out) {
        words[var] = word;
    }
    let values = u32_wires(&words);
    c.check(&values).unwrap();

    let (n_uses, n_yields) = c.compute_multiplicities();
    let mut expected_uses = vec![0; c.n_vars];
    for var in chain!([in0, in1], window, state_in, w) {
        expected_uses[var] += 1;
    }
    let mut expected_yields = vec![0; c.n_vars];
    for var in chain!([sum], schedule_out, state_out) {
        expected_yields[var] += 1;
    }
    assert_eq!(n_uses, expected_uses);
    assert_eq!(n_yields, expected_yields);

    let mut tampered = values;
    tampered[state_out[7]] += QM31::from(1);
    let err = c.check(&tampered).unwrap_err();
    assert!(err.contains("Sha256Rounds: state_out[7]"), "{err}");
}

/// Encodes `words` as u32 wires `(lo16, hi16, 0, 0)`.
fn u32_wires(words: &[u32]) -> Vec<QM31> {
    words.iter().map(|&w| qm31_from_u32s(w & 0xffff, w >> 16, 0, 0)).collect()
}

/// Deterministic pseudo-random words (xorshift32), seeded by `seed`.
fn pseudo_random_words<const N: usize>(seed: u32) -> [u32; N] {
    let mut x = seed.wrapping_mul(0x9e37_79b9) | 1;
    std::array::from_fn(|_| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x
    })
}

/// Asserts that `gate` rejects `values` once the wire `var` is replaced by each of the
/// non-canonical encodings below:
/// - the same integer with a `lo` limb of `2^16` or more (`(lo + 2^16, hi - 1, 0, 0)`), or `lo =
///   2^16` itself when `hi = 0`;
/// - a `hi` limb of `2^16`;
/// - a non-zero third or fourth coordinate.
fn assert_rejects_non_canonical_wire(gate: &dyn Gate, values: &[QM31], var: usize) {
    let [lo, hi, _, _] = values[var].to_m31_array().map(|m| m.0);
    let non_canonical_lo = if hi > 0 {
        qm31_from_u32s(lo + (1 << 16), hi - 1, 0, 0)
    } else {
        qm31_from_u32s(1 << 16, 0, 0, 0)
    };
    for bad in [
        non_canonical_lo,
        qm31_from_u32s(lo, 1 << 16, 0, 0),
        qm31_from_u32s(lo, hi, 1, 0),
        qm31_from_u32s(lo, hi, 0, 1),
    ] {
        let mut values = values.to_vec();
        values[var] = bad;
        let err = gate.check(&values).unwrap_err();
        assert!(err.contains("is not of the form (u16, u16, 0, 0)"), "{err}");
    }
}

fn gate_with_group_rejects(gate: &Sha256Rounds, group: usize, values: &[QM31]) {
    let other = Sha256Rounds { group, ..*gate };
    assert!(other.check(values).is_err());
}
