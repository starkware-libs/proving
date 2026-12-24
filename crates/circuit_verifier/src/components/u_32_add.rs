// This file was created by the AIR team.

use super::prelude::*;

pub const N_TRACE_COLUMNS: usize = 8;
pub const N_INTERACTION_COLUMNS: usize = 20;

pub const RELATION_USES_PER_ROW: [RelationUse; 2] = [
    RelationUse { relation_id: "Gate", uses: 2 },
    RelationUse { relation_id: "RangeCheck_16", uses: 6 },
];

#[allow(unused_variables)]
#[allow(clippy::large_unopt_stack_frames)]
pub fn accumulate_constraints<Value: IValue>(
    input: &[Var],
    context: &mut Context<Value>,
    component_data: &dyn ComponentDataTrait<Value>,
    acc: &mut CompositionConstraintAccumulator,
) {
    let [
        input_in0_limb_0_col0,
        input_in0_limb_1_col1,
        input_in1_limb_0_col2,
        input_in1_limb_1_col3,
        input_out_limb_0_col4,
        input_out_limb_1_col5,
        carry_lo_bit_col6,
        carry_hi_bit_col7,
    ] = input.try_into().unwrap();
    let u32_add_in0_addr =
        acc.get_preprocessed_column(&PreProcessedColumnId { id: "u32_add_in0_addr".to_owned() });
    let u32_add_in1_addr =
        acc.get_preprocessed_column(&PreProcessedColumnId { id: "u32_add_in1_addr".to_owned() });
    let u32_add_multiplicity = acc
        .get_preprocessed_column(&PreProcessedColumnId { id: "u32_add_multiplicity".to_owned() });
    let u32_add_out_addr =
        acc.get_preprocessed_column(&PreProcessedColumnId { id: "u32_add_out_addr".to_owned() });

    // Use RangeCheck_16.
    let tuple_0 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_in0_limb_0_col0),
    ];
    let numerator_0 = eval!(context, 1);
    acc.add_to_relation(context, numerator_0, tuple_0);

    // Use RangeCheck_16.
    let tuple_1 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_in0_limb_1_col1),
    ];
    let numerator_1 = eval!(context, 1);
    acc.add_to_relation(context, numerator_1, tuple_1);

    // Use RangeCheck_16.
    let tuple_2 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_in1_limb_0_col2),
    ];
    let numerator_2 = eval!(context, 1);
    acc.add_to_relation(context, numerator_2, tuple_2);

    // Use RangeCheck_16.
    let tuple_3 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_in1_limb_1_col3),
    ];
    let numerator_3 = eval!(context, 1);
    acc.add_to_relation(context, numerator_3, tuple_3);

    // Use RangeCheck_16.
    let tuple_4 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_out_limb_0_col4),
    ];
    let numerator_4 = eval!(context, 1);
    acc.add_to_relation(context, numerator_4, tuple_4);

    // Use RangeCheck_16.
    let tuple_5 = &[
        context.constant(relations::RANGE_CHECK_16_RELATION_ID.into()),
        eval!(context, input_out_limb_1_col5),
    ];
    let numerator_5 = eval!(context, 1);
    acc.add_to_relation(context, numerator_5, tuple_5);

    // bit is 0 or 1.
    let constraint_6_value = eval!(context, (carry_lo_bit_col6) * ((carry_lo_bit_col6) - (1)));
    acc.add_constraint(context, constraint_6_value);

    // sum low equation.
    let constraint_7_value = eval!(
        context,
        (((input_in0_limb_0_col0) + (input_in1_limb_0_col2)) - (input_out_limb_0_col4))
            - ((65536) * (carry_lo_bit_col6))
    );
    acc.add_constraint(context, constraint_7_value);

    // bit is 0 or 1.
    let constraint_8_value = eval!(context, (carry_hi_bit_col7) * ((carry_hi_bit_col7) - (1)));
    acc.add_constraint(context, constraint_8_value);

    // sum high equation.
    let constraint_9_value = eval!(
        context,
        ((((input_in0_limb_1_col1) + (input_in1_limb_1_col3)) + (carry_lo_bit_col6))
            - (input_out_limb_1_col5))
            - ((65536) * (carry_hi_bit_col7))
    );
    acc.add_constraint(context, constraint_9_value);

    // Use Gate.
    let tuple_10 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, u32_add_in0_addr),
        eval!(context, input_in0_limb_0_col0),
        eval!(context, input_in0_limb_1_col1),
    ];
    let numerator_10 = eval!(context, 1);
    acc.add_to_relation(context, numerator_10, tuple_10);

    // Use Gate.
    let tuple_11 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, u32_add_in1_addr),
        eval!(context, input_in1_limb_0_col2),
        eval!(context, input_in1_limb_1_col3),
    ];
    let numerator_11 = eval!(context, 1);
    acc.add_to_relation(context, numerator_11, tuple_11);

    // Yield Gate.
    let tuple_12 = &[
        context.constant(relations::GATE_RELATION_ID.into()),
        eval!(context, u32_add_out_addr),
        eval!(context, input_out_limb_0_col4),
        eval!(context, input_out_limb_1_col5),
    ];
    let numerator_12 = eval!(context, -(u32_add_multiplicity));
    acc.add_to_relation(context, numerator_12, tuple_12);
}

