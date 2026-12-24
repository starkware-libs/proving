//! The JSON wire formats of the proving pipeline's binaries: the leaf prover's proof output
//! ([`SerializedLeafProof`]) and the recursive tree prover's packed node tree ([`PackedNode`]).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_with::base64::Base64;
use serde_with::serde_as;
use starknet_types_core::felt::Felt as FieldElement252;

/// The number of little-endian u32 words in a 256-bit digest.
pub const N_DIGEST_WORDS: usize = 8;

/// A 256-bit digest (a Blake2s circuit hash or preprocessed root, or a leaf's Blake2s or Poseidon
/// output digest): eight little-endian u32 words, serialized as an array of `0x`-prefixed hex
/// strings.
///
/// This is also the wire format of the circuit registry's Blake2s digests: leaf-prover output is
/// compared against registry entries, so both use the same representation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DigestHex(pub [u32; N_DIGEST_WORDS]);

impl From<[u8; 32]> for DigestHex {
    fn from(bytes: [u8; 32]) -> Self {
        let mut words = [0u32; N_DIGEST_WORDS];
        for (word, src) in words.iter_mut().zip(bytes.as_chunks::<4>().0) {
            *word = u32::from_le_bytes(*src);
        }
        DigestHex(words)
    }
}

impl Serialize for DigestHex {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.map(|word| format!("{word:#010x}")).serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for DigestHex {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let words: [String; N_DIGEST_WORDS] = Deserialize::deserialize(deserializer)?;
        let mut digest = [0u32; N_DIGEST_WORDS];
        for (out, word) in digest.iter_mut().zip(words) {
            let hex = word.strip_prefix("0x").unwrap_or(&word);
            *out = u32::from_str_radix(hex, 16).map_err(serde::de::Error::custom)?;
        }
        Ok(DigestHex(digest))
    }
}

/// The hash function the leaf bootloader applies to its output preimage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LeafOutputHashType {
    #[serde(alias = "blake", alias = "BLAKE")]
    Blake2s,
    #[serde(alias = "POSEIDON")]
    Poseidon,
}

/// Describes the structure of the output JSON file of the leaf prover.
#[serde_as]
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SerializedLeafProof {
    /// The preprocessed root of the proof of the verifier circuit.
    pub circuit_preprocessed_root: DigestHex,
    /// `blake2s(config_words || preprocessed_root)` (see
    /// `circuit_verifier::circuit_hash::config_words` for the layout): the identity of the
    /// verifier circuit, as mixed into the channel by the prover.
    pub circuit_hash: DigestHex,
    /// The serialized proof of the verifier circuit execution.
    #[serde_as(as = "Base64")]
    pub proof: Vec<u8>,
}

/// The recursive tree prover's nested packed node tree, one `Composite` per verifier node:
///
/// ```text
/// Composite { subtasks: [left, right] }   // a fold: the multiverifier over two children
///   ...
///     Composite { subtasks: [plain] }     // a leaf: the cairo-verifier circuit over one task run
///       └─ Plain { output_preimage }      // terminal: the leaf task's revealed output
/// ```
///
/// The tree carries only data that cannot be recomputed: its consumer (the bootloader's fold tree
/// unpacker) rederives every digest — the leaf's hashed output and each fold's circuit output —
/// bottom-up from the preimages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PackedNode {
    /// A leaf's hashed-output preimage, the task's program hash followed by the task's raw output.
    /// Each felt is a `0x`-prefixed hex string.
    Plain { output_preimage: Vec<FieldElement252> },
    /// A verifier node — a fold over two children, a self-fold over one `Composite` child (the
    /// single-leaf tree's root pass, where the multiverifier verifies the same proof in both
    /// slots), or the leaf circuit over its single `Plain` child. Carries the `circuit_hash` of
    /// this node's proof (a [`DigestHex`]) — the full circuit identity
    /// (`blake2s(log_blowup ‖ component_log_sizes ‖ preprocessed_root)`) that the unpacker mixes
    /// into this node's fold contribution and looks up in its supported trust list. A root proven
    /// with the Poseidon252 channel carries that channel's identity instead, a felt252 as eight
    /// little-endian words, which its consumer holds to the felt in its config.
    Composite { circuit_hash: DigestHex, subtasks: Vec<PackedNode> },
}

impl PackedNode {
    /// A leaf entry: the leaf circuit node over the `Plain` preimage reveal.
    pub fn leaf(circuit_hash: DigestHex, output_preimage: Vec<FieldElement252>) -> Self {
        PackedNode::Composite {
            circuit_hash,
            subtasks: vec![PackedNode::Plain { output_preimage }],
        }
    }

