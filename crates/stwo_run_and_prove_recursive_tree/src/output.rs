//! Writing the two root-layer output files.

use std::borrow::Cow;

use circuit_serialize::serialize::CircuitSerialize;
use leaf_proof_format::PackedNode;

use crate::fold::{LayerEntry, NodeProof, ProofFormat};
use crate::{RecursiveTreeError, RootOutputPaths};

/// Writes the root node's proof and packed tree to `paths` (see [`RootOutputPaths`]).
///
/// Panics if the root's proof is not in `root_proof_format`, the format the fold was asked to
/// prove its root in.
pub fn write_root_outputs(
    root: &LayerEntry,
    root_proof_format: ProofFormat,
    paths: &RootOutputPaths<'_>,
) -> Result<(), RecursiveTreeError> {
    assert_eq!(
        root.proof_data.proof.format(),
        root_proof_format,
        "the fold must prove its root in the requested format"
    );
    let proof_bytes: Cow<'_, [u8]> = match &root.proof_data.proof {
        NodeProof::Circuit(proof) => {
            let mut bytes = Vec::new();
            proof.serialize(&mut bytes);
            Cow::Owned(bytes)
        }
        NodeProof::CairoVerifierJson(json) | NodeProof::PoseidonCairoVerifierJson(json) => {
            Cow::Borrowed(json.as_bytes())
        }
    };
    write_outputs(&proof_bytes, &root.packed_node, paths)
}

/// Writes a proof's bytes and the fold's packed tree to `paths` (see [`RootOutputPaths`]).
pub fn write_outputs(
    proof_bytes: &[u8],
    packed_node: &PackedNode,
    paths: &RootOutputPaths<'_>,
) -> Result<(), RecursiveTreeError> {
    std::fs::write(paths.proof, proof_bytes)
        .map_err(|e| RecursiveTreeError::PathIO(e, paths.proof.to_path_buf()))?;

    std::fs::write(paths.packed_node_tree, serde_json::to_string(packed_node)?)
        .map_err(|e| RecursiveTreeError::PathIO(e, paths.packed_node_tree.to_path_buf()))?;
    Ok(())
}
