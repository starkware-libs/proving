use crate::components::*;

/// The number of circuit components the Cairo verifier knows: the mandatory ones,
/// `CAIRO_N_COMPONENTS` of the `circuit-cairo-serialize` crate.
pub const N_COMPONENTS: usize = 11;

/// Holds one `T` per circuit component, in the committed component order — the order in which the
/// prover commits trace/interaction columns and the verifier evaluates constraints. This is the
/// `ComponentId` declaration order of the `circuit-verifier` crate.
#[derive(Copy, Drop, Serde)]
pub struct PerComponent<T> {
    pub eq: T,
    pub qm_31_ops: T,
    pub triple_xor: T,
    pub m_31_to_u_32: T,
    pub blake_g_gate: T,
    pub verify_bitwise_xor_8: T,
    pub verify_bitwise_xor_12: T,
    pub verify_bitwise_xor_4: T,
    pub verify_bitwise_xor_7: T,
    pub verify_bitwise_xor_9: T,
    pub range_check_16: T,
}

#[generate_trait]
pub impl PerComponentImpl<T, +Copy<T>, +Drop<T>> of PerComponentTrait<T> {
    /// Returns the per-component values as a fixed-size array in committed component order.
    fn to_fixed_array(self: @PerComponent<T>) -> [T; N_COMPONENTS] {
        let PerComponent {
            eq,
            qm_31_ops,
            triple_xor,
            m_31_to_u_32,
            blake_g_gate,
            verify_bitwise_xor_8,
            verify_bitwise_xor_12,
            verify_bitwise_xor_4,
            verify_bitwise_xor_7,
            verify_bitwise_xor_9,
            range_check_16,
        } = *self;
        [
            eq, qm_31_ops, triple_xor, m_31_to_u_32, blake_g_gate, verify_bitwise_xor_8,
            verify_bitwise_xor_12, verify_bitwise_xor_4, verify_bitwise_xor_7, verify_bitwise_xor_9,
            range_check_16,
        ]
    }
}

/// Number of trace columns per component.
pub const N_TRACE_COLUMNS_PER_COMPONENT: PerComponent<usize> = PerComponent {
    eq: eq::N_TRACE_COLUMNS,
    qm_31_ops: qm_31_ops::N_TRACE_COLUMNS,
    triple_xor: triple_xor::N_TRACE_COLUMNS,
    m_31_to_u_32: m_31_to_u_32::N_TRACE_COLUMNS,
    blake_g_gate: blake_g_gate::N_TRACE_COLUMNS,
    verify_bitwise_xor_8: verify_bitwise_xor_8::N_TRACE_COLUMNS,
    verify_bitwise_xor_12: verify_bitwise_xor_12::N_TRACE_COLUMNS,
    verify_bitwise_xor_4: verify_bitwise_xor_4::N_TRACE_COLUMNS,
    verify_bitwise_xor_7: verify_bitwise_xor_7::N_TRACE_COLUMNS,
    verify_bitwise_xor_9: verify_bitwise_xor_9::N_TRACE_COLUMNS,
    range_check_16: range_check_16::N_TRACE_COLUMNS,
};

/// Number of interaction columns per component.
pub const N_INTERACTION_COLUMNS_PER_COMPONENT: PerComponent<usize> = PerComponent {
    eq: eq::N_INTERACTION_COLUMNS,
    qm_31_ops: qm_31_ops::N_INTERACTION_COLUMNS,
    triple_xor: triple_xor::N_INTERACTION_COLUMNS,
    m_31_to_u_32: m_31_to_u_32::N_INTERACTION_COLUMNS,
    blake_g_gate: blake_g_gate::N_INTERACTION_COLUMNS,
    verify_bitwise_xor_8: verify_bitwise_xor_8::N_INTERACTION_COLUMNS,
    verify_bitwise_xor_12: verify_bitwise_xor_12::N_INTERACTION_COLUMNS,
    verify_bitwise_xor_4: verify_bitwise_xor_4::N_INTERACTION_COLUMNS,
    verify_bitwise_xor_7: verify_bitwise_xor_7::N_INTERACTION_COLUMNS,
    verify_bitwise_xor_9: verify_bitwise_xor_9::N_INTERACTION_COLUMNS,
    range_check_16: range_check_16::N_INTERACTION_COLUMNS,
};
