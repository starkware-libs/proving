// This file was created by the AIR team.

use super::prelude::*;

pub const N_TRACE_COLUMNS: usize = 17;
pub const N_INTERACTION_COLUMNS: usize = 12;

pub const RELATION_USES_PER_ROW: [RelationUse; 4] = [
    RelationUse { relation_id: "MemoryAddressToId", uses: 1 },
    RelationUse { relation_id: "MemoryIdToBig", uses: 1 },
    RelationUse { relation_id: "RangeCheck_4_3", uses: 1 },
    RelationUse { relation_id: "RangeCheck_7_2_5", uses: 1 },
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
        multiplicity_0_col0,
        input_pc_col1,
        input_offset0_col2,
        input_offset1_col3,
        input_offset2_col4,
        input_inst_felt5_high_col5,
        input_inst_felt6_col6,
        input_opcode_extension_col7,
        offset0_low_col8,
        offset0_mid_col9,
        offset1_low_col10,
        offset1_mid_col11,
        offset1_high_col12,
        offset2_low_col13,
        offset2_mid_col14,
        offset2_high_col15,
        instruction_id_col16,
    ] = input.try_into().unwrap();

    let [encode_offsets_output_tmp_40a8f_8_limb_1, encode_offsets_output_tmp_40a8f_8_limb_3] =
        encode_offsets::accumulate_constraints(
            &[
                eval!(context, input_offset0_col2),
                eval!(context, input_offset1_col3),
                eval!(context, input_offset2_col4),
                eval!(context, 1),
                eval!(context, offset0_low_col8),
                eval!(context, offset0_mid_col9),
                eval!(context, offset1_low_col10),
                eval!(context, offset1_mid_col11),
                eval!(context, offset1_high_col12),
                eval!(context, offset2_low_col13),
                eval!(context, offset2_mid_col14),
                eval!(context, offset2_high_col15),
            ],
            context,
            component_data,
            acc,
        )
        .try_into()
        .unwrap();

    mem_verify::accumulate_constraints(
        &[
            eval!(context, input_pc_col1),
            eval!(context, offset0_low_col8),
            eval!(context, encode_offsets_output_tmp_40a8f_8_limb_1),
            eval!(context, offset1_mid_col11),
            eval!(context, encode_offsets_output_tmp_40a8f_8_limb_3),
            eval!(context, offset2_mid_col14),
            eval!(context, (offset2_high_col15) + (input_inst_felt5_high_col5)),
            eval!(context, input_inst_felt6_col6),
            eval!(context, input_opcode_extension_col7),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 0),
            eval!(context, 1),
            eval!(context, instruction_id_col16),
        ],
        context,
        component_data,
        acc,
    );

    // Yield VerifyInstruction.
    let tuple_2 = &[
        context.constant(relations::VERIFY_INSTRUCTION_RELATION_ID.into()),
        eval!(context, input_pc_col1),
        eval!(context, input_offset0_col2),
        eval!(context, input_offset1_col3),
        eval!(context, input_offset2_col4),
        eval!(context, input_inst_felt5_high_col5),
        eval!(context, input_inst_felt6_col6),
        eval!(context, input_opcode_extension_col7),
    ];
    let numerator_2 = eval!(context, -(multiplicity_0_col0));
    acc.add_to_relation(context, numerator_2, tuple_2);
}

pub struct Component {}
impl<Value: IValue> CircuitEval<Value> for Component {
    fn name(&self) -> String {
        "verify_instruction".to_string()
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
        _preprocessed_column_log_sizes: &OrderedHashMap<PreProcessedColumnId, u32>,
    ) -> Option<u32> {
        None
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
            qm31_from_u32s(48489085, 1979300555, 1188070585, 1375009625),
            qm31_from_u32s(2128863553, 1845082826, 1120961721, 1375009625),
            qm31_from_u32s(1852335767, 645078115, 2059236183, 343880121),
            qm31_from_u32s(1919444946, 779295843, 2126345047, 343880121),
            qm31_from_u32s(1986554125, 913513571, 45970264, 343880122),
            qm31_from_u32s(2053663304, 1047731299, 113079128, 343880122),
            qm31_from_u32s(1583899051, 108207203, 1790800727, 343880121),
            qm31_from_u32s(1651008230, 242424931, 1857909591, 343880121),
            qm31_from_u32s(1718117409, 376642659, 1925018455, 343880121),
        ];
        let interaction_columns = [
            qm31_from_u32s(1005168032, 79980996, 1847888101, 1941984119),
            qm31_from_u32s(1072277211, 214198724, 1914996965, 1941984119),
            qm31_from_u32s(1139386390, 348416452, 1982105829, 1941984119),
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
        let preprocessed_columns = HashMap::from([]);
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
        assert_eq!(result_value, VERIFY_INSTRUCTION_SAMPLE_EVAL_RESULT)
    }
}
