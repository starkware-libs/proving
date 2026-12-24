//! End-to-end Cairo serde round-trip — analogous to
//! `circuit_serialize::test::test_serialize_deserialize`. Builds a real circuit prover
//! output, converts it into the Cairo verifier's input format via this crate's
//! `CairoSerialize` impls, deserializes the felt252 stream back via `CairoDeserialize`,
//! and asserts the result equals the original.

use circuit_prover::prover::CircuitProver;
use circuit_verifier::circuit_claim::CircuitInteractionClaim;
use circuit_verifier::circuit_components::ComponentId;
use circuit_verifier::component_log_sizes::ComponentLogSizes;
use circuits::context::Context;
use circuits::hash::HashValue;
use circuits::ivalue::qm31_from_u32s;
use circuits::ops::guess;
use circuits::wrappers::U32Wrapper;
use num_traits::{One, Zero};
use starknet_types_core::felt::Felt as FieldElement252;
use stwo::core::channel::MerkleChannel;
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo::core::vcs_lifted::Hasher;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
use stwo::core::vcs_lifted::merkle_hasher::MerkleHasherLifted;
use stwo::core::vcs_lifted::poseidon252_merkle::Poseidon252MerkleChannel;
use stwo::prover::backend::simd::SimdBackend;
use stwo_cairo_serialize::{CairoDeserialize, CairoSerialize};

use crate::claim::{CAIRO_N_COMPONENTS, CairoCircuitClaim, CairoCircuitInteractionClaim};
use crate::proof::{CairoCircuitProof, CairoStarkProof, prepare_circuit_proof_for_cairo_verifier};

impl<H: MerkleHasherLifted> CairoCircuitProof<H>
where
    H::Hash: CairoSerialize + CairoDeserialize,
{
    /// Reads a proof back from the felt stream written by its `CairoSerialize` impl.
    fn deserialize<'a>(data: &mut impl Iterator<Item = &'a FieldElement252>) -> Self {
        Self {
            claim: CairoDeserialize::deserialize(data),
            interaction_pow_nonce: CairoDeserialize::deserialize(data),
            interaction_claim: CairoDeserialize::deserialize(data),
            stark_proof: CairoStarkProof::deserialize(data),
            channel_salt: CairoDeserialize::deserialize(data),
        }
    }
}

impl<H: MerkleHasherLifted> CairoStarkProof<H>
where
    H::Hash: CairoSerialize + CairoDeserialize,
{
    /// Reads a stark proof back. See [`CairoStarkProof`] on the omitted config.
    fn deserialize<'a>(data: &mut impl Iterator<Item = &'a FieldElement252>) -> Self {
        Self {
            commitments: CairoDeserialize::deserialize(data),
            oods_proof_of_work: CairoDeserialize::deserialize(data),
            sampled_values: CairoDeserialize::deserialize(data),
            decommitments: CairoDeserialize::deserialize(data),
            queried_values: CairoDeserialize::deserialize(data),
            fri_proof: CairoDeserialize::deserialize(data),
        }
    }
}

fn qm31(a: u32, b: u32, c: u32, d: u32) -> QM31 {
    qm31_from_u32s(a, b, c, d)
}

/// Builds a tiny but real circuit assignment so we can run the prover and get a
/// well-formed `CircuitProof` for serde round-trip test. Same shape as the Fibonacci context used
/// in `circuit_prover::test`, just smaller.
fn build_minimal_context() -> Context<QM31> {
    const N: usize = 16;
    let mut ctx = Context::<QM31>::new();
    let (mut a, mut b) = (guess(&mut ctx, QM31::zero()), guess(&mut ctx, QM31::one()));
    // The Cairo verifier's claim holds a fixed-size digest, so emit exactly that many outputs.
    let mut outputs = Vec::with_capacity(N);
    for _ in 2..N {
        (a, b) = (b, circuits::eval!(&mut ctx, (a) + (b)));
        // Fibonacci numbers this small are below 2^16.
        outputs.push(U32Wrapper::new_unsafe(b));
    }
    ctx.set_outputs(&HashValue(*outputs.last_chunk().unwrap()));
    ctx
}

#[test]
fn test_serialize_deserialize_cairo_proof() {
    assert_cairo_proof_round_trips::<Blake2sMerkleChannel>();
}

