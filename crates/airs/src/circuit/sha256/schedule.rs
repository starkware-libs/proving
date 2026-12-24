use air_common::{TraceType, UseOrYield};
use air_infra::const_expr;
use air_infra::core::air_fn::{AirBuilder, AirFn};
use air_infra::core::expressions::felt_expr::FeltExpr;
use air_infra::core::expressions::uint32_expr::UInt32Expr;
use serde::Serialize;

use super::bits::{
    N_BITS_IN_WORD, U32Limbs, add_mod_2_32_deduced, add_word_lookup, constrain_limbs_eq,
    decompose_u32, range_check_limbs, small_sigma_0, small_sigma_1,
};
use crate::circuit::ext_tables::*;

/// The number of message-schedule words computed per row.
pub const M: usize = 8;
/// The number of words in the window a row reads, `W[t−16 .. t−1]`.
pub const WINDOW_SIZE: usize = 16;

/// The number of carry bits per half of each new word: 4 terms, so each carry is `≤ 3`.
const N_CARRY_BITS: usize = 2;

/// Gate that computes `M = 8` message-schedule words (FIPS 180-4 §6.2.2 step 1):
///
/// ```text
/// out[i] = W[t+i] = σ1(W[t+i−2]) + W[t+i−7] + σ0(W[t+i−15]) + W[t+i−16]  mod 2^32,  i < 8
/// ```
///
/// from the window `window[j] = W[t−16+j]`, `j < 16`.
///
/// The σ inputs are needed as bits: `window[1..9)` (σ0) and `window[14]`, `window[15]` (σ1 for
/// `i < 2`) are decomposed, and for `i ≥ 2` the σ1 input is `out[i−2]`, whose bits this row has
/// already deduced. The other words are only added: `window[0]` and `window[9..14)` have both
/// limbs range-checked to 16 bits in this row so that the carry equations hold over the integers;
/// every other additive operand is a decomposed word or a bit recomposition.
/// Each `out[i]` is deduced as 32 bits, so the yielded wire is canonical.
#[derive(Clone, Debug, Serialize)]
pub struct Sha256Schedule {}

impl AirFn for Sha256Schedule {
    type ExtIn = ();
    type In = [UInt32Expr; WINDOW_SIZE + M];
    type Out = ();

    fn call(&self, ab: &mut AirBuilder, _: (), input: Self::In) -> Self::Out {
        let (window, out) = input.split_at(WINDOW_SIZE);

        // Bits of the σ0 inputs `window[1..9)` and of the first two σ1 inputs.
        let window_bits: [Option<[FeltExpr; N_BITS_IN_WORD]>; WINDOW_SIZE] =
            std::array::from_fn(|j| {
                (matches!(j, 1..9 | 14 | 15)).then(|| decompose_u32(ab, &window[j]))
            });
        // The words used additively only.
        for word in [&window[0], &window[9], &window[10], &window[11], &window[12], &window[13]] {
            range_check_limbs(ab, word);
        }

        // `bits[k]` = the bits of `W[t−16+k]`, where they exist in this row.
        let mut bits: Vec<Option<[FeltExpr; N_BITS_IN_WORD]>> = window_bits.into();
        for (i, out_word) in out.iter().enumerate() {
            // Index of `W[t+i]` in `bits`.
            let k = WINDOW_SIZE + i;
            let sigma_1 = small_sigma_1(bits[k - 2].as_ref().unwrap());
            let sigma_0 = small_sigma_0(bits[k - 15].as_ref().unwrap());
            // `W[t+i−7]` is a window word for `i < 7` and `out[0]` (bits only) for `i = 7`.
            let w_7 = match window.get(k - 7) {
                Some(word) => U32Limbs::from(word),
                None => U32Limbs::from_bits(bits[k - 7].as_ref().unwrap()),
            };
            let terms = [
                U32Limbs::from_bits(&sigma_1),
                w_7,
                U32Limbs::from_bits(&sigma_0),
                U32Limbs::from(&window[k - 16]),
            ];
            let new_bits = add_mod_2_32_deduced(ab, &terms, N_CARRY_BITS, N_CARRY_BITS);

            let recomposed = U32Limbs::from_bits(&new_bits);
            constrain_limbs_eq(ab, out_word, recomposed, ["output low limb", "output high limb"]);
            bits.push(Some(new_bits));
        }

        // Add the lookup constraints to the gate relation.
        let relation_name = self.relation_name().expect("Relation name not set");
        let window_addrs = [
            ab.call_external_table(&Sha256ScheduleWindowAddr0 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr1 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr2 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr3 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr4 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr5 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr6 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr7 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr8 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr9 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr10 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr11 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr12 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr13 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr14 {}).var,
            ab.call_external_table(&Sha256ScheduleWindowAddr15 {}).var,
        ];
        for (addr, word) in window_addrs.into_iter().zip(window) {
            add_word_lookup(ab, &relation_name, addr, word, UseOrYield::Use, const_expr!(1));
        }

        let mult = ab.call_external_table(&Sha256ScheduleMultiplicity {});
        let out_addrs = [
            ab.call_external_table(&Sha256ScheduleOutAddr0 {}).var,
            ab.call_external_table(&Sha256ScheduleOutAddr1 {}).var,
            ab.call_external_table(&Sha256ScheduleOutAddr2 {}).var,
            ab.call_external_table(&Sha256ScheduleOutAddr3 {}).var,
            ab.call_external_table(&Sha256ScheduleOutAddr4 {}).var,
            ab.call_external_table(&Sha256ScheduleOutAddr5 {}).var,
            ab.call_external_table(&Sha256ScheduleOutAddr6 {}).var,
            ab.call_external_table(&Sha256ScheduleOutAddr7 {}).var,
        ];
        for (addr, word) in out_addrs.into_iter().zip(out) {
            add_word_lookup(ab, &relation_name, addr, word, UseOrYield::Yield, mult.clone());
        }
    }

    fn input_expr_descriptions(&self) -> Option<Vec<Option<String>>> {
        let window = (0..WINDOW_SIZE).map(|j| Some(format!("window_{j}")));
        let out = (0..M).map(|i| Some(format!("out_{i}")));
        Some(window.chain(out).collect())
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}
