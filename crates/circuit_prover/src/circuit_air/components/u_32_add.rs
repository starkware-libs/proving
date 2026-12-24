// This file was created by the AIR team.

use crate::circuit_air::components::prelude::*;

pub const N_TRACE_COLUMNS: usize = 8;
pub const RELATION_USES_PER_ROW: [RelationUse; 2] = [
    RelationUse { relation_id: "Gate", uses: 2 },
    RelationUse { relation_id: "RangeCheck_16", uses: 6 },
];

pub struct Eval {
    pub claim: Claim,
    pub common_lookup_elements: relations::CommonLookupElements,
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct Claim {
    pub log_size: u32,
}
impl Claim {
    pub fn log_sizes(&self) -> TreeVec<Vec<u32>> {
        let trace_log_sizes = vec![self.log_size; N_TRACE_COLUMNS];
        let interaction_log_sizes = vec![self.log_size; SECURE_EXTENSION_DEGREE * 5];
        TreeVec::new(vec![trace_log_sizes, interaction_log_sizes])
    }
}

#[derive(Copy, Clone, Serialize, Deserialize)]
pub struct InteractionClaim {
    pub claimed_sum: SecureField,
}

pub type Component = FrameworkComponent<Eval>;

impl FrameworkEval for Eval {
    fn log_size(&self) -> u32 {
        self.claim.log_size
    }

    fn max_constraint_log_degree_bound(&self) -> u32 {
        self.log_size() + 1
    }

    #[allow(unused_parens)]
    #[allow(clippy::double_parens)]
    #[allow(non_snake_case)]
    fn evaluate<E: EvalAtRow>(&self, mut eval: E) -> E {
        let M31_1 = E::F::from(M31::from(1));
        let M31_65536 = E::F::from(M31::from(65536));
        let gate_relation_id = E::F::from(relations::GATE_RELATION_ID);
        let range_check_16_relation_id = E::F::from(relations::RANGE_CHECK_16_RELATION_ID);
        let u32_add_in0_addr = eval
            .get_preprocessed_column(PreProcessedColumnId { id: "u32_add_in0_addr".to_owned() });
        let u32_add_in1_addr = eval
            .get_preprocessed_column(PreProcessedColumnId { id: "u32_add_in1_addr".to_owned() });
        let u32_add_out_addr = eval
            .get_preprocessed_column(PreProcessedColumnId { id: "u32_add_out_addr".to_owned() });
        let u32_add_multiplicity = eval.get_preprocessed_column(PreProcessedColumnId {
            id: "u32_add_multiplicity".to_owned(),
        });
        let input_in0_limb_0_col0 = eval.next_trace_mask();
        let input_in0_limb_1_col1 = eval.next_trace_mask();
        let input_in1_limb_0_col2 = eval.next_trace_mask();
        let input_in1_limb_1_col3 = eval.next_trace_mask();
        let input_out_limb_0_col4 = eval.next_trace_mask();
        let input_out_limb_1_col5 = eval.next_trace_mask();
        let carry_lo_bit_col6 = eval.next_trace_mask();
        let carry_hi_bit_col7 = eval.next_trace_mask();

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_in0_limb_0_col0.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_in0_limb_1_col1.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_in1_limb_0_col2.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_in1_limb_1_col3.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_out_limb_0_col4.clone()],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[range_check_16_relation_id.clone(), input_out_limb_1_col5.clone()],
        ));

        // bit is 0 or 1.
        eval.add_constraint(
            (carry_lo_bit_col6.clone() * (carry_lo_bit_col6.clone() - M31_1.clone())),
        );
        // sum low equation.
        eval.add_constraint(
            (((input_in0_limb_0_col0.clone() + input_in1_limb_0_col2.clone())
                - input_out_limb_0_col4.clone())
                - (M31_65536.clone() * carry_lo_bit_col6.clone())),
        );
        // bit is 0 or 1.
        eval.add_constraint(
            (carry_hi_bit_col7.clone() * (carry_hi_bit_col7.clone() - M31_1.clone())),
        );
        // sum high equation.
        eval.add_constraint(
            ((((input_in0_limb_1_col1.clone() + input_in1_limb_1_col3.clone())
                + carry_lo_bit_col6.clone())
                - input_out_limb_1_col5.clone())
                - (M31_65536.clone() * carry_hi_bit_col7.clone())),
        );
        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                u32_add_in0_addr.clone(),
                input_in0_limb_0_col0.clone(),
                input_in0_limb_1_col1.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            E::EF::from(M31_1.clone()),
            &[
                gate_relation_id.clone(),
                u32_add_in1_addr.clone(),
                input_in1_limb_0_col2.clone(),
                input_in1_limb_1_col3.clone(),
            ],
        ));

        eval.add_to_relation(RelationEntry::new(
            &self.common_lookup_elements,
            -E::EF::from(u32_add_multiplicity.clone()),
            &[
                gate_relation_id.clone(),
                u32_add_out_addr.clone(),
                input_out_limb_0_col4.clone(),
                input_out_limb_1_col5.clone(),
            ],
        ));

        eval.finalize_logup_in_pairs();
        eval
    }
}

#[cfg(test)]
mod tests {
    use num_traits::Zero;
    use rand::rngs::SmallRng;
    use rand::{Rng, SeedableRng};
    use stwo::core::fields::qm31::QM31;
    use stwo_constraint_framework::expr::ExprEvaluator;

    use super::*;

    #[test]
    fn u_32_add_constraints_regression() {
        let mut rng = SmallRng::seed_from_u64(0);
        let eval = Eval {
            claim: Claim { log_size: 4 },
            common_lookup_elements: relations::CommonLookupElements::dummy(),
        };
        let expr_eval = eval.evaluate(ExprEvaluator::new());
        let assignment = expr_eval.random_assignment();

        let mut sum = QM31::zero();
        for c in expr_eval.constraints {
            sum += c.assign(&assignment) * rng.random::<QM31>();
        }

        constraints_regression_test_values::U_32_ADD.assert_debug_eq(&sum);
    }
}
