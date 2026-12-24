//! Bit-level constraint helpers shared by the SHA-256 circuit components.
//!
//! A u32 word is either a [`UInt32Expr`] (two 16-bit limbs) or 32 bit expressions `x_0..x_31`
//! with `x = Σ 2^i x_i`. Σ0, Σ1, σ0, σ1, Ch and Maj are evaluated on bits, where rotations and
//! shifts are re-indexing and the boolean functions are polynomials of degree ≤ 3. Additions
//! mod 2^32 are carried out on 16-bit halves with carries held as bits, so every constraint added
//! here has degree ≤ 3.

use std::slice::from_ref;

use air_common::UseOrYield;
use air_infra::core::air_fn::AirBuilder;
use air_infra::core::expressions::felt_expr::FeltExpr;
use air_infra::core::expressions::uint16_expr::UInt16Expr;
use air_infra::core::expressions::uint32_expr::UInt32Expr;
use air_infra::range_check::range_check;
use air_infra::{const_expr, const_u16_expr};

pub const N_BITS_IN_LIMB: usize = 16;
pub const N_BITS_IN_WORD: usize = 32;

/// The largest number of terms of a modular addition. With `n ≤ 7` every side of the carry
/// equations is `< 7·2^16 + 7 < 2^19`, far below the M31 prime, so they hold over the integers.
pub const MAX_ADD_TERMS: usize = 7;
/// The largest number of carry bits per half. The carry sides `out + 2^16·c` of the equations are
/// then at most `(2^16 − 1) + 2^16·(2^3 − 1) = 2^19 − 1 < 2^19`, as above.
pub const MAX_CARRY_BITS: usize = 3;

/// An operand of a modular addition, as its two 16-bit halves.
///
/// Both halves must be `< 2^16` for the additions to be sound: either the limbs of a range-checked
/// or decomposed word, or the recomposition of 16 boolean expressions.
#[derive(Clone, Debug)]
pub struct U32Limbs {
    pub lo: FeltExpr,
    pub hi: FeltExpr,
}

impl From<&UInt32Expr> for U32Limbs {
    fn from(word: &UInt32Expr) -> Self {
        Self { lo: word.low().as_felt(), hi: word.high().as_felt() }
    }
}

impl U32Limbs {
    /// The limbs `Σ_{i<16} 2^i x_i` and `Σ_{i<16} 2^i x_{16+i}` of a word given by its bits.
    pub fn from_bits(bits: &[FeltExpr; N_BITS_IN_WORD]) -> Self {
        let (lo, hi) = bits.split_at(N_BITS_IN_LIMB);
        Self { lo: recompose(lo), hi: recompose(hi) }
    }
}

/// `Σ 2^i bits_i`. Linear in the bits.
fn recompose(bits: &[FeltExpr]) -> FeltExpr {
    bits.iter().enumerate().map(|(i, b)| b.clone() * const_expr!(1u32 << i)).sum()
}

/// `⌈log2 n⌉`: the number of bits that hold every carry of an `n`-term addition (`≤ n − 1`).
///
/// Defined for `2 ≤ n ≤ MAX_ADD_TERMS`; panics on any other term count.
pub fn n_carry_bits(n_terms: usize) -> usize {
    assert_n_add_terms(n_terms);
    (n_terms - 1).ilog2() as usize + 1
}

/// Constrains `bit` to be 0 or 1: `bit·(bit − 1) = 0`, degree 2.
fn constrain_bit(ab: &mut AirBuilder, bit: &FeltExpr) {
    ab.constrain(bit.clone() * (bit.clone() - const_expr!(1)), "bit is 0 or 1");
}

/// Deduces bit `i` of a 16-bit value as a new trace column, constrained boolean.
fn deduce_bit(ab: &mut AirBuilder, value: &UInt16Expr, i: usize, desc: &str) -> FeltExpr {
    let bit = ab
        .deduce_air_var((value.clone() >> const_u16_expr!(i as u16)) & const_u16_expr!(1u16), desc)
        .as_felt();
    constrain_bit(ab, &bit);
    bit
}

