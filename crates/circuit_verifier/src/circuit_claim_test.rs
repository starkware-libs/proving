use circuits::ivalue::NoValue;

use crate::circuit_claim::column_log_sizes_per_tree;
use crate::circuit_components::ComponentId;
use crate::component_log_sizes::ComponentLogSizes;

/// An absent optional component has no trace or interaction column.
#[test]
fn test_column_log_sizes_per_tree_skips_absent_component() {
    let all = ComponentLogSizes::new(ComponentId::ALL.map(|id| (id, 5)).into());
    let [full_trace, full_interaction] = column_log_sizes_per_tree(&all);

    let without_schedule = ComponentLogSizes::new(
        all.iter().filter(|(id, _)| *id != ComponentId::Sha256Schedule).collect(),
    );
    let [trace, interaction] = column_log_sizes_per_tree(&without_schedule);

    let schedule = ComponentId::Sha256Schedule.evaluator::<NoValue>();
    assert!(schedule.trace_columns() > 0);
    assert_eq!(trace.len(), full_trace.len() - schedule.trace_columns());
    assert_eq!(interaction.len(), full_interaction.len() - schedule.interaction_columns());
    assert!(trace.iter().chain(&interaction).all(|&log_size| log_size == 5));
}
