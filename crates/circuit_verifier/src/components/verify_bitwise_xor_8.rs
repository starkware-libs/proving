// This file was created by the AIR team.

use super::prelude::*;

pub const N_TRACE_COLUMNS: usize = 2;
pub const N_INTERACTION_COLUMNS: usize = 4;

pub const RELATION_USES_PER_ROW: [RelationUse; 0] = [];

#[allow(unused_variables)]
#[allow(clippy::large_unopt_stack_frames)]
pub fn accumulate_constraints<Value: IValue>(
    input: &[Var],
    context: &mut Context<Value>,
    component_data: &dyn ComponentDataTrait<Value>,
    acc: &mut CompositionConstraintAccumulator,
) {
    let [multiplicity_0_col0, multiplicity_1_col1] = input.try_into().unwrap();
    let bitwise_xor_8_0 =
        acc.get_preprocessed_column(&PreProcessedColumnId { id: "bitwise_xor_8_0".to_owned() });
    let bitwise_xor_8_1 =
        acc.get_preprocessed_column(&PreProcessedColumnId { id: "bitwise_xor_8_1".to_owned() });
    let bitwise_xor_8_2 =
        acc.get_preprocessed_column(&PreProcessedColumnId { id: "bitwise_xor_8_2".to_owned() });

    // Yield VerifyBitwiseXor_8.
    let tuple_0 = &[
        context.constant(relations::VERIFY_BITWISE_XOR_8_RELATION_ID.into()),
        eval!(context, bitwise_xor_8_0),
        eval!(context, bitwise_xor_8_1),
        eval!(context, bitwise_xor_8_2),
    ];
    let numerator_0 = eval!(context, -(multiplicity_0_col0));
    acc.add_to_relation(context, numerator_0, tuple_0);

    // Yield VerifyBitwiseXor_8_B.
    let tuple_1 = &[
        context.constant(relations::VERIFY_BITWISE_XOR_8_B_RELATION_ID.into()),
        eval!(context, bitwise_xor_8_0),
        eval!(context, bitwise_xor_8_1),
        eval!(context, bitwise_xor_8_2),
    ];
    let numerator_1 = eval!(context, -(multiplicity_1_col1));
    acc.add_to_relation(context, numerator_1, tuple_1);
}

pub struct Component {}
impl<Value: IValue> CircuitEval<Value> for Component {
    fn name(&self) -> String {
        "verify_bitwise_xor_8".to_string()
    }

    fn evaluate(
        &self,
        context: &mut Context<Value>,
        component_data: &dyn ComponentDataTrait<Value>,
        acc: &mut CompositionConstraintAccumulator,
    ) {
        accumulate_constraints(component_data.trace_columns(), context, component_data, acc);
        // Verify this component has 2 ** 16 rows
        let size_bit = component_data.get_n_instances_bit(context, 16);
        eq(context, size_bit, context.one());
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
        Some(16)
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
        ];
        let interaction_columns = [qm31_from_u32s(1005168032, 79980996, 1847888101, 1941984119)];
        let component_data = TestComponentData::from_values(
            &mut context,
            &trace_columns,
            &interaction_columns,
            qm31_from_u32s(1115374022, 1127856551, 489657863, 643630026),
            65536,
        );
        let random_coeff =
            context.new_var(qm31_from_u32s(474642921, 876336632, 1911695779, 974600512));
        let interaction_elements = [
            context.new_var(qm31_from_u32s(445623802, 202571636, 1360224996, 131355117)),
            context.new_var(qm31_from_u32s(476823935, 939223384, 62486082, 122423602)),
        ];
        let preprocessed_columns = HashMap::from([
            (
                PreProcessedColumnId { id: "bitwise_xor_8_0".to_owned() },
                context.constant(qm31_from_u32s(1541997479, 760368373, 967211141, 1503140347)),
            ),
            (
                PreProcessedColumnId { id: "bitwise_xor_8_1".to_owned() },
                context.constant(qm31_from_u32s(1609106658, 894586101, 1034320005, 1503140347)),
            ),
            (
                PreProcessedColumnId { id: "bitwise_xor_8_2".to_owned() },
                context.constant(qm31_from_u32s(1407779121, 491932917, 832993413, 1503140347)),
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
        assert_eq!(result_value, VERIFY_BITWISE_XOR_8_SAMPLE_EVAL_RESULT)
    }
}