/// Decomposes `word` into 32 new bit columns `b_0..b_31` (`word = Σ 2^i b_i`).
///
/// Constraints: 32 booleanity constraints `b_i·(b_i − 1) = 0` (degree 2) and the two
/// recompositions `word.lo = Σ_{i<16} 2^i b_i`, `word.hi = Σ_{i<16} 2^i b_{16+i}` (degree 1).
/// Together they also prove that both limbs of `word` are `< 2^16`. `word` must be a variable
/// (e.g. a gate input), not an operation.
pub fn decompose_u32(ab: &mut AirBuilder, word: &UInt32Expr) -> [FeltExpr; N_BITS_IN_WORD] {
    let limbs = [word.low(), word.high()];
    let bits: [FeltExpr; N_BITS_IN_WORD] = std::array::from_fn(|i| {
        deduce_bit(ab, &limbs[i / N_BITS_IN_LIMB], i % N_BITS_IN_LIMB, "sha256_bit")
    });

    let recomposed = U32Limbs::from_bits(&bits);
    constrain_limbs_eq(ab, word, recomposed, ["low limb recomposition", "high limb recomposition"]);
    bits
}

/// Constrains the limbs of `word` to equal `limbs`: `word.lo − limbs.lo = 0` and
/// `word.hi − limbs.hi = 0`, described by `lo_desc` and `hi_desc`. The degree is that of `limbs`.
pub fn constrain_limbs_eq(
    ab: &mut AirBuilder,
    word: &UInt32Expr,
    limbs: U32Limbs,
    [lo_desc, hi_desc]: [&str; 2],
) {
    ab.constrain(word.low().as_felt() - limbs.lo, lo_desc);
    ab.constrain(word.high().as_felt() - limbs.hi, hi_desc);
}

/// Range-checks both 16-bit limbs of `word`, low limb first.
pub fn range_check_limbs(ab: &mut AirBuilder, word: &UInt32Expr) {
    range_check(ab, &[16], from_ref(&word.low().as_felt()));
    range_check(ab, &[16], from_ref(&word.high().as_felt()));
}

/// Adds the lookup term `(addr, word.lo, word.hi)` of a gate wire to `relation_name`, used or
/// yielded with multiplicity `mult`.
pub fn add_word_lookup(
    ab: &mut AirBuilder,
    relation_name: &str,
    addr: FeltExpr,
    word: &UInt32Expr,
    use_or_yield: UseOrYield,
    mult: FeltExpr,
) {
    ab.add_lookup_term(
        relation_name,
        vec![addr, word.low().as_felt(), word.high().as_felt()],
        use_or_yield,
        mult,
    );
}

/// `a ⊕ b = a + b − 2ab` for bits. Degree 2, no constraint added.
pub fn xor2(a: &FeltExpr, b: &FeltExpr) -> FeltExpr {
    a.clone() + b.clone() - const_expr!(2) * a.clone() * b.clone()
}

/// `a ⊕ b ⊕ c = a + b + c − 2(ab + bc + ca) + 4abc` for bits. Degree 3, no constraint added.
pub fn xor3(a: &FeltExpr, b: &FeltExpr, c: &FeltExpr) -> FeltExpr {
    a.clone() + b.clone() + c.clone()
        - const_expr!(2) * (a.clone() * b.clone() + b.clone() * c.clone() + c.clone() * a.clone())
        + const_expr!(4) * a.clone() * b.clone() * c.clone()
}

/// `Ch(e, f, g) = (e ∧ f) ⊕ (¬e ∧ g) = g + e(f − g)` for bits. Degree 2, no constraint added.
pub fn ch(e: &FeltExpr, f: &FeltExpr, g: &FeltExpr) -> FeltExpr {
    g.clone() + e.clone() * (f.clone() - g.clone())
}

/// `Maj(a, b, c) = ab + bc + ca − 2abc` for bits. Degree 3, no constraint added.
pub fn maj(a: &FeltExpr, b: &FeltExpr, c: &FeltExpr) -> FeltExpr {
    a.clone() * b.clone() + b.clone() * c.clone() + c.clone() * a.clone()
        - const_expr!(2) * a.clone() * b.clone() * c.clone()
}

/// Bit `i` of `ROTR^r0(x) ⊕ ROTR^r1(x) ⊕ op2(x)`, where `op2` is `ROTR^r2` if `!shift` and
/// `SHR^r2` if `shift` (whose bit `i` is 0 for `i + r2 ≥ 32`, so `xor3` degenerates to `xor2`).
fn xor3_rot(
    x: &[FeltExpr; N_BITS_IN_WORD],
    [r0, r1, r2]: [usize; 3],
    shift: bool,
) -> [FeltExpr; 32] {
    std::array::from_fn(|i| {
        let a = &x[(i + r0) % N_BITS_IN_WORD];
        let b = &x[(i + r1) % N_BITS_IN_WORD];
        if !shift {
            xor3(a, b, &x[(i + r2) % N_BITS_IN_WORD])
        } else if i + r2 < N_BITS_IN_WORD {
            xor3(a, b, &x[i + r2])
        } else {
            xor2(a, b)
        }
    })
}

