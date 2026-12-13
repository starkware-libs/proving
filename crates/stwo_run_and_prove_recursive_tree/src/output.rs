//! Writing the two root-layer output files.

use leaf_proof_format::PackedNode;

use crate::fold::{LayerEntry, NodeProof};
use crate::{RecursiveTreeError, RootOutputPaths};

/// Writes the outer tree's root proof and packed tree to `paths`.
///
/// Panics if the root proof is missing the Cairo verifier's JSON arguments.
pub fn write_root_outputs(
    root: &LayerEntry,
    paths: &RootOutputPaths<'_>,
) -> Result<(), RecursiveTreeError> {
    let NodeProof::PoseidonCairoVerifierJson(json) = &root.proof_data.proof else {
        panic!("the outer tree's root must hold the Cairo verifier's JSON arguments");
    };
    write_outputs(json.as_bytes(), &root.packed_node, paths)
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
