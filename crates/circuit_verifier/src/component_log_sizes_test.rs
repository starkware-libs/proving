use circuit_common::preprocessed::layout_from_component_sizes;
use circuits::ivalue::NoValue;
use stwo::core::fri::{FriConfig, FriParams};
use stwo::core::pcs::PcsConfig;

use super::*;
use crate::verify::CircuitConfig;

fn padded_sizes(log_sizes: [u32; 5]) -> ComponentSizes {
    let [eq, qm31_ops, m31_to_u32, triple_xor, blake_g_gate] = log_sizes.map(|log| 1 << log);
    ComponentSizes { eq, qm31_ops, m31_to_u32, triple_xor, blake_g_gate, ..ComponentSizes::ZERO }
}

/// Padded sizes below, between and above the fixed sizes of the table components (8 to 20).
const LOG_SIZES: [[u32; 5]; 3] = [[4, 5, 6, 7, 4], [18, 21, 18, 17, 21], [23, 24, 22, 22, 21]];

#[test]
fn test_from_padded_sizes() {
    let component_log_sizes =
        ComponentLogSizes::from_padded_sizes(&padded_sizes([18, 21, 17, 19, 20]));
    // Without SHA-256 sizes, exactly the mandatory components are present.
    let mandatory = ComponentId::ALL.into_iter().filter(|id| !id.is_optional());
    assert!(component_log_sizes.ids().eq(mandatory.clone()));
    assert_eq!(component_log_sizes.len(), mandatory.count());
    assert_eq!(component_log_sizes.get(ComponentId::Eq), Some(18));
    assert_eq!(component_log_sizes.get(ComponentId::Qm31Ops), Some(21));
    assert_eq!(component_log_sizes.get(ComponentId::M31ToU32), Some(17));
    assert_eq!(component_log_sizes.get(ComponentId::TripleXor), Some(19));
    assert_eq!(component_log_sizes.get(ComponentId::BlakeGGate), Some(20));
    for id in ComponentId::ALL {
        assert_eq!(component_log_sizes.contains(id), !id.is_optional());
        if let Some(fixed_log_size) = id.fixed_log_size() {
            assert_eq!(component_log_sizes.get(id), Some(fixed_log_size));
        }
    }
    assert_eq!(component_log_sizes.max_log_size(), 21);
    assert!(
        component_log_sizes
            .iter()
            .map(|(_, log_size)| log_size)
            .eq(component_log_sizes.log_sizes())
    );
}

/// An optional component is present iff its padded size is non-zero, with the log size of that
/// size.
#[test]
fn test_from_padded_sizes_optional_components() {
    for (u32_add, sha256_schedule, sha256_rounds) in
        [(0, 0, 0), (16, 0, 0), (0, 64, 256), (16, 64, 256)]
    {
        let sizes = ComponentSizes {
            u32_add,
            sha256_schedule,
            sha256_rounds,
            ..padded_sizes([18, 21, 17, 19, 20])
        };
        let component_log_sizes = ComponentLogSizes::from_padded_sizes(&sizes);
        for (id, size) in [
            (ComponentId::U32Add, u32_add),
            (ComponentId::Sha256Schedule, sha256_schedule),
            (ComponentId::Sha256Rounds, sha256_rounds),
        ] {
            let expected = (size != 0).then(|| size.ilog2());
            assert_eq!(component_log_sizes.get(id), expected, "{}", id.name());
        }
        assert!(
            component_log_sizes
                .ids()
                .eq(ComponentId::ALL.into_iter().filter(|id| component_log_sizes.contains(*id)))
        );
        assert_eq!(component_log_sizes.to_padded_sizes(), sizes);
    }
}

#[test]
fn test_padded_sizes_round_trip() {
    for log_sizes in LOG_SIZES {
        let sizes = padded_sizes(log_sizes);
        assert_eq!(ComponentLogSizes::from_padded_sizes(&sizes).to_padded_sizes(), sizes);
        let with_sha256 = ComponentSizes {
            u32_add: 1 << log_sizes[0],
            sha256_schedule: 1 << log_sizes[1],
            sha256_rounds: 1 << log_sizes[2],
            ..sizes
        };
        assert_eq!(
            ComponentLogSizes::from_padded_sizes(&with_sha256).to_padded_sizes(),
            with_sha256
        );
    }
}

#[test]
#[should_panic(expected = "canonical order")]
fn test_new_rejects_out_of_order_ids() {
    let mut component_log_sizes: Vec<_> = ComponentId::ALL.map(|id| (id, 16)).into();
    component_log_sizes.swap(0, 1);
    ComponentLogSizes::new(component_log_sizes);
}

#[test]
#[should_panic(expected = "canonical order")]
fn test_new_rejects_duplicate_ids() {
    let mut component_log_sizes: Vec<_> = ComponentId::ALL.map(|id| (id, 16)).into();
    component_log_sizes.insert(1, (ComponentId::Eq, 16));
    ComponentLogSizes::new(component_log_sizes);
}

#[test]
#[should_panic(expected = "mandatory component")]
fn test_new_rejects_missing_mandatory_id() {
    let component_log_sizes: Vec<_> = ComponentId::ALL
        .into_iter()
        .filter(|id| *id != ComponentId::TripleXor)
        .map(|id| (id, 16))
        .collect();
    ComponentLogSizes::new(component_log_sizes);
}

/// The layout and PCS config derived from a [`CircuitConfig`] equal the ones derived directly from
/// the padded sizes, and every component reads its declared log size back from that layout.
#[test]
fn test_circuit_config_derivations_match_layout_derivations() {
    let fri_params = FriParams::test_params();
    for log_sizes in LOG_SIZES {
        let sizes = padded_sizes(log_sizes);
        let circuit_config = CircuitConfig::padded_to(fri_params, &sizes);
        let layout = layout_from_component_sizes(&sizes);
        let trace_log_size = *layout.values().max().unwrap();
        let pcs_config =
            PcsConfig::from_fri_config(FriConfig { params: fri_params, trace_log_size });
        assert_eq!(circuit_config.preprocessed_column_log_sizes(), layout);
        assert_eq!(circuit_config.pcs_config(), pcs_config);
        for (id, log_size) in circuit_config.component_log_sizes.iter() {
            assert_eq!(
                id.evaluator::<NoValue>().log_size(&layout),
                Some(log_size),
                "{}",
                id.name()
            );
        }
    }
}