/// `Σ0(a) = ROTR2 ⊕ ROTR13 ⊕ ROTR22`: bit `i` is `xor3(a_{i+2}, a_{i+13}, a_{i+22})` (indices
/// mod 32). Inputs must be bits; outputs have degree 3. No constraint added.
pub fn big_sigma_0(a: &[FeltExpr; N_BITS_IN_WORD]) -> [FeltExpr; N_BITS_IN_WORD] {
    xor3_rot(a, [2, 13, 22], false)
}

/// `Σ1(e) = ROTR6 ⊕ ROTR11 ⊕ ROTR25`: bit `i` is `xor3(e_{i+6}, e_{i+11}, e_{i+25})` (indices
/// mod 32). Inputs must be bits; outputs have degree 3. No constraint added.
pub fn big_sigma_1(e: &[FeltExpr; N_BITS_IN_WORD]) -> [FeltExpr; N_BITS_IN_WORD] {
    xor3_rot(e, [6, 11, 25], false)
}

/// `σ0(x) = ROTR7 ⊕ ROTR18 ⊕ SHR3`: bit `i` is `x_{i+7} ⊕ x_{i+18} ⊕ [i<29]·x_{i+3}`. Inputs must
/// be bits; outputs have degree ≤ 3. No constraint added.
pub fn small_sigma_0(x: &[FeltExpr; N_BITS_IN_WORD]) -> [FeltExpr; N_BITS_IN_WORD] {
    xor3_rot(x, [7, 18, 3], true)
}

/// `σ1(x) = ROTR17 ⊕ ROTR19 ⊕ SHR10`: bit `i` is `x_{i+17} ⊕ x_{i+19} ⊕ [i<22]·x_{i+10}`. Inputs
/// must be bits; outputs have degree ≤ 3. No constraint added.
pub fn small_sigma_1(x: &[FeltExpr; N_BITS_IN_WORD]) -> [FeltExpr; N_BITS_IN_WORD] {
    xor3_rot(x, [17, 19, 10], true)
}

/// Deduces the `n_bits` low bits of `carry` as new boolean columns and returns their
/// recomposition `Σ 2^k c_k`.
fn deduce_carry(ab: &mut AirBuilder, carry: &UInt16Expr, n_bits: usize, desc: &str) -> FeltExpr {
    let bits: Vec<FeltExpr> = (0..n_bits).map(|k| deduce_bit(ab, carry, k, desc)).collect();
    recompose(&bits)
}

/// Splits the integer value of `sum` (`< 2^19`) into `(sum mod 2^16, sum >> 16)`, for deductions
/// only.
fn split_sum(ab: &mut AirBuilder, sum: FeltExpr, desc: &str) -> (UInt16Expr, UInt16Expr) {
    let sum = ab.let_for_deduction(UInt32Expr::from(sum), desc);
    (sum.low(), sum.high())
}

fn assert_n_add_terms(n_terms: usize) {
    assert!((2..=MAX_ADD_TERMS).contains(&n_terms), "unsupported number of terms {n_terms}");
}

fn assert_add_shape(n_terms: usize, n_lo_carry_bits: usize, n_hi_carry_bits: usize) {
    for n_bits in [n_lo_carry_bits, n_hi_carry_bits] {
        assert!(
            (n_carry_bits(n_terms)..=MAX_CARRY_BITS).contains(&n_bits),
            "{n_bits} carry bits cannot hold the carries of {n_terms} terms"
        );
    }
}

