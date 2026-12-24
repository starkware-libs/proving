use air_common::{TraceType, UseOrYield};
use air_infra::core::air_body::AirBodyComponent;
use air_infra::core::air_fn::{AirBuilder, AirFn};
use air_infra::core::air_fn_registry::AirFnRegistry;
use air_infra::core::expressions::felt_expr::FeltExpr;
use air_infra::core::expressions::uint32_expr::UInt32Expr;
use air_infra::core::variables::{AirVar, AirVarImplInfo, AsProverType};
use air_infra::{const_expr, const_u32_expr};
use serde::Serialize;

use super::bits::*;

#[test]
fn test_decompose_u32() {
    let air_fn = DecomposeTest {};
    let (registry, _) = AirFnRegistry::new(&air_fn);
    let mut rng = Rng::new();
    for x in random_words(&mut rng) {
        let (_, bits) = registry.run_air(&air_fn, (), const_u32_expr!(x));
        assert_eq!(bits_value(&bits), x);
    }
}

#[test]
fn test_bit_ops_on_all_inputs() {
    let cases: [(BitOp, NativeFn3); 4] = [
        (BitOp::Xor2, |a, b, _| a ^ b),
        (BitOp::Xor3, |a, b, c| a ^ b ^ c),
        (BitOp::Ch, |a, b, c| native_ch(a, b, c) & 1),
        (BitOp::Maj, native_maj),
    ];
    for (op, native) in cases {
        let air_fn = BitOpTest { op };
        let (registry, _) = AirFnRegistry::new(&air_fn);
        for triple in 0..8u32 {
            let [a, b, c] = [triple & 1, (triple >> 1) & 1, triple >> 2];
            let expected = native(a, b, c);
            registry.run_air(
                &air_fn,
                (),
                [const_expr!(a), const_expr!(b), const_expr!(c), const_expr!(expected)],
            );
        }
    }
}

#[test]
#[should_panic(expected = "Added incorrect constraint")]
fn test_xor3_rejects_wrong_value() {
    let air_fn = BitOpTest { op: BitOp::Xor3 };
    let (registry, _) = AirFnRegistry::new(&air_fn);
    registry.run_air(&air_fn, (), [const_expr!(1), const_expr!(1), const_expr!(1), const_expr!(0)]);
}

#[test]
fn test_sigmas() {
    let cases: [(SigmaOp, NativeFn1); 4] = [
        (SigmaOp::BigSigma0, native_big_sigma_0),
        (SigmaOp::BigSigma1, native_big_sigma_1),
        (SigmaOp::SmallSigma0, native_small_sigma_0),
        (SigmaOp::SmallSigma1, native_small_sigma_1),
    ];
    for (op, native) in cases {
        let air_fn = SigmaTest { op };
        let (registry, _) = AirFnRegistry::new(&air_fn);
        let mut rng = Rng::new();
        for x in random_words(&mut rng) {
            registry.run_air(&air_fn, (), [const_u32_expr!(x), const_u32_expr!(native(x))]);
        }
    }
}

#[test]
#[should_panic(expected = "Added incorrect constraint")]
fn test_small_sigma_0_rejects_rotation_instead_of_shift() {
    // σ0 with ROTR3 in place of SHR3 differs on 0x7 (bits 0..3 rotate into bits 29..31).
    let x = 0x7u32;
    let air_fn = SigmaTest { op: SigmaOp::SmallSigma0 };
    let (registry, _) = AirFnRegistry::new(&air_fn);
    let wrong = x.rotate_right(7) ^ x.rotate_right(18) ^ x.rotate_right(3);
    registry.run_air(&air_fn, (), [const_u32_expr!(x), const_u32_expr!(wrong)]);
}

#[test]
fn test_ch_maj_words() {
    for (is_maj, native) in [(false, native_ch as NativeFn3), (true, native_maj)] {
        let air_fn = ChMajTest { maj: is_maj };
        let (registry, _) = AirFnRegistry::new(&air_fn);
        let mut rng = Rng::new();
        for _ in 0..N_RANDOM_CASES {
            let [a, b, c] = std::array::from_fn(|_| rng.next_u32());
            registry.run_air(&air_fn, (), [a, b, c, native(a, b, c)].map(|w| const_u32_expr!(w)));
        }
    }
}

