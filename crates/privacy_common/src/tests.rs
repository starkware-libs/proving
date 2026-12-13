use circuit_cairo_verifier::all_components::all_components;
use circuit_cairo_verifier::test_utils::{PRIVACY_CAIRO_TRACE_LOG_SIZE, privacy_pcs_config};
use itertools::chain;
use stwo::core::fields::qm31::QM31;

use crate::{get_large_proofs_circuit_registry, get_small_proofs_circuit_registry};

/// Test that the privacy test setup (`privacy_pcs_config` and `PRIVACY_CAIRO_TRACE_LOG_SIZE`) uses
/// the trace size and the FRI parameters of the small proofs registry.
#[test]
fn check_pcs_configs_match_test_setup() {
    let registry = get_small_proofs_circuit_registry();
    let trace_log_size = registry.leaf_verifiers[0].trace_log_size;
    assert_eq!(trace_log_size, PRIVACY_CAIRO_TRACE_LOG_SIZE);
    let circuit_fri_params =
        registry.circuit_proof_configs.values().map(|config| config.fri_params);
    for fri_params in chain!([registry.cairo_prover_params.fri_params], circuit_fri_params) {
        // `privacy_pcs_config` builds its config from the FRI parameters and the trace size alone,
        // so the configs match when the parameters do.
        assert_eq!(
            privacy_pcs_config(trace_log_size, fri_params.log_blowup_factor).fri_params,
            fri_params
        );
    }
}

#[test]
fn check_components() {
    let all_components = all_components::<QM31>();
    for registry in [get_small_proofs_circuit_registry(), get_large_proofs_circuit_registry()] {
        for component_name in &registry.cairo_components {
            assert!(
                all_components.contains_key(component_name.as_str()),
                "Component {component_name} is not in the all_components"
            );
        }
    }
}
