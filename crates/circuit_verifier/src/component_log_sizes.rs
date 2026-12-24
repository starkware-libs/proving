use circuit_common::finalize::ComponentSizes;
use itertools::Itertools;

use crate::circuit_components::ComponentId;

#[cfg(test)]
#[path = "component_log_sizes_test.rs"]
mod test;

/// The components present in a circuit, each with its trace log size: the circuit's declared
/// component set.
///
/// Invariants: the ids are in canonical (`ComponentId`) order, without duplicates, and every
/// mandatory id (see [`ComponentId::is_optional`]) is present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComponentLogSizes(Vec<(ComponentId, u32)>);

impl ComponentLogSizes {
    /// The component set with the given log sizes. Panics if the invariants of
    /// [`ComponentLogSizes`] do not hold.
    pub fn new(component_log_sizes: Vec<(ComponentId, u32)>) -> Self {
        assert!(
            component_log_sizes.iter().tuple_windows().all(|((a, _), (b, _))| a < b),
            "component ids must be in canonical order, without duplicates"
        );
        for id in ComponentId::ALL.into_iter().filter(|id| !id.is_optional()) {
            assert!(
                component_log_sizes.iter().any(|(present, _)| *present == id),
                "mandatory component {} is missing",
                id.name()
            );
        }
        Self(component_log_sizes)
    }

    /// The component set of a circuit whose components are padded to `padded_sizes` (powers of
    /// two): the sized components take their log sizes from `padded_sizes`, the components of
    /// fixed size from [`ComponentId::fixed_log_size`]. An optional component is present iff its
    /// padded size is non-zero.
    pub fn from_padded_sizes(padded_sizes: &ComponentSizes) -> Self {
        let mut padded_sizes = padded_sizes.clone();
        Self::new(
            ComponentId::ALL
                .into_iter()
                .filter_map(|id| {
                    if let Some(log_size) = id.fixed_log_size() {
                        return Some((id, log_size));
                    }
                    let size = *padded_size_mut(&mut padded_sizes, id);
                    // An optional component with no rows is absent.
                    if size == 0 && id.is_optional() {
                        return None;
                    }
                    assert!(size.is_power_of_two(), "padded size {size} is not a power of two");
                    Some((id, size.ilog2()))
                })
                .collect(),
        )
    }

    /// The padded sizes of the sized components, the inverse of [`Self::from_padded_sizes`]: 0
    /// rows for an absent optional component.
    pub fn to_padded_sizes(&self) -> ComponentSizes {
        let mut padded_sizes = ComponentSizes::default();
        for (id, log_size) in self.iter().filter(|(id, _)| id.fixed_log_size().is_none()) {
            *padded_size_mut(&mut padded_sizes, id) = 1 << log_size;
        }
        padded_sizes
    }

    /// The present component ids, in canonical order.
    pub fn ids(&self) -> impl ExactSizeIterator<Item = ComponentId> + '_ {
        self.0.iter().map(|(id, _)| *id)
    }

    /// The log sizes of the present components, in canonical order.
    pub fn log_sizes(&self) -> impl ExactSizeIterator<Item = u32> + '_ {
        self.0.iter().map(|(_, log_size)| *log_size)
    }

    /// The present components with their log sizes, in canonical order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (ComponentId, u32)> + '_ {
        self.0.iter().copied()
    }

    /// The log size of component `id`, or `None` if it is absent.
    pub fn get(&self, id: ComponentId) -> Option<u32> {
        self.0.iter().find(|(present, _)| *present == id).map(|(_, log_size)| *log_size)
    }

    /// Whether component `id` is present.
    pub fn contains(&self, id: ComponentId) -> bool {
        self.get(id).is_some()
    }

    /// The number of present components.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether no component is present (never, since the mandatory components always are).
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The largest log size of a present component: the circuit's trace log size.
    pub fn max_log_size(&self) -> u32 {
        self.log_sizes().max().expect("the mandatory components are present")
    }
}

/// The entry of `padded_sizes` holding the padded size of component `id`, a component without a
/// [`ComponentId::fixed_log_size`].
fn padded_size_mut(padded_sizes: &mut ComponentSizes, id: ComponentId) -> &mut usize {
    match id {
        ComponentId::Eq => &mut padded_sizes.eq,
        ComponentId::Qm31Ops => &mut padded_sizes.qm31_ops,
        ComponentId::TripleXor => &mut padded_sizes.triple_xor,
        ComponentId::M31ToU32 => &mut padded_sizes.m31_to_u32,
        ComponentId::BlakeGGate => &mut padded_sizes.blake_g_gate,
        ComponentId::U32Add => &mut padded_sizes.u32_add,
        ComponentId::Sha256Schedule => &mut padded_sizes.sha256_schedule,
        ComponentId::Sha256Rounds => &mut padded_sizes.sha256_rounds,
        ComponentId::VerifyBitwiseXor8
        | ComponentId::VerifyBitwiseXor12
        | ComponentId::VerifyBitwiseXor4
        | ComponentId::VerifyBitwiseXor7
        | ComponentId::VerifyBitwiseXor9
        | ComponentId::RangeCheck16 => unreachable!("{} has a fixed log size", id.name()),
    }
}