#[test]
fn test_serialize_deserialize_cairo_proof_poseidon252() {
    assert_cairo_proof_round_trips::<Poseidon252MerkleChannel>();
}

/// Proves the minimal context with `MC` and asserts the Cairo felt stream round-trips: the
/// deserializer must be the inverse of the serializer.
fn assert_cairo_proof_round_trips<MC: MerkleChannel>()
where
    SimdBackend: stwo::prover::backend::BackendForChannel<MC>,
    <MC::H as Hasher>::Hash: CairoSerialize + CairoDeserialize,
{
    let mut ctx = build_minimal_context().finalize(false);
    ctx.validate_circuit();
    let prover = CircuitProver::<MC>::new(&mut ctx, FriParams::test_params());
    let circuit_proof = prover.prove_circuit(ctx.values()).unwrap();

    // Round-trip via the same CairoSerialize / CairoDeserialize implementations the
    // Cairo verifier consumes. We can't compare `CairoCircuitProof` values directly
    // (FriProof / MerkleDecommitmentLifted don't implement `PartialEq`), so we compare
    // re-serialized felts — if the deserializer is the inverse of the serializer, the
    // two byte streams must match.
    let felts = prepare_circuit_proof_for_cairo_verifier(
        circuit_proof,
        &prover.circuit_config().component_log_sizes,
    );
    let mut iter = felts.iter();
    // The format carries no PCS config; see [`CairoStarkProof`].
    let deserialized: CairoCircuitProof<MC::H> = CairoCircuitProof::deserialize(&mut iter);
    assert!(iter.next().is_none(), "trailing data after proof");
    let mut felts_after = Vec::new();
    CairoSerialize::serialize(&deserialized, &mut felts_after);
    assert_eq!(felts, felts_after);
}

#[test]
fn test_serialize_deserialize_claim_and_interaction_claim() {
    // Distinct bytes throughout, so a reordering bug shows up.
    let claim = CairoCircuitClaim { output_digest: Blake2sHash(std::array::from_fn(|i| i as u8)) };
    let interaction = CairoCircuitInteractionClaim {
        claimed_sums: [
            qm31(1, 0, 0, 0),
            qm31(2, 0, 0, 0),
            qm31(3, 0, 0, 0),
            qm31(4, 0, 0, 0),
            qm31(5, 0, 0, 0),
            qm31(6, 0, 0, 0),
            qm31(7, 0, 0, 0),
            qm31(8, 0, 0, 0),
            qm31(9, 0, 0, 0),
            qm31(10, 0, 0, 0),
            qm31(11, 0, 0, 0),
        ],
    };

    // Roundtrip claim
    let mut felts = Vec::new();
    CairoSerialize::serialize(&claim, &mut felts);
    let mut iter = felts.iter();
    let claim_back = CairoCircuitClaim::deserialize(&mut iter);
    assert!(iter.next().is_none());
    assert_eq!(claim, claim_back);

    // Roundtrip interaction_claim
    let mut felts = Vec::new();
    CairoSerialize::serialize(&interaction, &mut felts);
    let mut iter = felts.iter();
    let interaction_back = CairoCircuitInteractionClaim::deserialize(&mut iter);
    assert!(iter.next().is_none());
    assert_eq!(interaction, interaction_back);
}

/// The Cairo verifier's components are exactly the mandatory ones, in canonical order.
#[test]
fn test_cairo_components_are_the_mandatory_ones() {
    let mandatory = ComponentId::ALL.into_iter().filter(|id| !id.is_optional()).collect::<Vec<_>>();
    assert_eq!(mandatory, ComponentId::ALL[..CAIRO_N_COMPONENTS]);
}

/// The Cairo verifier supports no optional component: a claim with one present is rejected.
#[test]
#[should_panic(expected = "the Cairo verifier does not support optional components")]
fn test_cairo_interaction_claim_rejects_optional_component() {
    let component_log_sizes = ComponentLogSizes::new(
        ComponentId::ALL
            .into_iter()
            .filter(|id| !id.is_optional() || *id == ComponentId::U32Add)
            .map(|id| (id, 16))
            .collect(),
    );
    let interaction_claim =
        CircuitInteractionClaim { claimed_sums: vec![QM31::zero(); component_log_sizes.len()] };
    CairoCircuitInteractionClaim::new(&interaction_claim, &component_log_sizes);
}
