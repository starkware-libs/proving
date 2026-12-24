use circuit_common::finalize::ComponentSizes;
use circuit_common::preprocessed::layout_from_component_sizes;
use circuits::ivalue::NoValue;
use itertools::Itertools;

use super::*;

#[test]
fn test_all_is_in_canonical_order() {
    assert!(ComponentId::ALL.is_sorted());
}

/// Exactly the three SHA-256 components are optional, appended after the eleven components every
/// circuit has; none of them has a fixed size.
#[test]
fn test_only_sha256_components_are_optional() {
    assert_eq!(N_COMPONENTS, 14);
    assert_eq!(
        ComponentId::ALL.map(ComponentId::name)[11..],
        ["u_32_add", "sha_256_schedule", "sha_256_rounds"]
    );
    let optional = ComponentId::ALL.into_iter().filter(|id| id.is_optional()).collect_vec();
    assert_eq!(
        optional,
        [ComponentId::U32Add, ComponentId::Sha256Schedule, ComponentId::Sha256Rounds]
    );
    assert!(optional.iter().all(|id| id.fixed_log_size().is_none()));
}

/// Each component's evaluator is the one named after it.
#[test]
fn test_evaluator_matches_id() {
    for id in ComponentId::ALL {
        assert_eq!(id.evaluator::<NoValue>().name(), id.name());
    }
}

/// `fixed_log_size` agrees with what each evaluator reports on a padded layout, and is set exactly
/// for the components whose size does not depend on the circuit. Every variable-size component gets
/// a distinct size, so an evaluator that reads another component's column fails the check.
#[test]
fn test_fixed_log_size_matches_evaluator() {
    // The log size of each variable-size component, `shift` above its distinct base size.
    let variable_log_size = |id: ComponentId, shift: u32| -> Option<u32> {
        let base = match id {
            ComponentId::Eq => 4,
            ComponentId::Qm31Ops => 5,
            ComponentId::M31ToU32 => 6,
            ComponentId::TripleXor => 7,
            ComponentId::BlakeGGate => 8,
            ComponentId::U32Add => 9,
            ComponentId::Sha256Schedule => 10,
            ComponentId::Sha256Rounds => 11,
            _ => return None,
        };
        Some(base + shift)
    };
    let sizes = |shift: u32| {
        let size = |id| 1 << variable_log_size(id, shift).unwrap();
        ComponentSizes {
            eq: size(ComponentId::Eq),
            qm31_ops: size(ComponentId::Qm31Ops),
            m31_to_u32: size(ComponentId::M31ToU32),
            triple_xor: size(ComponentId::TripleXor),
            blake_g_gate: size(ComponentId::BlakeGGate),
            u32_add: size(ComponentId::U32Add),
            sha256_schedule: size(ComponentId::Sha256Schedule),
            sha256_rounds: size(ComponentId::Sha256Rounds),
        }
    };
    let (small, large) =
        (layout_from_component_sizes(&sizes(0)), layout_from_component_sizes(&sizes(1)));
    for id in ComponentId::ALL {
        let evaluator = id.evaluator::<NoValue>();
        let (on_small, on_large) = (evaluator.log_size(&small), evaluator.log_size(&large));
        match id.fixed_log_size() {
            Some(log_size) => {
                assert_eq!(variable_log_size(id, 0), None, "{}", id.name());
                assert_eq!(on_small, Some(log_size), "{}", id.name());
                assert_eq!(on_large, Some(log_size), "{}", id.name());
            }
            None => {
                assert_eq!(on_small, variable_log_size(id, 0), "{}", id.name());
                assert_eq!(on_large, variable_log_size(id, 1), "{}", id.name());
                assert!(on_small.is_some(), "{}", id.name());
            }
        }
    }
}
