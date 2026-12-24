//! Owned mirror structs for Cairo `CircuitClaim` and `CircuitInteractionClaim`.
//!
//! These mirror the structs in
//! `stwo-cairo/stwo_cairo_verifier/crates/circuit_air/src/claims.cairo`. The Cairo `Serde`
//! derive serializes a struct by emitting each field in declaration order, and a fixed-size
//! sequence as the bare concatenation of its elements (no length prefix); the layout here MUST
//! match the Cairo side exactly. For `CairoCircuitClaim`, components with empty `Claim {}` on the
//! Cairo side (fixed-size LOG_SIZE constants) contribute no fields. `CairoCircuitInteractionClaim`
//! carries the claimed sums in `ComponentId` order, so the Cairo side must consume them
//! in that same order.
//!
//! Both `CairoSerialize` and `CairoDeserialize` are derived, giving symmetric serde so
//! these types can round-trip in tests.

use circuit_verifier::circuit_claim::{CircuitClaim, CircuitInteractionClaim};
use circuit_verifier::circuit_components::{ComponentId, N_MANDATORY_COMPONENTS};
use circuit_verifier::component_log_sizes::ComponentLogSizes;
use stwo::core::fields::qm31::QM31;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo_cairo_serialize::{CairoDeserialize, CairoSerialize};

/// Mirror of Cairo `CircuitClaim`.
///
/// Cairo layout:
/// - `output_digest: Box<[u32; 8]>` (a [`Blake2sHash`] serializes as its eight little-endian `u32`
///   words)
#[derive(Clone, Debug, PartialEq, Eq, CairoSerialize, CairoDeserialize)]
pub struct CairoCircuitClaim {
    /// The circuit's output: the unreduced 256-bit digest, one 32-bit word per reserved wire; the
    /// [`Blake2sHash`] is only its 32-byte container. The circuit carries each word as a QM31 wire
    /// value `(low_u16, high_u16, 0, 0)`; the Cairo verifier rebuilds that encoding where it needs
    /// it.
    pub output_digest: Blake2sHash,
}

impl CairoCircuitClaim {
    pub fn new(claim: &CircuitClaim) -> Self {
        let CircuitClaim { output_digest } = claim;

        Self { output_digest: (*output_digest).into() }
    }
}

/// The number of components the Cairo circuit verifier knows: the mandatory ones, the first
/// `CAIRO_N_COMPONENTS` in `ComponentId` order. The Cairo verifier supports no optional component
/// (SHA-256), so a proof it accepts has none present.
pub const CAIRO_N_COMPONENTS: usize = N_MANDATORY_COMPONENTS;

/// Mirror of Cairo `CircuitInteractionClaim`.
///
/// Holds the claimed sums of the Cairo verifier's components in `ComponentId` order — the same
/// order in which `CircuitInteractionClaim` stores them. A `[QM31; CAIRO_N_COMPONENTS]` serializes
/// via Cairo `Serde` as the bare concatenation of its elements (no length prefix).
#[derive(Clone, Debug, PartialEq, Eq, CairoSerialize, CairoDeserialize)]
pub struct CairoCircuitInteractionClaim {
    pub claimed_sums: [QM31; CAIRO_N_COMPONENTS],
}

impl CairoCircuitInteractionClaim {
    /// The claimed sums of `interaction_claim`, one per id of `component_log_sizes`. The Cairo
    /// verifier knows only the components that are always present, so no optional one may be.
    pub fn new(
        interaction_claim: &CircuitInteractionClaim,
        component_log_sizes: &ComponentLogSizes,
    ) -> Self {
        let CircuitInteractionClaim { claimed_sums } = interaction_claim;
        // Every mandatory id is present, so the ids are the first `CAIRO_N_COMPONENTS` of
        // `ComponentId::ALL` iff no optional component is present.
        assert!(
            component_log_sizes.ids().eq(ComponentId::ALL[..CAIRO_N_COMPONENTS].iter().copied()),
            "the Cairo verifier does not support optional components"
        );

        Self {
            claimed_sums: claimed_sums
                .as_slice()
                .try_into()
                .expect("there is one claimed sum per component"),
        }
    }
}