#[test]
fn test_add_mod_2_32_deduced() {
    let mut rng = Rng::new();
    for n_terms in [2, 3, 4, 5, 6, 7] {
        let n_bits = n_carry_bits(n_terms);
        let air_fn = AddDeducedTest { n_terms, n_lo_carry_bits: n_bits, n_hi_carry_bits: n_bits };
        // Maximal carries, then random terms.
        let max_terms = vec![u32::MAX; n_terms];
        assert_eq!(run_add_deduced(&air_fn, &max_terms), wrapping_sum(&max_terms));
        for _ in 0..N_RANDOM_CASES {
            let terms: Vec<u32> = (0..n_terms).map(|_| rng.next_u32()).collect();
            assert_eq!(run_add_deduced(&air_fn, &terms), wrapping_sum(&terms));
        }
    }
}

#[test]
fn test_add_mod_2_32_deduced_bit_terms() {
    let air_fn = AddBitTermsTest {};
    let (registry, _) = AirFnRegistry::new(&air_fn);
    let mut rng = Rng::new();
    let cases = (0..N_RANDOM_CASES)
        .map(|_| std::array::from_fn(|_| rng.next_u32()))
        .chain([[u32::MAX; 4], [0; 4]]);
    for [e, f, g, h] in cases {
        let (_, out) = registry.run_air(&air_fn, (), [e, f, g, h].map(|w| const_u32_expr!(w)));
        let expected =
            wrapping_sum(&[h, native_big_sigma_1(e), native_ch(e, f, g), native_maj(e, f, g)]);
        assert_eq!(bits_value(&out), expected);
    }
}

#[test]
#[should_panic(expected = "carry bits cannot hold the carries of 4 terms")]
fn test_add_mod_2_32_deduced_rejects_too_few_carry_bits() {
    AirFnRegistry::new(&AddDeducedTest { n_terms: 4, n_lo_carry_bits: 1, n_hi_carry_bits: 2 });
}

#[test]
#[should_panic(expected = "unsupported number of terms 8")]
fn test_verify_add_mod_2_32_rejects_too_many_terms() {
    #[derive(Clone, Debug, Serialize)]
    struct EightTerms {}
    impl AirFn for EightTerms {
        type ExtIn = ();
        type In = [UInt32Expr; 9];
        type Out = ();
        fn call(&self, ab: &mut AirBuilder, _: (), words: Self::In) -> Self::Out {
            let terms: Vec<U32Limbs> = words[..8].iter().map(U32Limbs::from).collect();
            verify_add_mod_2_32(ab, &terms, &words[8]);
        }
        fn trace_type(&self) -> TraceType {
            TraceType::Gate
        }
    }
    AirFnRegistry::new(&EightTerms {});
}

#[test]
#[should_panic(expected = "unsupported number of terms 1")]
fn test_verify_add_mod_2_32_rejects_one_term() {
    AirFnRegistry::new(&FewTerms { n_terms: 1 });
}

#[test]
#[should_panic(expected = "unsupported number of terms 0")]
fn test_verify_add_mod_2_32_rejects_no_terms() {
    AirFnRegistry::new(&FewTerms { n_terms: 0 });
}

#[test]
fn test_verify_add_mod_2_32() {
    let mut rng = Rng::new();
    for (a, b) in [(0xffff, 1), (0xffff_ffff, 1), (0xffff_ffff, 0xffff_ffff), (0, 0)] {
        run_verify_add(2, &[a, b], a.wrapping_add(b));
    }
    for n_terms in [2, 3, 7] {
        for _ in 0..N_RANDOM_CASES {
            let terms: Vec<u32> = (0..n_terms).map(|_| rng.next_u32()).collect();
            run_verify_add(n_terms, &terms, wrapping_sum(&terms));
        }
    }
}

#[test]
#[should_panic(expected = "Added incorrect constraint")]
fn test_verify_add_mod_2_32_rejects_wrong_sum() {
    run_verify_add(2, &[0xffff, 1], 0x1_0001);
}

#[test]
#[should_panic(expected = "Added incorrect constraint")]
fn test_verify_add_mod_2_32_rejects_dropped_low_carry() {
    // 0xffff + 1 without propagating the low carry into the high half.
    run_verify_add(2, &[0xffff, 1], 0);
}