    /// The leaves' preimages in leaf order. A `Composite` over one `Plain` is a leaf, over two
    /// children a fold, and over one `Composite` the single-leaf tree's root self-fold, whose leaf
    /// counts once; any other shape is an error.
    pub fn leaf_preimages(&self) -> Result<Vec<&[FieldElement252]>, String> {
        match self {
            PackedNode::Plain { .. } => Err("a Plain node outside a leaf".to_string()),
            PackedNode::Composite { subtasks, .. } => match subtasks.as_slice() {
                [PackedNode::Plain { output_preimage }] => Ok(vec![output_preimage.as_slice()]),
                [self_folded] => self_folded.leaf_preimages(),
                [left, right] => Ok([left.leaf_preimages()?, right.leaf_preimages()?].concat()),
                subtasks => Err(format!("a node with {} children", subtasks.len())),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A digest is serialized as eight `0x`-prefixed little-endian words, and parses back.
    #[test]
    fn test_digest_hex_round_trip() {
        // The first word is the first four bytes, little-endian.
        let digest = DigestHex::from(std::array::from_fn::<u8, 32, _>(|i| i as u8));
        assert_eq!(digest.0[0], 0x03020100);

        let json = serde_json::to_string(&digest).unwrap();
        assert!(json.starts_with(r#"["0x03020100","#), "unexpected encoding: {json}");
        assert_eq!(serde_json::from_str::<DigestHex>(&json).unwrap(), digest);
    }

    /// The packed tree round-trips through its externally tagged JSON, with circuit hashes as
    /// [`DigestHex`] (the encoding the tree prover writes and the bootloader hints read).
    #[test]
    fn test_packed_node_round_trips() {
        let leaf =
            PackedNode::leaf(DigestHex([1, 2, 3, 4, 5, 6, 7, 8]), vec![FieldElement252::from(11)]);
        let tree = PackedNode::Composite {
            circuit_hash: DigestHex([9; N_DIGEST_WORDS]),
            subtasks: vec![leaf.clone(), leaf],
        };

        let json: serde_json::Value =
            serde_json::from_str(&serde_json::to_string(&tree).unwrap()).unwrap();
        assert_eq!(json["Composite"]["circuit_hash"][0], "0x00000009");
        assert_eq!(
            json["Composite"]["subtasks"][0]["Composite"]["subtasks"][0]["Plain"]
                ["output_preimage"][0],
            "0xb"
        );

        assert_eq!(serde_json::from_value::<PackedNode>(json).unwrap(), tree);
    }

    /// A circuit hash of the wrong length is rejected at parse time — the fixed-size array is what
    /// lets consumers use it without re-validating its length.
    #[test]
    fn test_packed_node_rejects_wrong_length_circuit_hash() {
        let json = r#"{"Composite":{"circuit_hash":["0x1","0x2","0x3"],"subtasks":[]}}"#;
        assert!(serde_json::from_str::<PackedNode>(json).is_err());
    }

    fn leaf(preimage: &[FieldElement252]) -> PackedNode {
        PackedNode::leaf(DigestHex([1; N_DIGEST_WORDS]), preimage.to_vec())
    }

    fn fold(subtasks: Vec<PackedNode>) -> PackedNode {
        PackedNode::Composite { circuit_hash: DigestHex([2; N_DIGEST_WORDS]), subtasks }
    }

    /// Leaves come out in fold order through folds and the root self-fold, which counts its leaf
    /// once.
    #[test]
    fn test_leaf_preimages_in_leaf_order() {
        let tree = fold(vec![
            fold(vec![
                leaf(&[FieldElement252::from(7), FieldElement252::from(11)]),
                leaf(&[FieldElement252::from(7), FieldElement252::from(13)]),
            ]),
            leaf(&[FieldElement252::from(7)]),
        ]);
        let preimages: Vec<Vec<FieldElement252>> =
            tree.leaf_preimages().unwrap().iter().map(|preimage| preimage.to_vec()).collect();
        assert_eq!(
            preimages,
            [
                vec![FieldElement252::from(7), FieldElement252::from(11)],
                vec![FieldElement252::from(7), FieldElement252::from(13)],
                vec![FieldElement252::from(7)],
            ]
        );

        let self_fold = fold(vec![leaf(&[FieldElement252::from(7), FieldElement252::from(17)])]);
        assert_eq!(self_fold.leaf_preimages().unwrap().len(), 1);
    }

    /// A bare `Plain`, a `Plain` beside a sibling and a node with three children are malformed.
    #[test]
    fn test_leaf_preimages_rejects_malformed_trees() {
        let plain = PackedNode::Plain { output_preimage: vec![] };
        assert!(plain.leaf_preimages().is_err());
        let seven_as_felt = leaf(&[FieldElement252::from(7)]);
        assert!(fold(vec![seven_as_felt.clone(), plain.clone()]).leaf_preimages().is_err());
        assert!(
            fold(vec![seven_as_felt.clone(), seven_as_felt.clone(), seven_as_felt])
                .leaf_preimages()
                .is_err()
        );
    }
}