pub struct Component {}
impl<Value: IValue> CircuitEval<Value> for Component {
    fn name(&self) -> String {
        "u_32_add".to_string()
    }

    fn evaluate(
        &self,
        context: &mut Context<Value>,
        component_data: &dyn ComponentDataTrait<Value>,
        acc: &mut CompositionConstraintAccumulator,
    ) {
        accumulate_constraints(component_data.trace_columns(), context, component_data, acc);
    }

    fn trace_columns(&self) -> usize {
        N_TRACE_COLUMNS
    }

    fn interaction_columns(&self) -> usize {
        N_INTERACTION_COLUMNS
    }

    fn relation_uses_per_row(&self) -> &[RelationUse] {
        &RELATION_USES_PER_ROW
    }

    fn log_size(
        &self,
        preprocessed_column_log_sizes: &OrderedHashMap<PreProcessedColumnId, u32>,
    ) -> Option<u32> {
        Some(
            *preprocessed_column_log_sizes
                .get(&PreProcessedColumnId { id: "u32_add_in0_addr".to_string() })
                .unwrap(),
        )
    }
}
#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use circuits::context::Context;
    use circuits::ivalue::qm31_from_u32s;
    use circuits_stark_verifier::constraint_eval::*;
    use circuits_stark_verifier::test_utils::TestComponentData;
    use stwo::core::fields::qm31::QM31;

    use super::Component;
    #[allow(unused_imports)]
    use crate::components::prelude::PreProcessedColumnId;
    use crate::sample_evaluations_test_data::*;

    #[test]
    fn test_evaluation_result() {
        let component = Component {};
        let mut context: Context<QM31> = Default::default();
        context.enable_assert_eq_on_eval();
        let trace_columns = [
            qm31_from_u32s(1659099300, 905558730, 651199673, 1375009625),
            qm31_from_u32s(1591990121, 771341002, 584090809, 1375009625),
            qm31_from_u32s(1793317658, 1173994186, 785417401, 1375009625),
            qm31_from_u32s(1726208479, 1039776458, 718308537, 1375009625),
            qm31_from_u32s(1390662584, 368687818, 382764217, 1375009625),
            qm31_from_u32s(1323553405, 234470090, 315655353, 1375009625),
            qm31_from_u32s(1524880942, 637123274, 516981945, 1375009625),
            qm31_from_u32s(1457771763, 502905546, 449873081, 1375009625),
        ];
        let interaction_columns = [
            qm31_from_u32s(1005168032, 79980996, 1847888101, 1941984119),
            qm31_from_u32s(1072277211, 214198724, 1914996965, 1941984119),
            qm31_from_u32s(1139386390, 348416452, 1982105829, 1941984119),
            qm31_from_u32s(1206495569, 482634180, 2049214693, 1941984119),
            qm31_from_u32s(736731316, 1690593731, 1579452644, 1941984119),
        ];
        let component_data = TestComponentData::from_values(
            &mut context,
            &trace_columns,
            &interaction_columns,
            qm31_from_u32s(1115374022, 1127856551, 489657863, 643630026),
            32768,
        );
        let random_coeff =
            context.new_var(qm31_from_u32s(474642921, 876336632, 1911695779, 974600512));
        let interaction_elements = [
            context.new_var(qm31_from_u32s(445623802, 202571636, 1360224996, 131355117)),
            context.new_var(qm31_from_u32s(476823935, 939223384, 62486082, 122423602)),
        ];
        let preprocessed_columns = HashMap::from([
            (
                PreProcessedColumnId { id: "u32_add_in0_addr".to_owned() },
                context.constant(qm31_from_u32s(944298529, 348242909, 222024176, 557677855)),
            ),
            (
                PreProcessedColumnId { id: "u32_add_in1_addr".to_owned() },
                context.constant(qm31_from_u32s(2109101421, 800668150, 1211974845, 1066618378)),
            ),
            (
                PreProcessedColumnId { id: "u32_add_out_addr".to_owned() },
                context.constant(qm31_from_u32s(1081842322, 1617380146, 1154305212, 1472417954)),
            ),
            (
                PreProcessedColumnId { id: "u32_add_multiplicity".to_owned() },
                context.constant(qm31_from_u32s(1093089290, 525413034, 4487975, 6340345)),
            ),
        ]);
        let public_params = HashMap::from([]);
        let mut accumulator = CompositionConstraintAccumulator::new(
            &mut context,
            preprocessed_columns,
            public_params,
            random_coeff,
            interaction_elements,
        );
        component.evaluate(&mut context, &component_data, &mut accumulator);
        let claimed_sum =
            context.new_var(qm31_from_u32s(1398335417, 314974026, 1722107152, 821933968));
        accumulator.finalize_logup_in_pairs(
            &mut context,
            <TestComponentData as ComponentDataTrait<QM31>>::interaction_columns(&component_data),
            &component_data,
            claimed_sum,
        );

        let result = accumulator.finalize();
        let result_value = context.get(result);
        assert_eq!(result_value, U_32_ADD_SAMPLE_EVAL_RESULT)
    }
}
