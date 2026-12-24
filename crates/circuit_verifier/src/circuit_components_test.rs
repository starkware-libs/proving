use circuit_common::finalize::ComponentSizes;
use circuit_common::preprocessed::layout_from_component_sizes;
use circuits::ivalue::NoValue;

use super::*;

/// The `ComponentId` index of every component.
fn indices() -> PerComponent<usize> {
    PerComponent {
        eq: ComponentId::Eq.idx(),
        qm_31_ops: ComponentId::Qm31Ops.idx(),
        triple_xor: ComponentId::TripleXor.idx(),
        m_31_to_u_32: ComponentId::M31ToU32.idx(),
        blake_g_gate: ComponentId::BlakeGGate.idx(),
        verify_bitwise_xor_8: ComponentId::VerifyBitwiseXor8.idx(),
        verify_bitwise_xor_12: ComponentId::VerifyBitwiseXor12.idx(),
        verify_bitwise_xor_4: ComponentId::VerifyBitwiseXor4.idx(),
        verify_bitwise_xor_7: ComponentId::VerifyBitwiseXor7.idx(),
        verify_bitwise_xor_9: ComponentId::VerifyBitwiseXor9.idx(),
        range_check_16: ComponentId::RangeCheck16.idx(),
    }
}

#[test]
fn test_per_component_helpers_keep_component_id_order() {
    let expected: [usize; N_COMPONENTS] = std::array::from_fn(|i| i);
    assert_eq!(indices().into_array(), expected);

    // `map` visits the components in `ComponentId` order.
    let mut visited = vec![];
    let doubled = indices().map(|idx| {
        visited.push(idx);
        2 * idx
    });
    assert_eq!(visited, expected);
    assert_eq!(doubled.into_array(), expected.map(|idx| 2 * idx));

    assert_eq!(indices().as_ref().map(|idx| *idx), indices());

    let zipped = indices().zip(indices().map(|idx| COMPONENT_NAMES[idx])).into_array();
    assert_eq!(zipped, std::array::from_fn(|i| (i, COMPONENT_NAMES[i])));
}

#[test]
fn test_all_is_in_canonical_order() {
    assert_eq!(ComponentId::ALL.map(ComponentId::name), COMPONENT_NAMES);
    assert_eq!(ComponentId::ALL.map(ComponentId::idx), std::array::from_fn(|i| i));
    assert!(ComponentId::ALL.is_sorted());
}

#[test]
fn test_no_component_is_optional() {
    assert!(ComponentId::ALL.iter().all(|id| !id.is_optional()));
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
