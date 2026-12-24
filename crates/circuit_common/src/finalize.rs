use circuits::blake::blake_g_gate;
use circuits::circuit::Circuit;
use circuits::context::{Context, FinalizedContext};
use circuits::eval;
use circuits::ivalue::IValue;
use circuits::sha256::{sha256_rounds, sha256_schedule, u32_add};
use circuits::wrappers::{M31Wrapper, U32Wrapper};

use crate::N_LANES;

fn pad_qm31_ops(context: &mut Context<impl IValue>, target: usize) {
    let qm31_ops_n_rows = context.circuit.n_qm31_ops_rows();
    assert!(qm31_ops_n_rows <= target);
    let one = context.one();
    for _ in qm31_ops_n_rows..target {
        // Use 1 + 1 to work around + zero optimization.
        eval!(context, (one) + (one));
    }
}

fn pad_eq(context: &mut Context<impl IValue>, target: usize) {
    let eq_n_rows = context.circuit.eq.len();
    assert!(eq_n_rows <= target);
    let zero = context.zero();
    for _ in eq_n_rows..target {
        circuits::ops::eq(context, zero, zero);
    }
}

fn pad_triple_xor(context: &mut Context<impl IValue>, target: usize) {
    let n_rows = context.circuit.triple_xor.len();
    assert!(n_rows <= target);
    let zero = U32Wrapper::const_u32(context, 0);
    for _ in n_rows..target {
        circuits::blake::triple_xor(context, zero, zero, zero);
    }
}

fn pad_m31_to_u32(context: &mut Context<impl IValue>, target: usize) {
    let n_rows = context.circuit.m31_to_u32.len();
    assert!(n_rows <= target);
    let zero = M31Wrapper::const_m31(context, 0.into());
    for _ in n_rows..target {
        circuits::blake::m31_to_u32(context, zero);
    }
}

fn pad_blake_g_gate(context: &mut Context<impl IValue>, target: usize) {
    let n_rows = context.circuit.blake_g_gate.len();
    assert!(n_rows <= target);
    let zero = U32Wrapper::const_u32(context, 0);
    for _ in n_rows..target {
        blake_g_gate(context, zero, zero, zero, zero, zero, zero);
    }
}

/// Calls `add_gate` until the component whose row count is `n_rows(circuit)` has `target` rows.
/// Panics if it already has more.
fn pad_with<V: IValue, R>(
    context: &mut Context<V>,
    n_rows: impl Fn(&Circuit) -> usize,
    target: usize,
    mut add_gate: impl FnMut(&mut Context<V>) -> R,
) {
    let n_rows = n_rows(&context.circuit);
    assert!(n_rows <= target);
    for _ in n_rows..target {
        add_gate(context);
    }
}

/// Pads the three SHA-256 components to `targets` with gates whose inputs are all the zero wire.
fn pad_sha256_components(context: &mut Context<impl IValue>, targets: &ComponentSizes) {
    let zero = U32Wrapper::const_u32(context, 0);
    pad_with(context, |c| c.u32_add.len(), targets.u32_add, |ctx| u32_add(ctx, zero, zero));
    pad_with(
        context,
        |c| c.sha256_schedule.len(),
        targets.sha256_schedule,
        |ctx| sha256_schedule(ctx, [zero; 16]),
    );
    pad_with(
        context,
        |c| c.sha256_rounds.len(),
        targets.sha256_rounds,
        |ctx| sha256_rounds(ctx, [zero; 8], [zero; 4], 0),
    );
}

/// Pads the components to the next power of two of each component.
/// Appends gates to the context so that the resulting AIR components have length equal to a power
/// of two. An absent SHA-256 component (0 rows) is not padded and stays at 0 rows.
// TODO(Gali): Have it under a trait.
// TODO(Ilya): Make it pub(crate).
pub fn pad_context(context: &mut FinalizedContext<impl IValue>) {
    // Padding the components to a power of two.
    let padded_sizes = compute_padded_sizes(context);
    pad_to_targets(context, &padded_sizes);
}

/// Pads each component to its target size by appending trivial gates. The target sizes are passed
/// in parameter `targets`. An absent SHA-256 component (target 0) gets no rows.
pub fn pad_to_targets(context: &mut FinalizedContext<impl IValue>, targets: &ComponentSizes) {
    let inner_context = &mut context.context;
    pad_eq(inner_context, targets.eq);
    pad_qm31_ops(inner_context, targets.qm31_ops);
    pad_triple_xor(inner_context, targets.triple_xor);
    pad_m31_to_u32(inner_context, targets.m31_to_u32);
    pad_blake_g_gate(inner_context, targets.blake_g_gate);
    pad_sha256_components(inner_context, targets);
}

/// Helper struct containing the sizes of the AIR components of a circuit.
///
/// The three SHA-256 components (`u32_add`, `sha256_schedule`, `sha256_rounds`) are *optional*:
/// one with 0 rows is absent, with no padding rows, no trace, no preprocessed columns and no claim
/// contribution, so a circuit that hashes no SHA-256 pays nothing for them. The other components
/// are always present, padded to at least [`N_LANES`] rows even when they have no gates.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ComponentSizes {
    pub eq: usize,
    pub qm31_ops: usize,
    pub m31_to_u32: usize,
    pub triple_xor: usize,
    pub blake_g_gate: usize,
    pub u32_add: usize,
    pub sha256_schedule: usize,
    pub sha256_rounds: usize,
}

