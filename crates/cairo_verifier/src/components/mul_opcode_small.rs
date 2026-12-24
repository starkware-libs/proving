// This file was created by the AIR team.

use super::prelude::*;

pub const N_TRACE_COLUMNS: usize = 37;
pub const N_INTERACTION_COLUMNS: usize = 24;

pub const RELATION_USES_PER_ROW: [RelationUse; 5] = [
    RelationUse { relation_id: "MemoryAddressToId", uses: 3 },
    RelationUse { relation_id: "MemoryIdToBig", uses: 3 },
    RelationUse { relation_id: "Opcodes", uses: 1 },
    RelationUse { relation_id: "RangeCheck_11", uses: 3 },
    RelationUse { relation_id: "VerifyInstruction", uses: 1 },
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
        enabler_col0,
        input_pc_col1,
        input_ap_col2,
        input_fp_col3,
        offset0_col4,
        offset1_col5,
        offset2_col6,
        dst_base_fp_col7,
        op0_base_fp_col8,
        op1_imm_col9,
        op1_base_fp_col10,
        ap_update_add_1_col11,
        mem_dst_base_col12,
        mem0_base_col13,
        mem1_base_col14,
        dst_id_col15,
        dst_limb_0_col16,
        dst_limb_1_col17,
        dst_limb_2_col18,
        dst_limb_3_col19,
        dst_limb_4_col20,
        dst_limb_5_col21,
        dst_limb_6_col22,
        dst_limb_7_col23,
        op0_id_col24,
        op0_limb_0_col25,
        op0_limb_1_col26,
        op0_limb_2_col27,
        op0_limb_3_col28,
        op1_id_col29,
        op1_limb_0_col30,
        op1_limb_1_col31,
        op1_limb_2_col32,
        op1_limb_3_col33,
        carry_1_col34,
        carry_3_col35,
        carry_5_col36,
    ] = input.try_into().unwrap();

    // Enabler is a bit.
    let constraint_0_value = eval!(context, ((enabler_col0) * (enabler_col0)) - (enabler_col0));
    acc.add_constraint(context, constraint_0_value);

    let [
        decode_instruction_c630b_output_tmp_3c8b0_11_offset0,
        decode_instruction_c630b_output_tmp_3c8b0_11_offset1,
        decode_instruction_c630b_output_tmp_3c8b0_11_offset2,
        decode_instruction_c630b_output_tmp_3c8b0_11_op1_base_ap,
    ] = decode_instruction_c630b::accumulate_constraints(
        &[
            eval!(context, input_pc_col1),
            eval!(context, enabler_col0),
            eval!(context, offset0_col4),
            eval!(context, offset1_col5),
            eval!(context, offset2_col6),
            eval!(context, dst_base_fp_col7),
            eval!(context, op0_base_fp_col8),
            eval!(context, op1_imm_col9),
            eval!(context, op1_base_fp_col10),
            eval!(context, ap_update_add_1_col11),
        ],
        context,
        component_data,
        acc,
    )
    .try_into()
    .unwrap();

    // if imm then offset2 is 1.
    let constraint_2_value = eval!(
        context,
        (op1_imm_col9) * ((1) - (decode_instruction_c630b_output_tmp_3c8b0_11_offset2))
    );
    acc.add_constraint(context, constraint_2_value);

    // mem_dst_base.
    let constraint_3_value = eval!(
        context,
        (mem_dst_base_col12)
            - (((dst_base_fp_col7) * (input_fp_col3))
                + (((1) - (dst_base_fp_col7)) * (input_ap_col2)))
    );
    acc.add_constraint(context, constraint_3_value);

    // mem0_base.
    let constraint_4_value = eval!(
        context,
        (mem0_base_col13)
            - (((op0_base_fp_col8) * (input_fp_col3))
                + (((1) - (op0_base_fp_col8)) * (input_ap_col2)))
    );
    acc.add_constraint(context, constraint_4_value);

    // mem1_base.
    let constraint_5_value = eval!(
        context,
        (mem1_base_col14)
            - ((((op1_imm_col9) * (input_pc_col1)) + ((op1_base_fp_col10) * (input_fp_col3)))
                + ((decode_instruction_c630b_output_tmp_3c8b0_11_op1_base_ap) * (input_ap_col2)))
    );
    acc.add_constraint(context, constraint_5_value);

    read_positive_num_bits_72::accumulate_constraints(
        &[
            eval!(
                context,
                (mem_dst_base_col12) + (decode_instruction_c630b_output_tmp_3c8b0_11_offset0)
            ),
            eval!(context, enabler_col0),
            eval!(context, dst_id_col15),
            eval!(context, dst_limb_0_col16),
            eval!(context, dst_limb_1_col17),
            eval!(context, dst_limb_2_col18),
            eval!(context, dst_limb_3_col19),
            eval!(context, dst_limb_4_col20),
            eval!(context, dst_limb_5_col21),
            eval!(context, dst_limb_6_col22),
            eval!(context, dst_limb_7_col23),
        ],
        context,
        component_data,
        acc,
    );

    read_positive_num_bits_36::accumulate_constraints(
        &[
            eval!(
                context,
                (mem0_base_col13) + (decode_instruction_c630b_output_tmp_3c8b0_11_offset1)
            ),
            eval!(context, enabler_col0),
            eval!(context, op0_id_col24),
            eval!(context, op0_limb_0_col25),
            eval!(context, op0_limb_1_col26),
            eval!(context, op0_limb_2_col27),
            eval!(context, op0_limb_3_col28),
        ],
        context,
        component_data,
        acc,
    );

    read_positive_num_bits_36::accumulate_constraints(
        &[
            eval!(
                context,
                (mem1_base_col14) + (decode_instruction_c630b_output_tmp_3c8b0_11_offset2)
            ),
            eval!(context, enabler_col0),
            eval!(context, op1_id_col29),
            eval!(context, op1_limb_0_col30),
            eval!(context, op1_limb_1_col31),
            eval!(context, op1_limb_2_col32),
            eval!(context, op1_limb_3_col33),
        ],
        context,
        component_data,
        acc,
    );

    verify_mul_small::accumulate_constraints(
        &[
            eval!(context, op0_limb_0_col25),
            eval!(context, op0_limb_1_col26),
            eval!(context, op0_limb_2_col27),
            eval!(context, op0_limb_3_col28),
            eval!(context, op1_limb_0_col30),
            eval!(context, op1_limb_1_col31),
            eval!(context, op1_limb_2_col32),
            eval!(context, op1_limb_3_col33),
            eval!(context, dst_limb_0_col16),
            eval!(context, dst_limb_1_col17),
            eval!(context, dst_limb_2_col18),
            eval!(context, dst_limb_3_col19),
            eval!(context, dst_limb_4_col20),
            eval!(context, dst_limb_5_col21),
            eval!(context, dst_limb_6_col22),
            eval!(context, dst_limb_7_col23),
            eval!(context, enabler_col0),
            eval!(context, carry_1_col34),
            eval!(context, carry_3_col35),
            eval!(context, carry_5_col36),
        ],
        context,
        component_data,
        acc,
    );

    // Use Opcodes.
    let tuple_10 = &[
        context.constant(relations::OPCODES_RELATION_ID.into()),
        eval!(context, input_pc_col1),
        eval!(context, input_ap_col2),
        eval!(context, input_fp_col3),
    ];
    let numerator_10 = eval!(context, enabler_col0);
    acc.add_to_relation(context, numerator_10, tuple_10);

    // Yield Opcodes.
    let tuple_11 = &[
        context.constant(relations::OPCODES_RELATION_ID.into()),
        eval!(context, ((input_pc_col1) + (1)) + (op1_imm_col9)),
        eval!(context, (input_ap_col2) + (ap_update_add_1_col11)),
        eval!(context, input_fp_col3),
    ];
    let numerator_11 = eval!(context, -(enabler_col0));
    acc.add_to_relation(context, numerator_11, tuple_11);
}

