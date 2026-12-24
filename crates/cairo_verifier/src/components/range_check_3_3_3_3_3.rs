// This file was created by the AIR team.

use super::prelude::*;

pub const N_TRACE_COLUMNS: usize = 1;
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
    let [multiplicity_0_col0] = input.try_into().unwrap();
    let range_check_3_3_3_3_3_column_0 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "range_check_3_3_3_3_3_column_0".to_owned(),
    });
    let range_check_3_3_3_3_3_column_1 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "range_check_3_3_3_3_3_column_1".to_owned(),
    });
    let range_check_3_3_3_3_3_column_2 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "range_check_3_3_3_3_3_column_2".to_owned(),
    });
    let range_check_3_3_3_3_3_column_3 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "range_check_3_3_3_3_3_column_3".to_owned(),
    });
    let range_check_3_3_3_3_3_column_4 = acc.get_preprocessed_column(&PreProcessedColumnId {
        id: "range_check_3_3_3_3_3_column_4".to_owned(),
    });

    // Yield RangeCheck_3_3_3_3_3.
    let tuple_0 = &[
        context.constant(relations::RANGE_CHECK_3_3_3_3_3_RELATION_ID.into()),
        eval!(context, range_check_3_3_3_3_3_column_0),
        eval!(context, range_check_3_3_3_3_3_column_1),
        eval!(context, range_check_3_3_3_3_3_column_2),
        eval!(context, range_check_3_3_3_3_3_column_3),
        eval!(context, range_check_3_3_3_3_3_column_4),
    ];
    let numerator_0 = eval!(context, -(multiplicity_0_col0));
    acc.add_to_relation(context, numerator_0, tuple_0);
}

pub struct Component {}
impl<Value: IValue> CircuitEval<Value> for Component {
    fn name(&self) -> String {
        "range_check_3_3_3_3_3".to_string()
    }

    fn evaluate(
        &self,
        context: &mut Context<Value>,
        component_data: &dyn ComponentDataTrait<Value>,
        acc: &mut CompositionConstraintAccumulator,
    ) {
        accumulate_constraints(component_data.trace_columns(), context, component_data, acc);
        // Verify this component has 2 ** 15 rows
        let size_bit = component_data.get_n_instances_bit(context, 15);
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
        Some(15)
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
        let trace_columns = [qm31_from_u32s(1659099300, 905558730, 651199673, 1375009625)];
        let interaction_columns = [qm31_from_u32s(1005168032, 79980996, 1847888101, 1941984119)];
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
                PreProcessedColumnId { id: "range_check_3_3_3_3_3_column_0".to_owned() },
                context.constant(qm31_from_u32s(489832784, 37569125, 1395818842, 1438798122)),
            ),
            (
                PreProcessedColumnId { id: "range_check_3_3_3_3_3_column_1".to_owned() },
                context.constant(qm31_from_u32s(422723605, 2050835044, 1328709977, 1438798122)),
            ),
            (
                PreProcessedColumnId { id: "range_check_3_3_3_3_3_column_2".to_owned() },
                context.constant(qm31_from_u32s(355614426, 1916617316, 1261601113, 1438798122)),
            ),
            (
                PreProcessedColumnId { id: "range_check_3_3_3_3_3_column_3".to_owned() },
                context.constant(qm31_from_u32s(288505247, 1782399588, 1194492249, 1438798122)),
            ),
            (
                PreProcessedColumnId { id: "range_check_3_3_3_3_3_column_4".to_owned() },
                context.constant(qm31_from_u32s(758269500, 574440037, 1664254298, 1438798122)),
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
        assert_eq!(result_value, RANGE_CHECK_3_3_3_3_3_SAMPLE_EVAL_RESULT)
    }
}
