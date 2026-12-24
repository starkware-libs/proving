// This file was created by the AIR team.

use super::super::prelude::*;

pub const RELATION_USES_PER_ROW: [RelationUse; 1] =
    [RelationUse { relation_id: "VerifyBitwiseXor_8_B", uses: 1 }];

#[allow(unused_variables)]
#[allow(clippy::large_unopt_stack_frames)]
pub fn accumulate_constraints<Value: IValue>(
    input: &[Var],
    context: &mut Context<Value>,
    component_data: &dyn ComponentDataTrait<Value>,
    acc: &mut CompositionConstraintAccumulator,
) -> Vec<Var> {
    let [
        bitwise_xor_num_bits_8_b_input_limb_0,
        bitwise_xor_num_bits_8_b_input_limb_1,
        enabler,
        xor_col0,
    ] = input.try_into().unwrap();

    // Use VerifyBitwiseXor_8_B.
    let tuple_0 = &[
        context.constant(relations::VERIFY_BITWISE_XOR_8_B_RELATION_ID.into()),
        eval!(context, bitwise_xor_num_bits_8_b_input_limb_0),
        eval!(context, bitwise_xor_num_bits_8_b_input_limb_1),
        eval!(context, xor_col0),
    ];
    let numerator_0 = eval!(context, enabler);
    acc.add_to_relation(context, numerator_0, tuple_0);
    vec![]
}