#[test]
fn test_constraint_degrees() {
    let degrees = [
        ("decompose", max_constraint_degree(&DecomposeTest {})),
        ("xor2", max_constraint_degree(&BitOpTest { op: BitOp::Xor2 })),
        ("xor3", max_constraint_degree(&BitOpTest { op: BitOp::Xor3 })),
        ("ch", max_constraint_degree(&BitOpTest { op: BitOp::Ch })),
        ("maj", max_constraint_degree(&BitOpTest { op: BitOp::Maj })),
        ("big_sigma_0", max_constraint_degree(&SigmaTest { op: SigmaOp::BigSigma0 })),
        ("small_sigma_1", max_constraint_degree(&SigmaTest { op: SigmaOp::SmallSigma1 })),
        ("ch_word", max_constraint_degree(&ChMajTest { maj: false })),
        ("maj_word", max_constraint_degree(&ChMajTest { maj: true })),
        (
            "add_deduced",
            max_constraint_degree(&AddDeducedTest {
                n_terms: 7,
                n_lo_carry_bits: 3,
                n_hi_carry_bits: 3,
            }),
        ),
        ("add_bit_terms", max_constraint_degree(&AddBitTermsTest {})),
        ("verify_add", max_constraint_degree(&VerifyAddTest { n_terms: 2 })),
    ];
    // Booleanity is degree 2; xor3, Maj and the Σ/σ and additions of them reach the bound 3.
    let expected = [2, 2, 3, 2, 3, 3, 3, 2, 3, 2, 3, 2];
    for ((name, degree), expected) in degrees.into_iter().zip(expected) {
        assert_eq!(degree, expected, "{name}");
    }
}

// Native SHA-256 reference functions (FIPS 180-4 §4.1.2).

fn native_big_sigma_0(x: u32) -> u32 {
    x.rotate_right(2) ^ x.rotate_right(13) ^ x.rotate_right(22)
}

fn native_big_sigma_1(x: u32) -> u32 {
    x.rotate_right(6) ^ x.rotate_right(11) ^ x.rotate_right(25)
}

fn native_small_sigma_0(x: u32) -> u32 {
    x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3)
}

fn native_small_sigma_1(x: u32) -> u32 {
    x.rotate_right(17) ^ x.rotate_right(19) ^ (x >> 10)
}

fn native_ch(e: u32, f: u32, g: u32) -> u32 {
    (e & f) ^ (!e & g)
}

fn native_maj(a: u32, b: u32, c: u32) -> u32 {
    (a & b) ^ (a & c) ^ (b & c)
}

fn wrapping_sum(terms: &[u32]) -> u32 {
    terms.iter().fold(0u32, |acc, t| acc.wrapping_add(*t))
}

/// SplitMix64 with a fixed seed, so the random cases are reproducible without a dependency.
struct Rng(u64);

impl Rng {
    fn new() -> Self {
        Self(0x5348_4132_3536_d100)
    }

    fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 32) as u32
    }
}

type NativeFn1 = fn(u32) -> u32;
type NativeFn3 = fn(u32, u32, u32) -> u32;

const N_RANDOM_CASES: usize = 100;
const EDGE_WORDS: [u32; 4] = [0, u32::MAX, 0x8000_8000, 0x0000_ffff];

fn random_words(rng: &mut Rng) -> impl Iterator<Item = u32> + '_ {
    EDGE_WORDS.into_iter().chain((0..N_RANDOM_CASES).map(|_| rng.next_u32()))
}

fn felt_value(felt: &FeltExpr) -> u32 {
    felt.value().expect("value is known in run mode").0
}

/// Constrains a word given by bit expressions to equal `expected` (degree of the bits).
fn constrain_word_eq(ab: &mut AirBuilder, bits: &[FeltExpr; 32], expected: &UInt32Expr) {
    let limbs = U32Limbs::from_bits(bits);
    constrain_limbs_eq(
        ab,
        expected,
        limbs,
        ["low limb equals expected", "high limb equals expected"],
    );
}

/// Uses the input felts on the `Gate` relation, as the real gates do, so that the test air-fns
/// pass the constraint-connectedness check of `AirFnRegistry::new`.
fn use_inputs(ab: &mut AirBuilder, relation_name: Option<String>, felts: Vec<FeltExpr>) {
    let relation_name = relation_name.expect("Relation name not set");
    ab.add_lookup_term(&relation_name, felts, UseOrYield::Use, const_expr!(1));
}

fn word_felts<'a>(words: impl IntoIterator<Item = &'a UInt32Expr>) -> Vec<FeltExpr> {
    words.into_iter().flat_map(|w| [w.low().as_felt(), w.high().as_felt()]).collect()
}