pub struct Component {}
impl<Value: IValue> CircuitEval<Value> for Component {
    fn name(&self) -> String {
        "mul_opcode_small".to_string()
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
            qm31_from_u32s(1785226588, 510860387, 1992127319, 343880121),
            qm31_from_u32s(1315462335, 1718819938, 1522365270, 343880121),
            qm31_from_u32s(1382571514, 1853037666, 1589474134, 343880121),
            qm31_from_u32s(1986820986, 913513739, 45970432, 343880178),
            qm31_from_u32s(1919711807, 779296011, 2126345215, 343880177),
            qm31_from_u32s(2121039344, 1181949195, 180188160, 343880178),
            qm31_from_u32s(2053930165, 1047731467, 113079296, 343880178),
            qm31_from_u32s(1718384270, 376642827, 1925018623, 343880177),
            qm31_from_u32s(1651275091, 242425099, 1857909759, 343880177),
            qm31_from_u32s(1852602628, 645078283, 2059236351, 343880177),
            qm31_from_u32s(1785493449, 510860555, 1992127487, 343880177),
            qm31_from_u32s(1449947554, 1987255562, 1656583166, 343880177),
            qm31_from_u32s(1382838375, 1853037834, 1589474302, 343880177),
            qm31_from_u32s(510356977, 108207322, 717059022, 343880161),
            qm31_from_u32s(577466156, 242425050, 784167886, 343880161),
            qm31_from_u32s(376138619, 1987255513, 582841293, 343880161),
            qm31_from_u32s(443247798, 2121473241, 649950157, 343880161),
            qm31_from_u32s(778793693, 645078234, 985494478, 343880161),
            qm31_from_u32s(845902872, 779295962, 1052603342, 343880161),
            qm31_from_u32s(644575335, 376642778, 851276750, 343880161),
        ];
        let interaction_columns = [
            qm31_from_u32s(1005168032, 79980996, 1847888101, 1941984119),
            qm31_from_u32s(1072277211, 214198724, 1914996965, 1941984119),
            qm31_from_u32s(1139386390, 348416452, 1982105829, 1941984119),
            qm31_from_u32s(1206495569, 482634180, 2049214693, 1941984119),
            qm31_from_u32s(736731316, 1690593731, 1579452644, 1941984119),
            qm31_from_u32s(803840495, 1824811459, 1646561508, 1941984119),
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
        assert_eq!(result_value, MUL_OPCODE_SMALL_SAMPLE_EVAL_RESULT)
    }
}
