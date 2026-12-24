use circuits::ivalue::IValue;
use circuits_stark_verifier::constraint_eval::CircuitEval;

use crate::components::eq::CircuitEqComponent;
use crate::components::{
    blake_g_gate, m_31_to_u_32, qm_31_ops, range_check_16, sha_256_rounds, sha_256_schedule,
    triple_xor, u_32_add, verify_bitwise_xor_4, verify_bitwise_xor_7, verify_bitwise_xor_8,
    verify_bitwise_xor_9, verify_bitwise_xor_12,
};

#[cfg(test)]
#[path = "circuit_components_test.rs"]
mod test;

macro_rules! define_component_list {
    ($($variant:ident => $field:ident),* $(,)?) => {
        /// Identifies a circuit component. The variant order is the canonical component order: the
        /// order of the components in the trace, in the claimed sums and in the circuit hash.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum ComponentId {
            $($variant),*
        }

        pub const N_COMPONENTS: usize = [$(stringify!($variant)),*].len();

        impl ComponentId {
            /// Every component id, in canonical order.
            pub const ALL: [ComponentId; N_COMPONENTS] = [$(Self::$variant),*];

            /// The canonical name of this component (its evaluator's name), used in error and log
            /// messages.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => stringify!($field)),*
                }
            }
        }
    };
}

define_component_list! {
    Eq => eq,
    Qm31Ops => qm_31_ops,
    TripleXor => triple_xor,
    M31ToU32 => m_31_to_u_32,
    BlakeGGate => blake_g_gate,
    VerifyBitwiseXor8 => verify_bitwise_xor_8,
    VerifyBitwiseXor12 => verify_bitwise_xor_12,
    VerifyBitwiseXor4 => verify_bitwise_xor_4,
    VerifyBitwiseXor7 => verify_bitwise_xor_7,
    VerifyBitwiseXor9 => verify_bitwise_xor_9,
    RangeCheck16 => range_check_16,
    U32Add => u_32_add,
    Sha256Schedule => sha_256_schedule,
    Sha256Rounds => sha_256_rounds,
}

impl ComponentId {
    /// Whether the component may be absent from a circuit: the SHA-256 components, which a circuit
    /// without SHA-256 gates does not have. Every other component is mandatory.
    pub const fn is_optional(self) -> bool {
        match self {
            Self::Eq
            | Self::Qm31Ops
            | Self::TripleXor
            | Self::M31ToU32
            | Self::BlakeGGate
            | Self::VerifyBitwiseXor8
            | Self::VerifyBitwiseXor12
            | Self::VerifyBitwiseXor4
            | Self::VerifyBitwiseXor7
            | Self::VerifyBitwiseXor9
            | Self::RangeCheck16 => false,
            Self::U32Add | Self::Sha256Schedule | Self::Sha256Rounds => true,
        }
    }

    /// The log size of a component whose size does not depend on the circuit (the lookup tables),
    /// or `None` for a component sized by the circuit's gates.
    pub const fn fixed_log_size(self) -> Option<u32> {
        match self {
            Self::Eq
            | Self::Qm31Ops
            | Self::TripleXor
            | Self::M31ToU32
            | Self::BlakeGGate
            | Self::U32Add
            | Self::Sha256Schedule
            | Self::Sha256Rounds => None,
            Self::VerifyBitwiseXor8 => Some(16),
            Self::VerifyBitwiseXor12 => Some(verify_bitwise_xor_12::LOG_SIZE),
            Self::VerifyBitwiseXor4 => Some(8),
            Self::VerifyBitwiseXor7 => Some(14),
            Self::VerifyBitwiseXor9 => Some(18),
            Self::RangeCheck16 => Some(16),
        }
    }

    /// The component's constraint evaluator.
    pub fn evaluator<Value: IValue>(self) -> Box<dyn CircuitEval<Value>> {
        match self {
            Self::Eq => Box::new(CircuitEqComponent {}),
            Self::Qm31Ops => Box::new(qm_31_ops::Component {}),
            Self::TripleXor => Box::new(triple_xor::Component {}),
            Self::M31ToU32 => Box::new(m_31_to_u_32::Component {}),
            Self::BlakeGGate => Box::new(blake_g_gate::Component {}),
            Self::VerifyBitwiseXor8 => Box::new(verify_bitwise_xor_8::Component {}),
            Self::VerifyBitwiseXor12 => Box::new(verify_bitwise_xor_12::Component {}),
            Self::VerifyBitwiseXor4 => Box::new(verify_bitwise_xor_4::Component {}),
            Self::VerifyBitwiseXor7 => Box::new(verify_bitwise_xor_7::Component {}),
            Self::VerifyBitwiseXor9 => Box::new(verify_bitwise_xor_9::Component {}),
            Self::RangeCheck16 => Box::new(range_check_16::Component {}),
            Self::U32Add => Box::new(u_32_add::Component {}),
            Self::Sha256Schedule => Box::new(sha_256_schedule::Component {}),
            Self::Sha256Rounds => Box::new(sha_256_rounds::Component {}),
        }
    }
}

/// The number of mandatory components (see [`ComponentId::is_optional`]).
pub const N_MANDATORY_COMPONENTS: usize = {
    let mut n_mandatory = 0;
    let mut i = 0;
    while i < N_COMPONENTS {
        if !ComponentId::ALL[i].is_optional() {
            n_mandatory += 1;
        }
        i += 1;
    }
    n_mandatory
};