impl ComponentSizes {
    /// Every component at 0 rows: the base of struct-update literals that set only some sizes.
    pub const ZERO: Self = Self {
        eq: 0,
        qm31_ops: 0,
        m31_to_u32: 0,
        triple_xor: 0,
        blake_g_gate: 0,
        u32_add: 0,
        sha256_schedule: 0,
        sha256_rounds: 0,
    };

    /// Applies `f` to every component's size.
    pub fn map(&self, f: impl Fn(usize) -> usize) -> ComponentSizes {
        ComponentSizes {
            eq: f(self.eq),
            qm31_ops: f(self.qm31_ops),
            m31_to_u32: f(self.m31_to_u32),
            triple_xor: f(self.triple_xor),
            blake_g_gate: f(self.blake_g_gate),
            u32_add: f(self.u32_add),
            sha256_schedule: f(self.sha256_schedule),
            sha256_rounds: f(self.sha256_rounds),
        }
    }

    /// Combines two sets of sizes componentwise with `f`.
    pub fn zip(&self, other: &ComponentSizes, f: impl Fn(usize, usize) -> usize) -> ComponentSizes {
        ComponentSizes {
            eq: f(self.eq, other.eq),
            qm31_ops: f(self.qm31_ops, other.qm31_ops),
            m31_to_u32: f(self.m31_to_u32, other.m31_to_u32),
            triple_xor: f(self.triple_xor, other.triple_xor),
            blake_g_gate: f(self.blake_g_gate, other.blake_g_gate),
            u32_add: f(self.u32_add, other.u32_add),
            sha256_schedule: f(self.sha256_schedule, other.sha256_schedule),
            sha256_rounds: f(self.sha256_rounds, other.sha256_rounds),
        }
    }

    /// The component-wise maximum of two sets of sizes. Padding several circuits to this shared
    /// target is what lets a single AIR verify executions of any of them.
    pub fn elementwise_max(&self, other: &ComponentSizes) -> ComponentSizes {
        self.zip(other, std::cmp::max)
    }
}

// Prints the sizes and the log base 2 rounded up, or "absent" for an absent SHA-256 component.
impl std::fmt::Display for ComponentSizes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&format!(
            "eq={:>2} (log: {}),  qm31_ops={:>2} (log: {}), m31_to_u32={:>2} (log: {}), \
             triple_xor={:>2} (log: {}), blake_g_gate={:>2} (log: {})",
            self.eq,
            self.eq.next_power_of_two().ilog2(),
            self.qm31_ops,
            self.qm31_ops.next_power_of_two().ilog2(),
            self.m31_to_u32,
            self.m31_to_u32.next_power_of_two().ilog2(),
            self.triple_xor,
            self.triple_xor.next_power_of_two().ilog2(),
            self.blake_g_gate,
            self.blake_g_gate.next_power_of_two().ilog2(),
        ))?;
        for (name, size) in [
            ("u32_add", self.u32_add),
            ("sha256_schedule", self.sha256_schedule),
            ("sha256_rounds", self.sha256_rounds),
        ] {
            if size == 0 {
                write!(f, ", {name}=absent")?;
            } else {
                write!(f, ", {name}={size:>2} (log: {})", size.next_power_of_two().ilog2())?;
            }
        }
        Ok(())
    }
}

/// The raw (non-padded) row count of each AIR component, i.e. [`compute_padded_sizes`] before its
/// power-of-two rounding.
pub fn raw_component_sizes(context: &FinalizedContext<impl IValue>) -> ComponentSizes {
    circuit_component_sizes(&context.context.circuit)
}

/// The row count of each AIR component of `circuit`; the padded sizes once `circuit` is padded.
pub fn circuit_component_sizes(circuit: &Circuit) -> ComponentSizes {
    ComponentSizes {
        eq: circuit.eq.len(),
        qm31_ops: circuit.n_qm31_ops_rows(),
        m31_to_u32: circuit.m31_to_u32.len(),
        triple_xor: circuit.triple_xor.len(),
        blake_g_gate: circuit.blake_g_gate.len(),
        u32_add: circuit.u32_add.len(),
        sha256_schedule: circuit.sha256_schedule.len(),
        sha256_rounds: circuit.sha256_rounds.len(),
    }
}

pub fn compute_padded_sizes(context: &FinalizedContext<impl IValue>) -> ComponentSizes {
    padded_sizes(&raw_component_sizes(context))
}

/// Pads every component of `raw` with [`padded_size`], except that an absent SHA-256 component
/// (0 rows) stays at 0 rows.
fn padded_sizes(raw: &ComponentSizes) -> ComponentSizes {
    let padded_sha256_size = |n_rows: usize| if n_rows == 0 { 0 } else { padded_size(n_rows) };
    ComponentSizes {
        u32_add: padded_sha256_size(raw.u32_add),
        sha256_schedule: padded_sha256_size(raw.sha256_schedule),
        sha256_rounds: padded_sha256_size(raw.sha256_rounds),
        ..raw.map(padded_size)
    }
}

pub fn padded_size(n_rows: usize) -> usize {
    std::cmp::max(n_rows.next_power_of_two(), N_LANES)
}

#[cfg(test)]
#[path = "finalize_test.rs"]
pub(crate) mod test;
