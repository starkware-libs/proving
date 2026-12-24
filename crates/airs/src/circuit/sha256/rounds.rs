use std::array::from_fn;

use air_common::{TraceType, UseOrYield};
use air_infra::const_expr;
use air_infra::core::air_fn::{AirBuilder, AirFn};
use air_infra::core::expressions::felt_expr::FeltExpr;
use air_infra::core::expressions::uint32_expr::UInt32Expr;
use serde::Serialize;

use crate::circuit::ext_tables::*;
use crate::circuit::sha256::bits::{
    N_BITS_IN_WORD, U32Limbs, add_mod_2_32_deduced, add_word_lookup, big_sigma_0, big_sigma_1, ch,
    constrain_limbs_eq, decompose_u32, maj, range_check_limbs,
};

/// The number of SHA-256 rounds per row.
pub const K_ROUNDS: usize = 4;
/// The number of words of the SHA-256 working state `a..h`.
pub const N_STATE_WORDS: usize = 8;
/// The number of carry bits of each half of the two additions of a round: 6 terms for the new
/// `e`, 7 for the new `a`, so carries `≤ 6`.
const N_CARRY_BITS: usize = 3;

/// A word of the working state: its limbs, used in additions, and its bits, used in Σ0, Σ1, Ch and
/// Maj. Only the input words `d` and `h` have no bits: they are used additively only, in round 0.
struct StateWord {
    limbs: U32Limbs,
    bits: Option<[FeltExpr; N_BITS_IN_WORD]>,
}

impl StateWord {
    fn from_bits(bits: [FeltExpr; N_BITS_IN_WORD]) -> Self {
        Self { limbs: U32Limbs::from_bits(&bits), bits: Some(bits) }
    }

    fn bits(&self) -> &[FeltExpr; N_BITS_IN_WORD] {
        self.bits.as_ref().expect("only the input words d and h are not decomposed")
    }
}

/// Gate computing SHA-256 rounds `K_ROUNDS·group .. K_ROUNDS·group + K_ROUNDS − 1` of a
/// compression.
///
/// Input: the working state `a..h` before the rounds, the schedule words `w[0..K_ROUNDS]` and the
/// state after the rounds. The round constants `K[K_ROUNDS·group + r]` are read as 16-bit limbs
/// from the preprocessed columns `sha256_rounds_k_{lo,hi}_{r}`, which are public and filled from
/// the gate's `group`, so they need no constraint.
///
/// Soundness:
/// - `a, b, c, e, f, g` are decomposed into boolean bits recomposing to their limbs, which also
///   proves those limbs are `< 2^16`; the limbs of `d`, `h` and `w[0..K_ROUNDS]`, used additively
///   only, are range-checked to 16 bits in this row.
/// - In each round, the new `e = d + T1` and the new `a = T1 + T2`, with `T1 = h + Σ1(e) + Ch(e, f,
///   g) + K + W` and `T2 = Σ0(a) + Maj(a, b, c)`, are deduced as 32 boolean bits each by
///   [`add_mod_2_32_deduced`], with 6 and 7 terms whose halves are all `< 2^16` (limbs as above or
///   recompositions of boolean expressions), hence exact over the integers.
/// - The output words, which this row yields, are constrained to the recompositions of the final
///   new bits, so they are canonical.
#[derive(Clone, Debug, Serialize)]
pub struct Sha256Rounds {}

impl AirFn for Sha256Rounds {
    type ExtIn = ();
    type In = [UInt32Expr; 2 * N_STATE_WORDS + K_ROUNDS];
    type Out = ();

