use air_common::{TraceType, UseOrYield};
use air_infra::const_expr;
use air_infra::core::air_fn::{AirBuilder, AirFn};
use air_infra::core::expressions::felt_expr::FeltExpr;
use air_infra::core::expressions::uint32_expr::UInt32Expr;
use serde::Serialize;

use super::bits::{U32Limbs, add_word_lookup, range_check_limbs, verify_add_mod_2_32};
use crate::circuit::ext_tables::*;

/// Gate that verifies `out = in0 + in1 mod 2^32`.
///
/// Every limb is range-checked to 16 bits in this row: the input limbs so that the carry
/// equations of [`verify_add_mod_2_32`] hold over the integers, and the
/// output limbs so that the yielded wire is canonical, since the equations alone also accept
/// `(out_lo + 2^16, out_hi − 1)`.
#[derive(Clone, Debug, Serialize)]
pub struct U32Add {}

impl AirFn for U32Add {
    type ExtIn = ();
    type In = [UInt32Expr; 3];
    type Out = ();

    fn call(&self, ab: &mut AirBuilder, _: (), [in0, in1, out]: Self::In) -> Self::Out {
        for word in [&in0, &in1, &out] {
            range_check_limbs(ab, word);
        }

        verify_add_mod_2_32(ab, &[U32Limbs::from(&in0), U32Limbs::from(&in1)], &out);

        // Add the lookup constraints to the gate relation.
        let relation_name = self.relation_name().expect("Relation name not set");
        let in0_addr = ab.call_external_table(&U32AddIn0Addr {});
        add_word_lookup(ab, &relation_name, in0_addr.var, &in0, UseOrYield::Use, const_expr!(1));
        let in1_addr = ab.call_external_table(&U32AddIn1Addr {});
        add_word_lookup(ab, &relation_name, in1_addr.var, &in1, UseOrYield::Use, const_expr!(1));

        let mult = ab.call_external_table(&U32AddMultiplicity {});
        let out_addr = ab.call_external_table(&U32AddOutAddr {});
        add_word_lookup(ab, &relation_name, out_addr.var, &out, UseOrYield::Yield, mult);
    }

    fn input_expr_descriptions(&self) -> Option<Vec<Option<String>>> {
        Some(vec![Some("in0".to_string()), Some("in1".to_string()), Some("out".to_string())])
    }

    fn trace_type(&self) -> TraceType {
        TraceType::Gate
    }
}
