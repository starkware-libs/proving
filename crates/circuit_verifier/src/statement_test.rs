use circuit_common::finalize::ComponentSizes;
use circuits::context::TraceContext;
use circuits::ops::Guess;
use circuits_stark_verifier::proof::{ProofConfig, empty_proof};
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;

use super::*;
use crate::circuit_components::{ComponentId, N_COMPONENTS};
use crate::relations::RELATION_NAMES;

/// Check for misspellings of relation names. A misspelling affects the computation in
/// `check_relation_uses` and undercounts relation uses.
#[test]
fn test_regression_relation_ids() {
    for id in ComponentId::ALL {
        let (name, component) = (id.name(), id.evaluator::<QM31>());
        for relation_use in component.relation_uses_per_row() {
            assert!(
                RELATION_NAMES.contains(&relation_use.relation_id),
                "component {name} declares uses of unknown relation {:?}",
                relation_use.relation_id,
            );
        }
    }
}

/// The component sizes of a circuit with every component present.
fn full_sizes() -> ComponentSizes {
    ComponentSizes {
        eq: 1 << 5,
        qm31_ops: 1 << 10,
        m31_to_u32: 1 << 6,
        triple_xor: 1 << 7,
        blake_g_gate: 1 << 8,
        u32_add: 1 << 4,
        sha256_schedule: 1 << 9,
        sha256_rounds: 1 << 11,
    }
}

/// The config of a circuit with the component sizes `sizes`.
fn circuit_config(sizes: &ComponentSizes) -> CircuitConfig {
    CircuitConfig::padded_to(FriParams::new(10, 0, 2, 20, 1, 0), sizes)
}

/// A statement of the circuit with the component sizes `sizes`.
fn statement(context: &mut TraceContext, sizes: &ComponentSizes) -> CircuitStatement<QM31> {
    let preprocessed_root = HashValue::<QM31>::from([0; DIGEST_N_WORDS]).guess(context);
    let output_digest = HashValue::<QM31>::from([0; DIGEST_N_WORDS]).guess(context);
    CircuitStatement::new(context, &circuit_config(sizes), preprocessed_root, output_digest)
}

/// A circuit without SHA-256 gates has the AIR of the eleven mandatory components: the proof
/// config, components and packed log sizes of those eleven only.
#[test]
fn test_circuit_without_sha256_has_the_eleven_component_air() {
    let sizes = ComponentSizes { u32_add: 0, sha256_schedule: 0, sha256_rounds: 0, ..full_sizes() };
    let config = circuit_config(&sizes);
    let mandatory: [ComponentId; 11] = ComponentId::ALL[..11].try_into().unwrap();
    let eleven = mandatory.map(|id| id.evaluator::<QM31>());
    assert!(ComponentId::ALL[..11].iter().all(|id| !id.is_optional()));
    assert_eq!(
        config.proof_config(),
        ProofConfig::new(
            &eleven.each_ref().map(Box::as_ref),
            config.preprocessed_column_log_sizes().len(),
            &config.pcs_config(),
            INTERACTION_POW_BITS,
        )
    );

    let mut context = TraceContext::default();
    let statement = statement(&mut context, &sizes);
    let names = statement.get_components().iter().map(|c| c.name()).collect_vec();
    assert_eq!(names, eleven.iter().map(|c| c.name()).collect_vec());
    assert_eq!(statement.pack_component_log_sizes(&mut context).len(), 11);
}

/// The relation uses per row of the SHA-256 components: `Gate` and `RangeCheck_16` only, no new
/// relation.
#[test]
fn test_sha256_relation_uses() {
    let uses = |id: ComponentId| {
        id.evaluator::<QM31>()
            .relation_uses_per_row()
            .iter()
            .map(|relation_use| (relation_use.relation_id, relation_use.uses))
            .collect_vec()
    };
    assert_eq!(uses(ComponentId::U32Add), [("Gate", 2), ("RangeCheck_16", 6)]);
    assert_eq!(uses(ComponentId::Sha256Schedule), [("Gate", 16), ("RangeCheck_16", 12)]);
    assert_eq!(uses(ComponentId::Sha256Rounds), [("Gate", 12), ("RangeCheck_16", 12)]);
}

/// Every present component, the SHA-256 ones included, reads its declared log size back from the
/// layout derived from the config.
#[test]
fn test_present_sha256_components_read_their_declared_log_sizes() {
    let config = circuit_config(&full_sizes());
    let layout = config.preprocessed_column_log_sizes();
    assert_eq!(config.component_log_sizes.len(), ComponentId::ALL.len());
    for (id, log_size) in config.component_log_sizes.iter() {
        assert_eq!(id.evaluator::<QM31>().log_size(&layout), Some(log_size), "{}", id.name());
    }
    assert_eq!(config.component_log_sizes.get(ComponentId::U32Add), Some(4));
    assert_eq!(config.component_log_sizes.get(ComponentId::Sha256Schedule), Some(9));
    assert_eq!(config.component_log_sizes.get(ComponentId::Sha256Rounds), Some(11));
}

/// An absent component is not part of the verified AIR: the proof config has no shape, columns or
/// claimed sum for it, and the statement neither evaluates nor packs a log size for it. With every
/// component present, the proof config is the one of all the components.
#[test]
fn test_absent_component_is_not_in_the_air() {
    let full = circuit_config(&full_sizes());
    let full_config = full.proof_config();
    assert_eq!(
        full_config,
        ProofConfig::new(
            &ComponentId::ALL.map(|id| id.evaluator::<QM31>()).each_ref().map(Box::as_ref),
            full.preprocessed_column_log_sizes().len(),
            &full.pcs_config(),
            INTERACTION_POW_BITS,
        )
    );

    let sizes = ComponentSizes { sha256_rounds: 0, ..full_sizes() };
    let config = circuit_config(&sizes).proof_config();
    let rounds = ComponentId::Sha256Rounds.evaluator::<QM31>();
    assert_eq!(config.n_components(), N_COMPONENTS - 1);
    assert_eq!(config.n_trace_columns, full_config.n_trace_columns - rounds.trace_columns());
    assert_eq!(
        config.n_interaction_columns,
        full_config.n_interaction_columns - rounds.interaction_columns()
    );
    assert_eq!(empty_proof(&config).claimed_sums.len(), N_COMPONENTS - 1);

    let mut context = TraceContext::default();
    let statement = statement(&mut context, &sizes);
    let names = statement.get_components().iter().map(|c| c.name()).collect_vec();
    assert_eq!(names.len(), N_COMPONENTS - 1);
    assert!(!names.contains(&rounds.name()));
    assert_eq!(statement.pack_component_log_sizes(&mut context).len(), N_COMPONENTS - 1);
}