    fn call(&self, ab: &mut AirBuilder, _: (), input: Self::In) -> Self::Out {
        let state_in: [UInt32Expr; N_STATE_WORDS] = from_fn(|i| input[i].clone());
        let w: [UInt32Expr; K_ROUNDS] = from_fn(|i| input[N_STATE_WORDS + i].clone());
        let state_out: [UInt32Expr; N_STATE_WORDS] =
            from_fn(|i| input[N_STATE_WORDS + K_ROUNDS + i].clone());
        let [a, b, c, d, e, f, g, h] = &state_in;

        // The words that `a` takes over the rounds, oldest first: `a_words[i + 3]` is `a` in round
        // `i`, and `b`, `c`, `d` are `a_words[i + 2]`, `a_words[i + 1]`, `a_words[i]`. Likewise
        // `e_words` for `e, f, g, h`.
        let decomposed: [StateWord; 6] =
            [a, b, c, e, f, g].map(|word| StateWord::from_bits(decompose_u32(ab, word)));
        let [a, b, c, e, f, g] = decomposed;
        let mut a_words = vec![StateWord { limbs: U32Limbs::from(d), bits: None }, c, b, a];
        let mut e_words = vec![StateWord { limbs: U32Limbs::from(h), bits: None }, g, f, e];

        let k = read_round_constants(ab);
        for (i, (k_i, w_i)) in k.into_iter().zip(&w).enumerate() {
            let [d, c, b, a]: &[StateWord; 4] = a_words[i..i + 4]
                .try_into()
                .expect("a_words has 4 + i words in round i (4 to start, one per round)");
            let [h, g, f, e]: &[StateWord; 4] = e_words[i..i + 4]
                .try_into()
                .expect("e_words has 4 + i words in round i (4 to start, one per round)");
            let (a, b, c, e, f, g) = (a.bits(), b.bits(), c.bits(), e.bits(), f.bits(), g.bits());

            let sigma_1 = U32Limbs::from_bits(&big_sigma_1(e));
            let ch = U32Limbs::from_bits(&from_fn(|j| ch(&e[j], &f[j], &g[j])));
            let sigma_0 = U32Limbs::from_bits(&big_sigma_0(a));
            let maj = U32Limbs::from_bits(&from_fn(|j| maj(&a[j], &b[j], &c[j])));
            let w_i = U32Limbs::from(w_i);

            // e' = d + T1.
            let new_e = add_mod_2_32_deduced(
                ab,
                &[
                    d.limbs.clone(),
                    h.limbs.clone(),
                    sigma_1.clone(),
                    ch.clone(),
                    k_i.clone(),
                    w_i.clone(),
                ],
                N_CARRY_BITS,
                N_CARRY_BITS,
            );
            // a' = T1 + T2.
            let new_a = add_mod_2_32_deduced(
                ab,
                &[h.limbs.clone(), sigma_1, ch, k_i, w_i, sigma_0, maj],
                N_CARRY_BITS,
                N_CARRY_BITS,
            );

            // (a, b, c, d, e, f, g, h) ← (a', a, b, c, e', e, f, g).
            a_words.push(StateWord::from_bits(new_a));
            e_words.push(StateWord::from_bits(new_e));
        }

        // The state after the rounds is (a, b, c, d, e, f, g, h) of round K_ROUNDS.
        let final_state = a_words[K_ROUNDS..].iter().rev().chain(e_words[K_ROUNDS..].iter().rev());
        for (out, word) in state_out.iter().zip(final_state) {
            let limbs = word.limbs.clone();
            constrain_limbs_eq(ab, out, limbs, ["state_out low limb", "state_out high limb"]);
        }

        // Range-check the input limbs that are not decomposed, so that the carry equations hold
        // over the integers.
        for word in [d, h].into_iter().chain(&w) {
            range_check_limbs(ab, word);
        }

        // Add the lookup constraints to the gate relation.
        let relation_name = self
            .relation_name()
            .expect("trace_type() is TraceType::Gate, whose relation is GATE_RELATION_NAME");
        let input_addrs = read_input_addresses(ab);
        for (addr, word) in input_addrs.into_iter().zip(state_in.iter().chain(&w)) {
            add_word_lookup(ab, &relation_name, addr, word, UseOrYield::Use, const_expr!(1));
        }
        let mult = ab.call_external_table(&Sha256RoundsMultiplicity {});
        let output_addrs = read_output_addresses(ab);
        for (addr, word) in output_addrs.into_iter().zip(&state_out) {
            add_word_lookup(ab, &relation_name, addr, word, UseOrYield::Yield, mult.clone());
        }
    }

