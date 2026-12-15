use starknet_types_core::felt::Felt as FieldElement252;
use stwo::core::fields::m31::BaseField;
use stwo::core::fields::qm31::SecureField;
use stwo::core::fri::{FriLayerProof, FriParams, FriProof};
use stwo::core::pcs::PcsConfig;
use stwo::core::pcs::quotients::CommitmentSchemeProof;
use stwo::core::poly::line::LinePoly;
use stwo::core::proof::StarkProof;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo::core::vcs::poseidon252_hash::Poseidon252Hash;
use stwo::core::vcs_lifted::MerkleHasherLifted;
use stwo::core::vcs_lifted::verifier::MerkleDecommitmentLifted;
// Make derive macro available.
pub use stwo_cairo_serialize_derive::CairoSerialize;

/// Serializes types into a format for deserialization by corresponding types in a Cairo program.
pub trait CairoSerialize {
    fn serialize(&self, output: &mut Vec<FieldElement252>);
}

impl CairoSerialize for u32 {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        output.push((*self).into());
    }
}

impl CairoSerialize for u64 {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        output.push((*self).into());
    }
}

impl CairoSerialize for usize {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        output.push((*self).into());
    }
}

impl CairoSerialize for BaseField {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        output.push(self.0.into());
    }
}

impl CairoSerialize for SecureField {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        output.extend(self.to_m31_array().map(|c| FieldElement252::from(c.0)));
    }
}

impl<H: MerkleHasherLifted> CairoSerialize for MerkleDecommitmentLifted<H>
where
    H::Hash: CairoSerialize,
{
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        let Self { hash_witness } = self;
        hash_witness.serialize(output);
    }
}

impl CairoSerialize for LinePoly {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        (**self).serialize(output);
        output.push((self.len().ilog2()).into());
    }
}

impl<H: MerkleHasherLifted> CairoSerialize for FriLayerProof<H>
where
    H::Hash: CairoSerialize,
{
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        let Self { fri_witness, decommitment, commitment } = self;
        fri_witness.serialize(output);
        decommitment.serialize(output);
        commitment.serialize(output);
    }
}

impl<H: MerkleHasherLifted> CairoSerialize for FriProof<H>
where
    H::Hash: CairoSerialize,
{
<<<<<<< HEAD
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        let Self { first_layer, inner_layers, last_layer_poly, proof_of_work } = self;
||||||| e0035ffc8
    fn serialize(&self, output: &mut Vec<FieldElement>) {
        let Self { first_layer, inner_layers, last_layer_poly, proof_of_work } = self;
=======
    fn serialize(&self, output: &mut Vec<FieldElement>) {
        let Self { first_layer, inner_layers, last_layer_poly, proof_of_work, fold_proofs_of_work } =
            self;
>>>>>>> origin/sharp-8.0
        first_layer.serialize(output);
        inner_layers.serialize(output);
        last_layer_poly.serialize(output);
        proof_of_work.serialize(output);
        fold_proofs_of_work.serialize(output);
    }
}

impl CairoSerialize for FieldElement252 {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        output.push(*self);
    }
}

impl CairoSerialize for FriParams {
<<<<<<< HEAD
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        let Self { pow_bits, log_blowup_factor, log_last_layer_degree_bound, n_queries, fold_step } =
            self;
||||||| e0035ffc8
    fn serialize(&self, output: &mut Vec<FieldElement>) {
        let Self { pow_bits, log_blowup_factor, log_last_layer_degree_bound, n_queries, fold_step } =
            self;
=======
    fn serialize(&self, output: &mut Vec<FieldElement>) {
        let Self {
            pow_bits,
            log_blowup_factor,
            log_last_layer_degree_bound,
            n_queries,
            fold_step,
            fold_pow_bits,
        } = self;
>>>>>>> origin/sharp-8.0
        pow_bits.serialize(output);
        log_blowup_factor.serialize(output);
        log_last_layer_degree_bound.serialize(output);
        n_queries.serialize(output);
        fold_step.serialize(output);
        fold_pow_bits.serialize(output);
    }
}

impl CairoSerialize for PcsConfig {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        // The lifting log sizes are intentionally not serialized: the Cairo verifier
        // recomputes them from `fri_params.log_blowup_factor` and the committed columns'
        // log sizes (see `pcs/verifier.cairo`), so shipping them would be redundant.
        let Self { fri_params, trace_lifting_log_size: _, preprocessed_lifting_log_size: _ } = self;
        fri_params.serialize(output);
    }
}

impl<H: MerkleHasherLifted> CairoSerialize for CommitmentSchemeProof<H>
where
    H::Hash: CairoSerialize,
{
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        let Self {
            config,
            commitments,
            oods_proof_of_work,
            sampled_values,
            decommitments,
            queried_values,
            fri_proof,
        } = self;
        config.serialize(output);
        commitments.serialize(output);
        oods_proof_of_work.serialize(output);
        sampled_values.serialize(output);
        decommitments.serialize(output);
        queried_values.serialize(output);
        fri_proof.serialize(output);
    }
}

impl<H: MerkleHasherLifted> CairoSerialize for StarkProof<H>
where
    H::Hash: CairoSerialize,
{
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        let Self(commitment_scheme_proof) = self;
        commitment_scheme_proof.serialize(output);
    }
}

impl<T: CairoSerialize> CairoSerialize for Option<T> {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        match self {
            Some(v) => {
                output.push(FieldElement252::ZERO);
                v.serialize(output);
            }
            None => output.push(FieldElement252::ONE),
        }
    }
}

impl<T: CairoSerialize> CairoSerialize for [T] {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        output.push(self.len().into());
        self.iter().for_each(|v| v.serialize(output));
    }
}

impl<T: CairoSerialize, const N: usize> CairoSerialize for [T; N] {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        self.iter().for_each(|v| v.serialize(output));
    }
}

impl<T: CairoSerialize> CairoSerialize for Vec<T> {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        (**self).serialize(output);
    }
}

impl<T0: CairoSerialize, T1: CairoSerialize> CairoSerialize for (T0, T1) {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        let (v0, v1) = self;
        v0.serialize(output);
        v1.serialize(output);
    }
}

impl<T0: CairoSerialize, T1: CairoSerialize, T2: CairoSerialize> CairoSerialize for (T0, T1, T2) {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        let (v0, v1, v2) = self;
        v0.serialize(output);
        v1.serialize(output);
        v2.serialize(output);
    }
}

impl CairoSerialize for Blake2sHash {
<<<<<<< HEAD
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        for byte_chunk in self.0.chunks_exact(4) {
            let bytes: [u8; 4] = byte_chunk.try_into().unwrap();
            let v = u32::from_le_bytes(bytes);
||||||| e0035ffc8
    fn serialize(&self, output: &mut Vec<FieldElement>) {
        for byte_chunk in self.0.chunks_exact(4) {
            let bytes: [u8; 4] = byte_chunk.try_into().unwrap();
            let v = u32::from_le_bytes(bytes);
=======
    fn serialize(&self, output: &mut Vec<FieldElement>) {
        for byte_chunk in self.0.as_chunks::<4>().0 {
            let v = u32::from_le_bytes(*byte_chunk);
>>>>>>> origin/sharp-8.0
            CairoSerialize::serialize(&v, output);
        }
    }
}

impl CairoSerialize for Poseidon252Hash {
    fn serialize(&self, output: &mut Vec<FieldElement252>) {
        self.0.serialize(output);
    }
}