/// Adds the lo/hi carry equations for `Σ terms = out mod 2^32`:
///
/// ```text
/// Σ t_lo        = out_lo + 2^16·c_lo
/// Σ t_hi + c_lo = out_hi + 2^16·c_hi
/// ```
///
/// with `c_lo`, `c_hi` given by new boolean carry columns. `out` is either given (its limbs) or
/// deduced as 16 + 16 new bits (when `out` is `None`); the deduced bits are returned.
fn add_mod_2_32(
    ab: &mut AirBuilder,
    terms: &[U32Limbs],
    out: Option<&UInt32Expr>,
    n_lo_carry_bits: usize,
    n_hi_carry_bits: usize,
) -> Option<[FeltExpr; N_BITS_IN_WORD]> {
    assert_add_shape(terms.len(), n_lo_carry_bits, n_hi_carry_bits);
    let sum_lo: FeltExpr = terms.iter().map(|t| t.lo.clone()).sum();
    let sum_hi: FeltExpr = terms.iter().map(|t| t.hi.clone()).sum();

    let mut out_bits = vec![];
    let (out_lo_value, carry_lo_value) = split_sum(ab, sum_lo.clone(), "sum_lo");
    let out_lo = match out {
        Some(out) => out.low().as_felt(),
        None => {
            out_bits
                .extend((0..N_BITS_IN_LIMB).map(|i| deduce_bit(ab, &out_lo_value, i, "sum_bit")));
            recompose(&out_bits)
        }
    };
    let carry_lo = deduce_carry(ab, &carry_lo_value, n_lo_carry_bits, "carry_lo_bit");
    ab.constrain(
        sum_lo - out_lo - const_expr!(1u32 << N_BITS_IN_LIMB) * carry_lo.clone(),
        "sum low equation",
    );

    let (out_hi_value, carry_hi_value) = split_sum(ab, sum_hi.clone() + carry_lo.clone(), "sum_hi");
    let out_hi = match out {
        Some(out) => out.high().as_felt(),
        None => {
            out_bits
                .extend((0..N_BITS_IN_LIMB).map(|i| deduce_bit(ab, &out_hi_value, i, "sum_bit")));
            recompose(&out_bits[N_BITS_IN_LIMB..])
        }
    };
    let carry_hi = deduce_carry(ab, &carry_hi_value, n_hi_carry_bits, "carry_hi_bit");
    ab.constrain(
        sum_hi + carry_lo - out_hi - const_expr!(1u32 << N_BITS_IN_LIMB) * carry_hi,
        "sum high equation",
    );

    out.is_none().then(|| out_bits.try_into().unwrap())
}

/// Returns `Σ terms mod 2^32` as 32 new bit columns.
///
/// Columns, in order: 16 low output bits, `n_lo_carry_bits` low carry bits, 16 high output bits,
/// `n_hi_carry_bits` high carry bits. Constraints: booleanity of every new column (degree 2) and
///
/// ```text
/// Σ t_lo        = Σ_{i<16} 2^i o_i      + 2^16·Σ_k 2^k c_lo[k]
/// Σ t_hi + c_lo = Σ_{i<16} 2^i o_{16+i} + 2^16·Σ_k 2^k c_hi[k]
/// ```
///
/// whose degree is that of the terms (≤ 3 for limbs and Σ/σ/Ch/Maj bit expressions).
///
/// Soundness: with `2 ≤ n ≤ 7` terms whose halves are `< 2^16`, both sides are `< 2^19`, so the
/// equations hold over the integers, and since the output halves are bit recompositions
/// (`< 2^16`), the output and carries are the unique quotients and remainders; `c_hi` is
/// discarded, which is the reduction mod 2^32. Each carry is `≤ n − 1`, so `⌈log2 n⌉` bits suffice;
/// the carry bit counts must be in `⌈log2 n⌉..=3`.
pub fn add_mod_2_32_deduced(
    ab: &mut AirBuilder,
    terms: &[U32Limbs],
    n_lo_carry_bits: usize,
    n_hi_carry_bits: usize,
) -> [FeltExpr; N_BITS_IN_WORD] {
    add_mod_2_32(ab, terms, None, n_lo_carry_bits, n_hi_carry_bits).unwrap()
}

/// Verifies `out = Σ terms mod 2^32`, for the `u32_add` component.
///
/// Columns: `⌈log2 n⌉` low carry bits, then `⌈log2 n⌉` high carry bits. Constraints: booleanity of
/// the carry bits (degree 2) and
///
/// ```text
/// Σ t_lo        = out_lo + 2^16·c_lo
/// Σ t_hi + c_lo = out_hi + 2^16·c_hi
/// ```
///
/// of the terms' degree. The caller must range-check both limbs of `out` to 16 bits: the
/// equations alone also accept the non-canonical `(out_lo + 2^16, out_hi − 1)` with `c_lo − 1`,
/// which encodes the right integer but a different wire value. The soundness argument is otherwise
/// that of [`add_mod_2_32_deduced`].
pub fn verify_add_mod_2_32(ab: &mut AirBuilder, terms: &[U32Limbs], out: &UInt32Expr) {
    let n_bits = n_carry_bits(terms.len());
    add_mod_2_32(ab, terms, Some(out), n_bits, n_bits);
}