    fn input_expr_descriptions(&self) -> Option<Vec<Option<String>>> {
        let state_in = (0..N_STATE_WORDS).map(|i| format!("state_in_{i}"));
        let w = (0..K_ROUNDS).map(|i| format!("w_{i}"));
        let state_out = (0..N_STATE_WORDS).map(|i| format!("state_out_{i}"));
        Some(state_in.chain(w).chain(state_out).map(Some).collect())
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}

/// Reads `K[K_ROUNDS·group + r]`, `r < K_ROUNDS`, as limbs from the preprocessed columns.
fn read_round_constants(ab: &mut AirBuilder) -> [U32Limbs; K_ROUNDS] {
    [
        U32Limbs {
            lo: ab.call_external_table(&Sha256RoundsKLo0 {}),
            hi: ab.call_external_table(&Sha256RoundsKHi0 {}),
        },
        U32Limbs {
            lo: ab.call_external_table(&Sha256RoundsKLo1 {}),
            hi: ab.call_external_table(&Sha256RoundsKHi1 {}),
        },
        U32Limbs {
            lo: ab.call_external_table(&Sha256RoundsKLo2 {}),
            hi: ab.call_external_table(&Sha256RoundsKHi2 {}),
        },
        U32Limbs {
            lo: ab.call_external_table(&Sha256RoundsKLo3 {}),
            hi: ab.call_external_table(&Sha256RoundsKHi3 {}),
        },
    ]
}

/// Reads the addresses of `state_in[0..N_STATE_WORDS]` and `w[0..K_ROUNDS]`.
fn read_input_addresses(ab: &mut AirBuilder) -> [FeltExpr; N_STATE_WORDS + K_ROUNDS] {
    [
        ab.call_external_table(&Sha256RoundsStateInAddr0 {}).var,
        ab.call_external_table(&Sha256RoundsStateInAddr1 {}).var,
        ab.call_external_table(&Sha256RoundsStateInAddr2 {}).var,
        ab.call_external_table(&Sha256RoundsStateInAddr3 {}).var,
        ab.call_external_table(&Sha256RoundsStateInAddr4 {}).var,
        ab.call_external_table(&Sha256RoundsStateInAddr5 {}).var,
        ab.call_external_table(&Sha256RoundsStateInAddr6 {}).var,
        ab.call_external_table(&Sha256RoundsStateInAddr7 {}).var,
        ab.call_external_table(&Sha256RoundsWAddr0 {}).var,
        ab.call_external_table(&Sha256RoundsWAddr1 {}).var,
        ab.call_external_table(&Sha256RoundsWAddr2 {}).var,
        ab.call_external_table(&Sha256RoundsWAddr3 {}).var,
    ]
}

/// Reads the addresses of `state_out[0..N_STATE_WORDS]`.
fn read_output_addresses(ab: &mut AirBuilder) -> [FeltExpr; N_STATE_WORDS] {
    [
        ab.call_external_table(&Sha256RoundsStateOutAddr0 {}).var,
        ab.call_external_table(&Sha256RoundsStateOutAddr1 {}).var,
        ab.call_external_table(&Sha256RoundsStateOutAddr2 {}).var,
        ab.call_external_table(&Sha256RoundsStateOutAddr3 {}).var,
        ab.call_external_table(&Sha256RoundsStateOutAddr4 {}).var,
        ab.call_external_table(&Sha256RoundsStateOutAddr5 {}).var,
        ab.call_external_table(&Sha256RoundsStateOutAddr6 {}).var,
        ab.call_external_table(&Sha256RoundsStateOutAddr7 {}).var,
    ]
}