/// The maximum degree of the constraints of a test air-fn, built on symbolic inputs.
fn max_constraint_degree<I: AirVar, O: AirVar>(
    air_fn: &dyn AirFn<ExtIn = (), In = I, Out = O>,
) -> usize {
    let (_, entry) = AirFnRegistry::new(air_fn);
    entry
        .air_body
        .0
        .iter()
        .filter_map(|c| match c {
            AirBodyComponent::Constraint(expr, _) => Some(expr.deg_in_state().unwrap()),
            _ => None,
        })
        .max()
        .unwrap()
}

/// Decomposes the input word and returns its bits.
#[derive(Clone, Debug, Serialize)]
struct DecomposeTest {}

impl AirFn for DecomposeTest {
    type ExtIn = ();
    type In = UInt32Expr;
    type Out = [FeltExpr; 32];

    fn call(&self, ab: &mut AirBuilder, _: (), word: Self::In) -> Self::Out {
        use_inputs(ab, self.relation_name(), word_felts([&word]));
        decompose_u32(ab, &word)
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
enum BitOp {
    Xor2,
    Xor3,
    Ch,
    Maj,
}

/// Constrains `op(a, b, c) = expected` on bit inputs.
#[derive(Clone, Debug, Serialize)]
struct BitOpTest {
    op: BitOp,
}

impl AirFn for BitOpTest {
    type ExtIn = ();
    type In = [FeltExpr; 4];
    type Out = ();

    fn call(&self, ab: &mut AirBuilder, _: (), [a, b, c, expected]: Self::In) -> Self::Out {
        use_inputs(
            ab,
            self.relation_name(),
            vec![a.clone(), b.clone(), c.clone(), expected.clone()],
        );
        let res = match self.op {
            BitOp::Xor2 => xor2(&a, &b),
            BitOp::Xor3 => xor3(&a, &b, &c),
            BitOp::Ch => ch(&a, &b, &c),
            BitOp::Maj => maj(&a, &b, &c),
        };
        ab.constrain(res - expected, "bit op equals expected");
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
enum SigmaOp {
    BigSigma0,
    BigSigma1,
    SmallSigma0,
    SmallSigma1,
}

/// Decomposes `x` and constrains `op(x) = expected`.
#[derive(Clone, Debug, Serialize)]
struct SigmaTest {
    op: SigmaOp,
}

impl AirFn for SigmaTest {
    type ExtIn = ();
    type In = [UInt32Expr; 2];
    type Out = ();

    fn call(&self, ab: &mut AirBuilder, _: (), [x, expected]: Self::In) -> Self::Out {
        use_inputs(ab, self.relation_name(), word_felts([&x, &expected]));
        let bits = decompose_u32(ab, &x);
        let res = match self.op {
            SigmaOp::BigSigma0 => big_sigma_0(&bits),
            SigmaOp::BigSigma1 => big_sigma_1(&bits),
            SigmaOp::SmallSigma0 => small_sigma_0(&bits),
            SigmaOp::SmallSigma1 => small_sigma_1(&bits),
        };
        constrain_word_eq(ab, &res, &expected);
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

/// Decomposes `a, b, c` and constrains `Maj(a, b, c) = expected` (`maj`) or
/// `Ch(a, b, c) = expected` (`!maj`) bitwise.
#[derive(Clone, Debug, Serialize)]
struct ChMajTest {
    maj: bool,
}

impl AirFn for ChMajTest {
    type ExtIn = ();
    type In = [UInt32Expr; 4];
    type Out = ();

    fn call(&self, ab: &mut AirBuilder, _: (), [a, b, c, expected]: Self::In) -> Self::Out {
        use_inputs(ab, self.relation_name(), word_felts([&a, &b, &c, &expected]));
        let [a, b, c] = [a, b, c].map(|w| decompose_u32(ab, &w));
        let res = std::array::from_fn(|i| {
            if self.maj { maj(&a[i], &b[i], &c[i]) } else { ch(&a[i], &b[i], &c[i]) }
        });
        constrain_word_eq(ab, &res, &expected);
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

const MAX_TEST_TERMS: usize = 7;

/// Returns `Σ words[..n_terms] mod 2^32` as deduced bits.
#[derive(Clone, Debug, Serialize)]
struct AddDeducedTest {
    n_terms: usize,
    n_lo_carry_bits: usize,
    n_hi_carry_bits: usize,
}

impl AirFn for AddDeducedTest {
    type ExtIn = ();
    type In = [UInt32Expr; MAX_TEST_TERMS];
    type Out = [FeltExpr; 32];

    fn call(&self, ab: &mut AirBuilder, _: (), words: Self::In) -> Self::Out {
        use_inputs(ab, self.relation_name(), word_felts(&words));
        let terms: Vec<U32Limbs> = words[..self.n_terms].iter().map(U32Limbs::from).collect();
        add_mod_2_32_deduced(ab, &terms, self.n_lo_carry_bits, self.n_hi_carry_bits)
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

/// The shape of the rounds-row additions, with degree-3 bit-expression terms: returns
/// `h + Σ1(e) + Ch(e, f, g) + Maj(e, f, g) mod 2^32` as deduced bits.
#[derive(Clone, Debug, Serialize)]
struct AddBitTermsTest {}

impl AirFn for AddBitTermsTest {
    type ExtIn = ();
    type In = [UInt32Expr; 4];
    type Out = [FeltExpr; 32];

    fn call(&self, ab: &mut AirBuilder, _: (), [e, f, g, h]: Self::In) -> Self::Out {
        use_inputs(ab, self.relation_name(), word_felts([&e, &f, &g, &h]));
        let [e, f, g] = [e, f, g].map(|w| decompose_u32(ab, &w));
        let ch_bits = std::array::from_fn(|i| ch(&e[i], &f[i], &g[i]));
        let maj_bits = std::array::from_fn(|i| maj(&e[i], &f[i], &g[i]));
        let terms = [
            U32Limbs::from(&h),
            U32Limbs::from_bits(&big_sigma_1(&e)),
            U32Limbs::from_bits(&ch_bits),
            U32Limbs::from_bits(&maj_bits),
        ];
        add_mod_2_32_deduced(ab, &terms, 2, 2)
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

/// Verifies `words[MAX_TEST_TERMS] = Σ words[..n_terms] mod 2^32`.
#[derive(Clone, Debug, Serialize)]
struct VerifyAddTest {
    n_terms: usize,
}

impl AirFn for VerifyAddTest {
    type ExtIn = ();
    type In = [UInt32Expr; MAX_TEST_TERMS + 1];
    type Out = ();

    fn call(&self, ab: &mut AirBuilder, _: (), words: Self::In) -> Self::Out {
        use_inputs(ab, self.relation_name(), word_felts(&words));
        let terms: Vec<U32Limbs> = words[..self.n_terms].iter().map(U32Limbs::from).collect();
        verify_add_mod_2_32(ab, &terms, &words[MAX_TEST_TERMS]);
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

/// `verify_add_mod_2_32` over the first `n_terms` of two words, with the second word as `out`.
#[derive(Clone, Debug, Serialize)]
struct FewTerms {
    n_terms: usize,
}
impl AirFn for FewTerms {
    type ExtIn = ();
    type In = [UInt32Expr; 2];
    type Out = ();
    fn call(&self, ab: &mut AirBuilder, _: (), words: Self::In) -> Self::Out {
        let terms: Vec<U32Limbs> = words[..self.n_terms].iter().map(U32Limbs::from).collect();
        verify_add_mod_2_32(ab, &terms, &words[1]);
    }
    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

fn bits_value(bits: &[FeltExpr; 32]) -> u32 {
    bits.iter().enumerate().fold(0, |acc, (i, b)| {
        let b = felt_value(b);
        assert!(b <= 1, "bit {i} is {b}");
        acc | (b << i)
    })
}

fn run_add_deduced(air_fn: &AddDeducedTest, terms: &[u32]) -> u32 {
    let (registry, _) = AirFnRegistry::new(air_fn);
    let words = std::array::from_fn(|i| const_u32_expr!(terms.get(i).copied().unwrap_or(0)));
    let (_, out) = registry.run_air(air_fn, (), words);
    bits_value(&out)
}

fn run_verify_add(n_terms: usize, terms: &[u32], out: u32) {
    let air_fn = VerifyAddTest { n_terms };
    let (registry, _) = AirFnRegistry::new(&air_fn);
    let words = std::array::from_fn(|i| {
        const_u32_expr!(if i == MAX_TEST_TERMS { out } else { terms.get(i).copied().unwrap_or(0) })
    });
    registry.run_air(&air_fn, (), words);
}
