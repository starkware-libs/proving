// This file was created by the AIR team.

use super::super::prelude::*;

pub const RELATION_USES_PER_ROW: [RelationUse; 1] =
    [RelationUse { relation_id: "MemoryIdToBig", uses: 1 }];

#[allow(unused_variables)]
#[allow(clippy::large_unopt_stack_frames)]
pub fn accumulate_constraints<Value: IValue>(
    input: &[Var],
    context: &mut Context<Value>,
    component_data: &dyn ComponentDataTrait<Value>,
    acc: &mut CompositionConstraintAccumulator,
) -> Vec<Var> {
    let [
        read_positive_known_id_num_bits_252_input,
        enabler,
        value_limb_0_col0,
        value_limb_1_col1,
        value_limb_2_col2,
        value_limb_3_col3,
        value_limb_4_col4,
        value_limb_5_col5,
        value_limb_6_col6,
        value_limb_7_col7,
        value_limb_8_col8,
        value_limb_9_col9,
        value_limb_10_col10,
        value_limb_11_col11,
        value_limb_12_col12,
        value_limb_13_col13,
        value_limb_14_col14,
        value_limb_15_col15,
        value_limb_16_col16,
        value_limb_17_col17,
        value_limb_18_col18,
        value_limb_19_col19,
        value_limb_20_col20,
        value_limb_21_col21,
        value_limb_22_col22,
        value_limb_23_col23,
        value_limb_24_col24,
        value_limb_25_col25,
        value_limb_26_col26,
        value_limb_27_col27,
    ] = input.try_into().unwrap();

    // Use MemoryIdToBig.
    let tuple_0 = &[
        context.constant(relations::MEMORY_ID_TO_BIG_RELATION_ID.into()),
        eval!(context, read_positive_known_id_num_bits_252_input),
        eval!(context, value_limb_0_col0),
        eval!(context, value_limb_1_col1),
        eval!(context, value_limb_2_col2),
        eval!(context, value_limb_3_col3),
        eval!(context, value_limb_4_col4),
        eval!(context, value_limb_5_col5),
        eval!(context, value_limb_6_col6),
        eval!(context, value_limb_7_col7),
        eval!(context, value_limb_8_col8),
        eval!(context, value_limb_9_col9),
        eval!(context, value_limb_10_col10),
        eval!(context, value_limb_11_col11),
        eval!(context, value_limb_12_col12),
        eval!(context, value_limb_13_col13),
        eval!(context, value_limb_14_col14),
        eval!(context, value_limb_15_col15),
        eval!(context, value_limb_16_col16),
        eval!(context, value_limb_17_col17),
        eval!(context, value_limb_18_col18),
        eval!(context, value_limb_19_col19),
        eval!(context, value_limb_20_col20),
        eval!(context, value_limb_21_col21),
        eval!(context, value_limb_22_col22),
        eval!(context, value_limb_23_col23),
        eval!(context, value_limb_24_col24),
        eval!(context, value_limb_25_col25),
        eval!(context, value_limb_26_col26),
        eval!(context, value_limb_27_col27),
    ];
    let numerator_0 = eval!(context, enabler);
    acc.add_to_relation(context, numerator_0, tuple_0);
    vec![]
}
