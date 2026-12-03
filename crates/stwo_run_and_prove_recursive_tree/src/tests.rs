use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use circuit_registry::{CircuitRegistry, RegistryError};
use circuits::hash::{DIGEST_N_WORDS, HashValue};
use leaf_proof_format::{DigestHex, PackedNode, SerializedLeafProof};
use starknet_types_core::felt::Felt as FieldElement252;
use stwo::core::fields::qm31::QM31;
use stwo::core::vcs::blake2_hash::Blake2sHash;
use stwo_cairo_utils::file_utils::repo_root;

use crate::canonical::CanonicalCircuit;
use crate::test_data::canonical_small_for_tests_circuit_registry_path;
use crate::{
    LeafInput, LeafOutputHashType, LeafOutputPreimage, ProofFormat, RecursiveTreeError,
    RootOutputPaths, load_leaves, stwo_run_and_prove_recursive_tree,
};

// ------------------------------------------------------------------------------------------------
// Serde shapes.
// ------------------------------------------------------------------------------------------------

#[test]
fn test_leaf_input_roundtrips() {
    // A representative leaf: `proof` is base64 ("AQID" = bytes [1, 2, 3]); the two digests are
    // eight little-endian `0x`-hex words each, with the injected `output` next to them.
    let json = r#"{"output":{"hash_type":"blake2s","preimage":["0x5","0xb"]},"circuit_preprocessed_root":["0x00000000","0x00000001","0x00000002","0x00000003","0x00000004","0x00000005","0x00000006","0x00000007"],"circuit_hash":["0x0000000a","0x0000000b","0x0000000c","0x0000000d","0x0000000e","0x0000000f","0x00000010","0x00000011"],"proof":"AQID"}"#;
    let leaf: LeafInput = serde_json::from_str(json).unwrap();
    assert_eq!(
        leaf.output,
        LeafOutputPreimage {
            hash_type: LeafOutputHashType::Blake2s,
            preimage: vec![FieldElement252::from(5), FieldElement252::from(11)],
        }
    );
    assert_eq!(leaf.proof.circuit_preprocessed_root.0[0], 0);
    assert_eq!(leaf.proof.circuit_preprocessed_root.0[7], 7);
    assert_eq!(leaf.proof.circuit_hash.0[0], 0x0a);
    assert_eq!(leaf.proof.proof, vec![1, 2, 3]);
    // The wrapper is flattened: it round-trips through the same JSON object, `SerializedLeafProof`
    // fields at top level next to `output`.
    let back = serde_json::to_string(&leaf).unwrap();
    let leaf2: LeafInput = serde_json::from_str(&back).unwrap();
    assert_eq!(leaf2, leaf);

    // A poseidon hash type round-trips the same way.
    let poseidon_json = json.replace(r#""hash_type":"blake2s""#, r#""hash_type":"poseidon""#);
    let poseidon_leaf: LeafInput = serde_json::from_str(&poseidon_json).unwrap();
    assert_eq!(poseidon_leaf.output.hash_type, LeafOutputHashType::Poseidon);
    assert_eq!(poseidon_leaf.output.preimage, leaf.output.preimage);
    let poseidon_back = serde_json::to_string(&poseidon_leaf).unwrap();
    assert_eq!(serde_json::from_str::<LeafInput>(&poseidon_back).unwrap(), poseidon_leaf);
}

/// Writes a one-leaf manifest into `dir`, the leaf input file holding `preimage`; returns the
/// manifest's and the leaf file's paths.
fn write_one_leaf_manifest(dir: &Path, preimage: &str) -> (PathBuf, PathBuf) {
    let leaf_path = dir.join("leaf0.json");
    std::fs::write(
        &leaf_path,
        format!(
            r#"{{"output":{{"hash_type":"blake2s","preimage":{preimage}}},"circuit_preprocessed_root":["0x0","0x0","0x0","0x0","0x0","0x0","0x0","0x0"],"circuit_hash":["0x0","0x0","0x0","0x0","0x0","0x0","0x0","0x0"],"proof":"AQID"}}"#
        ),
    )
    .unwrap();
    let manifest = dir.join("leaves.json");
    std::fs::write(&manifest, format!(r#"{{"leaves":[{:?}]}}"#, leaf_path.to_str().unwrap()))
        .unwrap();
    (manifest, leaf_path)
}

#[test]
fn test_load_leaves_reads_manifest_of_paths() {
    let tmp = tempfile::tempdir().unwrap();
    let (manifest, _) = write_one_leaf_manifest(tmp.path(), r#"["0x2"]"#);
    let leaves = load_leaves(&manifest).unwrap();
    assert_eq!(leaves.len(), 1);
    assert_eq!(leaves[0].output.preimage, [FieldElement252::from(2)]);
    assert_eq!(leaves[0].proof.proof, vec![1, 2, 3]);
}

/// A leaf input file that fails to parse is named in the error, since the felt parser's message
/// names neither the file nor the offending entry.
#[test]
fn test_load_leaves_names_the_unparsable_leaf_file() {
    let tmp = tempfile::tempdir().unwrap();
    let (manifest, leaf_path) = write_one_leaf_manifest(tmp.path(), r#"["11"]"#);
    let err = load_leaves(&manifest).unwrap_err();
    assert!(
        matches!(&err, crate::RecursiveTreeError::LeafParse(_, path) if *path == leaf_path),
        "{err}"
    );
}

/// [`LeafInput::output_digest`] must reproduce the leaf bootloader's output digest `H1` (the
/// cairo0-encoded Blake2s of the preimage) — the value the leaf cairo-verifier circuit emits
/// verbatim as its public output. Golden recomputed independently (matches a real leaf run).
#[test]
fn test_leaf_output_digest_derived_from_preimage() {
    let leaf = LeafInput {
        proof: SerializedLeafProof {
            circuit_preprocessed_root: leaf_proof_format::DigestHex([0; 8]),
            circuit_hash: leaf_proof_format::DigestHex([0; 8]),
            proof: vec![],
        },
        output: LeafOutputPreimage {
            hash_type: LeafOutputHashType::Blake2s,
            preimage: vec![
                FieldElement252::from_hex_unchecked(
                    "0x32b88272d54b83880ebebd9c4292a650bee27d1575e82123391b6df2932e843",
                ),
                FieldElement252::from(11),
                FieldElement252::from(13),
                FieldElement252::from(17),
            ],
        },
    };
    assert_eq!(
        leaf.output_digest().0,
        [
            1603116091, 3258597502, 2711032228, 4175407283, 343882323, 1898618121, 1344732087,
            1064799167,
        ]
    );
}

/// A preimage that is not `0x` hex felts, a decimal one included, is rejected when the leaf input
/// is parsed.
#[test]
fn test_leaf_input_rejects_non_hex_preimage() {
    for preimage in [r#"["not-a-felt"]"#, r#"["11"]"#] {
        let json = format!(
            r#"{{"output":{{"hash_type":"blake2s","preimage":{preimage}}},"circuit_preprocessed_root":["0x0","0x0","0x0","0x0","0x0","0x0","0x0","0x0"],"circuit_hash":["0x0","0x0","0x0","0x0","0x0","0x0","0x0","0x0"],"proof":"AQID"}}"#
        );
        let err = serde_json::from_str::<LeafInput>(&json).unwrap_err().to_string();
        assert!(err.contains("expected hex string to be prefixed by '0x'"), "{preimage}: {err}");
    }
}

#[test]
fn test_digest_hex_from_matches_hash_value_from() {
    // Distinct bytes, so any byte-order or word-order mismatch shows up.
    let hash = Blake2sHash(std::array::from_fn(|i| i as u8 * 7 + 1));
    assert_eq!(HashValue::<QM31>::from(DigestHex::from(hash.0).0), HashValue::from(hash));
}

#[test]
fn test_packed_node_serializes_leaf_and_internal() {
    // A leaf: a `Composite` (the leaf circuit) over `Plain` (the raw preimage reveal).
    let leaf_a = PackedNode::leaf(
        DigestHex(std::array::from_fn(|i| i as u32 + 30)),
        vec![FieldElement252::from(1), FieldElement252::from(2)],
    );
    // Serializes as `{"Composite": { circuit_hash, subtasks: [{"Plain": {
    // output_preimage }}] }}`.
    let leaf_json: serde_json::Value =
        serde_json::from_str(&serde_json::to_string(&leaf_a).unwrap()).unwrap();
    assert_eq!(leaf_json["Composite"]["circuit_hash"][0], "0x0000001e");
    assert_eq!(leaf_json["Composite"]["subtasks"][0]["Plain"]["output_preimage"][0], "0x1");

    // Internal: a `Composite` over two child subtasks.
    let leaf_b = PackedNode::leaf(DigestHex(std::array::from_fn(|i| i as u32 + 40)), vec![]);
    let internal = PackedNode::Composite {
        circuit_hash: DigestHex(std::array::from_fn(|i| i as u32 + 50)),
        subtasks: vec![leaf_a, leaf_b],
    };

    // Round-trips exactly (the recursive-tree reads back its own `root_packed.json`).
    let back: PackedNode =
        serde_json::from_str(&serde_json::to_string(&internal).unwrap()).unwrap();
    assert_eq!(back, internal);
}

/// Building the canonical circuit must succeed; in particular the leaf and multiverifier circuits,
/// padded to the registry's target sizes, must share a preprocessed root (checked inside `build`;
/// the registry's circuit hashes are checked against the fold proofs by the e2e tests).
#[test]
fn test_canonical_circuit_builds_with_matching_preprocessed_root() {
    CanonicalCircuit::build(&circuit_registry(), ProofFormat::Circuit)
        .expect("canonical circuit should build and match the registry");
}

/// A root for a Cairo circuit verifier proves the multiverifier circuit itself, so a
/// `cairo_verifier_root` config with other component sizes is rejected.
#[test]
fn test_canonical_circuit_rejects_cairo_verifier_root_config_of_other_sizes() {
    let mut registry = circuit_registry();
    let multiverifier = registry.multiverifier().unwrap();
    let root_config_id = multiverifier.cairo_verifier_root.as_ref().unwrap().config.clone();
    let multiverifier_sizes =
        registry.config(&multiverifier.config).unwrap().component_log_sizes.clone();
    let root_config = registry.circuit_proof_configs.get_mut(&root_config_id).unwrap();
    root_config.component_log_sizes.eq += 1;
    let root_sizes = root_config.component_log_sizes.clone();

    match CanonicalCircuit::build(&registry, ProofFormat::Circuit).err().expect("the sizes differ")
    {
        RecursiveTreeError::CairoVerifierRootSizes { expected, got } => {
            assert_eq!(expected, multiverifier_sizes);
            assert_eq!(got, root_sizes);
        }
        err => panic!("{err}"),
    }
}

/// A root for either Cairo verifier build needs the registry's `cairo_verifier_root`; without one
/// the fold fails before any proving, so the leaf's proof is a placeholder.
#[test]
fn test_cairo_verifier_root_formats_need_a_registry_cairo_verifier_root() {
    let mut registry = circuit_registry();
    registry.multiverifiers[0].cairo_verifier_root = None;
    let leaf = LeafInput {
        proof: SerializedLeafProof {
            circuit_preprocessed_root: registry.leaf_verifiers[0].preprocessed_root,
            circuit_hash: registry.leaf_verifiers[0].circuit_hash,
            proof: vec![],
        },
        output: LeafOutputPreimage {
            hash_type: LeafOutputHashType::Blake2s,
            preimage: vec![FieldElement252::ZERO],
        },
    };
    let unused = Path::new("unused");
    for format in [ProofFormat::CairoVerifier, ProofFormat::PoseidonCairoVerifier] {
        let err = stwo_run_and_prove_recursive_tree(
            vec![leaf.clone()],
            &registry,
            &RootOutputPaths { proof: unused, program_output: unused, packed_node_tree: unused },
            NonZeroUsize::new(1).unwrap(),
            format,
        )
        .unwrap_err();
        assert!(matches!(err, RecursiveTreeError::NoCairoVerifierRoot), "{format:?}: {err}");
    }
}

/// The applicative flow rejects, before any proving, what its unpacking verifier could not take:
/// a leaf count outside two to `CAPACITY`, a leaf circuit outside the registry's whitelist, a
/// malformed wrapper leaf, task leaves out of the wrapper's task order and a registry without an
/// unpacking verifier.
#[test]
fn test_applicative_inputs_are_checked_before_the_fold() {
    use applicative_unpacking_verifier::aggregator::CAPACITY;

    use crate::unpacking::validate_applicative_inputs;

    // The checks read only a leaf's circuit hash, its preprocessed root and its output preimage,
    // so the proofs are placeholders.
    let registry = circuit_registry();
    let leaf_circuit_hash = registry.leaf_verifiers[0].circuit_hash;
    let leaf_pp_root = registry.leaf_verifiers[0].preprocessed_root;
    let placeholder_leaf = |circuit_hash: DigestHex, preimage: Vec<FieldElement252>| LeafInput {
        proof: SerializedLeafProof {
            circuit_preprocessed_root: leaf_pp_root,
            circuit_hash,
            proof: vec![],
        },
        output: LeafOutputPreimage { hash_type: LeafOutputHashType::Blake2s, preimage },
    };
    // The wrapper over `tasks`: its output is their digests in order, zero digests in the
    // remaining slots, then a zero aggregated-output digest.
    let wrapper_over = |tasks: &[&LeafInput]| {
        let mut preimage = vec![FieldElement252::ZERO];
        preimage.extend(
            tasks.iter().flat_map(|task| task.output_digest().0).map(FieldElement252::from),
        );
        preimage.resize(1 + CAPACITY * DIGEST_N_WORDS, FieldElement252::ZERO);
        placeholder_leaf(leaf_circuit_hash, preimage)
    };
    let task = placeholder_leaf(leaf_circuit_hash, vec![FieldElement252::ZERO]);
    let wrapper = wrapper_over(&[&task]);
    let two = [wrapper.clone(), task.clone()];
    validate_applicative_inputs(&two, &registry).unwrap();

    // Two tasks the wrapper aggregated as `[task, other]`: swapped, and with the second missing.
    let other = placeholder_leaf(leaf_circuit_hash, vec![FieldElement252::ONE]);
    let wrapper_of_two = wrapper_over(&[&task, &other]);
    let in_order = [wrapper_of_two.clone(), task.clone(), other.clone()];
    validate_applicative_inputs(&in_order, &registry).unwrap();
    let swapped = [wrapper_of_two.clone(), other.clone(), task.clone()];
    let err = validate_applicative_inputs(&swapped, &registry).unwrap_err();
    assert!(matches!(err, RecursiveTreeError::WrapperTaskSlotMismatch { slot: 0, .. }), "{err}");
    let err = validate_applicative_inputs(&[wrapper_of_two, task.clone()], &registry).unwrap_err();
    assert!(
        matches!(
            err,
            RecursiveTreeError::WrapperTaskSlotMismatch { slot: 1, leaf_digest, .. }
                if leaf_digest == DigestHex([0; 8])
        ),
        "{err}"
    );

    let err = validate_applicative_inputs(&two[..1], &registry).unwrap_err();
    assert!(matches!(err, RecursiveTreeError::BadLeafCount { n: 1, .. }), "{err}");
    let mut too_many = vec![wrapper.clone()];
    too_many.extend(std::iter::repeat_n(task.clone(), CAPACITY));
    let err = validate_applicative_inputs(&too_many, &registry).unwrap_err();
    assert!(
        matches!(err, RecursiveTreeError::BadLeafCount { n, .. } if n == CAPACITY + 1),
        "{err}"
    );

    let unknown = placeholder_leaf(DigestHex([7; 8]), vec![FieldElement252::ZERO]);
    let err = validate_applicative_inputs(&[wrapper.clone(), unknown], &registry).unwrap_err();
    assert!(matches!(err, RecursiveTreeError::LeafCircuitNotWhitelisted { index: 1, .. }), "{err}");

    // A whitelisted circuit hash with another circuit's preprocessed root.
    let mut wrong_root = task.clone();
    wrong_root.proof.circuit_preprocessed_root = DigestHex([7; 8]);
    let err = validate_applicative_inputs(&[wrapper.clone(), wrong_root], &registry).unwrap_err();
    assert!(matches!(err, RecursiveTreeError::LeafCircuitNotWhitelisted { index: 1, .. }), "{err}");

    let short_wrapper = placeholder_leaf(leaf_circuit_hash, vec![FieldElement252::ZERO]);
    let err = validate_applicative_inputs(&[short_wrapper, task], &registry).unwrap_err();
    assert!(matches!(err, RecursiveTreeError::BadWrapperLeaf { .. }), "{err}");

    let mut no_unpacking_verifier = circuit_registry();
    no_unpacking_verifier.unpacking_verifiers.clear();
    let err = validate_applicative_inputs(&two, &no_unpacking_verifier).unwrap_err();
    assert!(
        matches!(
            err,
            RecursiveTreeError::Registry(RegistryError::NotExactlyOneUnpackingVerifier(0))
        ),
        "{err}"
    );
}

/// The committed circuit registry, deserialized.
fn circuit_registry() -> CircuitRegistry {
    CircuitRegistry::from_path(&canonical_small_for_tests_circuit_registry_path()).unwrap()
}

// ------------------------------------------------------------------------------------------------
// Program-hash snapshots of the compiled programs the tests run. A snapshot pins the exact
// program a fixture holds; regenerating a fixture must reproduce the hash (or knowingly change it
// here).
//
// Each fixture is built (with debug info) via its standard BUILD target in
// https://github.com/starkware-industries/starkware (see the per-test comments), then stripped of
// debug info to keep the checked-in file small — from the starkware repo root:
//   bazel build <target>
//   jq --indent 4 '.debug_info = null' "$(bazel info bazel-bin)/<artifact>.json" > <fixture>.json
// ------------------------------------------------------------------------------------------------

/// The Blake program-hash chain of a compiled program, as the decimal string the snapshots pin.
fn program_hash(path: &std::path::Path) -> String {
    use cairo_program_runner_lib::compiled_program_hash;
    use cairo_program_runner_lib::types::HashFunc;

    compiled_program_hash(path, HashFunc::Blake)
        .expect("Failed to compute the program hash.")
        .to_string()
}

// The leaf simple bootloader the e2e folds run, built with compiler 0.14.5 from starkware#41542's
// //src/starkware/cairo/bootloaders/simple_bootloader:leaf_simple_bootloader_program.
#[test]
fn test_leaf_simple_bootloader_program_hash_snapshot() {
    let expected = expect_test::expect![
        "2417503138448600950450376944842245192226738928090396287204601071029634639797"
    ];
    expected.assert_eq(&program_hash(
        &repo_root().join("compiled_cairo_programs/leaf_simple_bootloader_compiled.json"),
    ));
}

// Built at dev commit "c9180c2c9d9dd6df31fcdafcb86ede8a44402a73" from
// //src/starkware/cairo/bootloaders/bootloader:simple_output_program.
#[test]
fn test_simple_output_program_hash_snapshot() {
    let expected = expect_test::expect![
        "1433852663250257978909904594223798547176815246431631498282706690602142197827"
    ];
    expected.assert_eq(&program_hash(
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("test_data/simple_output_compiled.json"),
    ));
}

// Built from starkware-industries/starkware#41234, not yet on dev, from
// //src/starkware/cairo/bootloaders/simple_bootloader:aggregator_wrapper_program.
#[test]
fn test_aggregator_wrapper_program_hash_snapshot() {
    let expected = expect_test::expect![
        "828474924517741145847165707602666455661714061056494467766548351125989539667"
    ];
    expected.assert_eq(&program_hash(
        &repo_root().join("compiled_cairo_programs/aggregator_wrapper_compiled.json"),
    ));
}

// Built at the pre-merge starkware branch "yair/aggregator_simple_bootloader" (commit
// "4c56ac0e689") from
// //src/starkware/cairo/bootloaders/applicative_bootloader/test_utils:concat_aggregator_program.
#[test]
fn test_concat_aggregator_program_hash_snapshot() {
    let expected = expect_test::expect![
        "1554726174270058396665791700878496117514229730010818533966500003869418874662"
    ];
    expected.assert_eq(&program_hash(
        &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("test_data/concat_aggregator_compiled.json"),
    ));
}

// ------------------------------------------------------------------------------------------------
// End-to-end folds (gated behind the `slow-tests` feature; run in RELEASE mode, one test at a
// time: `cargo test --release --features slow-tests -- --test-threads=1`).
//
// The tests fold copies of `GENERATED_LEAF` through [`stwo_run_and_prove_recursive_tree`]. Every
// fold proves a real multiverifier circuit, and the result is checked against a recomputation of
// the tree. The committed registry pins the circuit hashes (the `circuit_params` tests check it
// against its definition), and Cairo-verifier-format root proofs are checked by running the Cairo
// circuit verifier in `stwo_cairo_verifier/` on them.
//
// The compiled programs are inputs: `simple_output_compiled.json` in `test_data/`, and the
// aggregator wrapper and the leaf simple bootloader in `compiled_cairo_programs/`.
// They are compiled from the main starkware repo via `bazel run
// //src/services/gps/bin/rust/test:compile_cairo_run_programs_with_rust_hints_script`.
// ------------------------------------------------------------------------------------------------

#[cfg(feature = "slow-tests")]
mod e2e {
    use std::num::NonZeroUsize;
    use std::path::{Path, PathBuf};

    use blake2::{Blake2s256, Digest};
    use circuit_prover::circuit_hash::preprocessed_circuit_hash;
    use circuits::hash::DIGEST_N_WORDS;
    use leaf_proof_format::{DigestHex, PackedNode};
    use starknet_types_core::felt::Felt as FieldElement252;
    use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;
    use stwo::core::vcs_lifted::poseidon252_merkle::Poseidon252MerkleChannel;
    use stwo_cairo_utils::file_utils::repo_root;

    use super::circuit_registry;
    use crate::canonical::CanonicalCircuit;
    use crate::test_data::canonical_small_for_tests_circuit_registry_path;
    use crate::test_support::{LEAF_TASK_OUTPUT, generate_leaf};
    use crate::{
        LeafInput, LeafOutputHashType, LeafOutputPreimage, ProofFormat, RootOutputPaths,
        stwo_run_and_prove_recursive_tree,
    };

    /// The leaf every fold test duplicates, proven once per process.
    static GENERATED_LEAF: std::sync::LazyLock<LeafInput> = std::sync::LazyLock::new(|| {
        let tmp = tempfile::tempdir().unwrap();
        generate_leaf(tmp.path(), &LEAF_TASK_OUTPUT)
    });

    /// The leaf circuit's `circuit_hash` (its trust-anchor identity) — read straight from the
    /// leaf proof.
    fn leaf_circuit_hash(leaf: &LeafInput) -> [u32; DIGEST_N_WORDS] {
        leaf.proof.circuit_hash.0
    }

    fn init_tracing() {
        let _ = tracing_subscriber::fmt().with_max_level(tracing::Level::INFO).try_init();
    }

    /// Out-of-circuit `circuits::blake::blake2s_u32s`: Blake2s-256 over the little-endian bytes of
    /// `words`, digest read back as eight little-endian u32 words (mirrors verify_test's helper).
    fn blake2s_u32s_host(words: &[u32]) -> [u32; DIGEST_N_WORDS] {
        let mut hasher = Blake2s256::new();
        for word in words {
            hasher.update(word.to_le_bytes());
        }
        let hash: [u8; 32] = hasher.finalize().into();
        DigestHex::from(hash).0
    }

    /// The canonical multiverifier's `circuit_hash` — the identity every internal node carries.
    fn multiverifier_circuit_hash(canonical: &CanonicalCircuit) -> [u32; DIGEST_N_WORDS] {
        DigestHex::from(canonical.prover.circuit_hash().0).0
    }

    /// The blowup a root for a Cairo circuit verifier is proven at, the registry's
    /// `cairo_verifier_root` config's.
    fn cairo_verifier_root_log_blowup_factor() -> u32 {
        let registry = circuit_registry();
        let multiverifier = registry.multiverifier().unwrap();
        let root = multiverifier.cairo_verifier_root.as_ref().expect("the registry has a root");
        registry.config(&root.config).unwrap().fri_params.log_blowup_factor
    }

    /// The canonical multiverifier's Blake2s identity at the root config's blowup, the
    /// registry's `cairo_verifier_root.blake_circuit_hash`: what a root for the default Cairo
    /// verifier build carries.
    fn multiverifier_root_circuit_hash(canonical: &CanonicalCircuit) -> [u32; DIGEST_N_WORDS] {
        let hash = preprocessed_circuit_hash::<Blake2sMerkleChannel>(
            canonical.prover.preprocessed_circuit(),
            cairo_verifier_root_log_blowup_factor(),
        );
        DigestHex::from(hash.0).0
    }

    /// The canonical multiverifier's Poseidon252 identity at the root config's blowup.
    fn multiverifier_poseidon_circuit_hash(canonical: &CanonicalCircuit) -> [u32; DIGEST_N_WORDS] {
        let hash = preprocessed_circuit_hash::<Poseidon252MerkleChannel>(
            canonical.prover.preprocessed_circuit(),
            cairo_verifier_root_log_blowup_factor(),
        );
        DigestHex::from(FieldElement252::from_bytes_be(&hash.to_bytes_be()).to_bytes_le()).0
    }

    /// An expected tree node: the raw u32 output words + `circuit_hash` (both needed to hash a
    /// parent) alongside the `PackedNode` subtree the binary should emit for it.
    struct ExpectedNode {
        output_digest: [u32; DIGEST_N_WORDS],
        circuit_hash: [u32; DIGEST_N_WORDS],
        packed: PackedNode,
    }

    fn expected_leaf(leaf: &LeafInput) -> ExpectedNode {
        ExpectedNode {
            output_digest: leaf.output_digest().0,
            circuit_hash: leaf_circuit_hash(leaf),
            packed: PackedNode::leaf(leaf.proof.circuit_hash, leaf.output.preimage.clone()),
        }
    }

    /// Mirrors `reduce_pair`'s output: the multiverifier hashes, for each child, its `circuit_hash`
    /// (8 words) followed by its raw output words (8 words), and keeps the resulting eight-word
    /// digest as its own output.
    fn expected_reduce(
        left: ExpectedNode,
        right: ExpectedNode,
        multiverifier_circuit_hash: [u32; DIGEST_N_WORDS],
    ) -> ExpectedNode {
        let mut preimage = Vec::new();
        for child in [&left, &right] {
            preimage.extend_from_slice(&child.circuit_hash);
            preimage.extend_from_slice(&child.output_digest);
        }
        let output_digest = blake2s_u32s_host(&preimage);
        ExpectedNode {
            output_digest,
            circuit_hash: multiverifier_circuit_hash,
            packed: PackedNode::Composite {
                circuit_hash: DigestHex(multiverifier_circuit_hash),
                subtasks: vec![left.packed, right.packed],
            },
        }
    }

    /// Mirrors `reduce_root_single`: the child's contribution enters the fold preimage twice,
    /// and the packed node carries the child once.
    fn expected_self_fold(
        child: ExpectedNode,
        multiverifier_circuit_hash: [u32; DIGEST_N_WORDS],
    ) -> ExpectedNode {
        let mut preimage = Vec::new();
        for _ in 0..2 {
            preimage.extend_from_slice(&child.circuit_hash);
            preimage.extend_from_slice(&child.output_digest);
        }
        ExpectedNode {
            output_digest: blake2s_u32s_host(&preimage),
            circuit_hash: multiverifier_circuit_hash,
            packed: PackedNode::Composite {
                circuit_hash: DigestHex(multiverifier_circuit_hash),
                subtasks: vec![child.packed],
            },
        }
    }

    /// Folds `leaves` exactly as the binary does (pair adjacent, carry the odd one up; a single
    /// leaf self-folds) and returns the expected root node. `fold_circuit_hash` is the
    /// `circuit_hash` every internal node carries (see [`multiverifier_circuit_hash`]) and
    /// `root_circuit_hash` the root's, which differs under the Poseidon252 channel.
    fn expected_root(
        leaves: &[LeafInput],
        fold_circuit_hash: [u32; DIGEST_N_WORDS],
        root_circuit_hash: [u32; DIGEST_N_WORDS],
    ) -> ExpectedNode {
        if leaves.len() == 1 {
            return expected_self_fold(expected_leaf(&leaves[0]), root_circuit_hash);
        }
        let mut layer: Vec<ExpectedNode> = leaves.iter().map(expected_leaf).collect();
        while layer.len() > 1 {
            // A two-node layer's reduction is the root's.
            let circuit_hash = if layer.len() == 2 { root_circuit_hash } else { fold_circuit_hash };
            let mut next = Vec::with_capacity(layer.len().div_ceil(2));
            let mut pairs = layer.into_iter();
            while let Some(left) = pairs.next() {
                match pairs.next() {
                    Some(right) => next.push(expected_reduce(left, right, circuit_hash)),
                    None => next.push(left),
                }
            }
            layer = next;
        }
        layer.pop().expect("at least one leaf")
    }

    /// Folds the leaves with [`stwo_run_and_prove_recursive_tree`], validating the shape stats,
    /// root outputs and packed tree against an independent recomputation.
    fn fold_and_check(
        leaves: &[LeafInput],
        dir: &Path,
        canonical: &CanonicalCircuit,
        root_proof_format: ProofFormat,
        max_concurrency: NonZeroUsize,
    ) {
        init_tracing();
        let n = leaves.len();
        let stats = stwo_run_and_prove_recursive_tree(
            leaves.to_vec(),
            &circuit_registry(),
            &RootOutputPaths {
                proof: &dir.join("root.proof"),
                program_output: &dir.join("root_outputs.json"),
                packed_node_tree: &dir.join("root_packed.json"),
            },
            max_concurrency,
            root_proof_format,
        )
        .unwrap();

        // A balanced two-to-one tree with odd-carry: depth = ceil(log2 n), reductions = n - 1 —
        // except a single-leaf tree, which still runs one reduction (the root self-fold).
        let (expected_layers, expected_reductions) =
            if n == 1 { (1, 1) } else { (n.next_power_of_two().ilog2() as usize, n - 1) };
        assert_eq!(stats.n_leaves, n, "leaf count mismatch");
        assert_eq!(stats.n_layers, expected_layers, "layer count mismatch");
        assert_eq!(stats.n_pair_reductions, expected_reductions, "reduction count mismatch");

        let cairo_verifier_features = match root_proof_format {
            ProofFormat::CairoVerifier => Some("qm31_opcode"),
            ProofFormat::PoseidonCairoVerifier => Some("poseidon252_verifier"),
            ProofFormat::Circuit | ProofFormat::ApplicativeCircuit => None,
        };
        if let Some(features) = cairo_verifier_features {
            scarb_verify(&dir.join("root.proof"), features);
        }

        // Independently recompute the whole tree (topology + hashed output values) from the leaves.
        // A root for a Cairo circuit verifier is proven under its own config, so it carries the
        // multiverifier's identity at that config's blowup: the Blake2s one, or the felt one under
        // Poseidon252.
        let fold_circuit_hash = multiverifier_circuit_hash(canonical);
        let root_circuit_hash = match root_proof_format {
            ProofFormat::CairoVerifier => multiverifier_root_circuit_hash(canonical),
            ProofFormat::PoseidonCairoVerifier => multiverifier_poseidon_circuit_hash(canonical),
            ProofFormat::Circuit | ProofFormat::ApplicativeCircuit => fold_circuit_hash,
        };
        let expected = expected_root(leaves, fold_circuit_hash, root_circuit_hash);

        // In the applicative format the written outputs are the unpacking verifier's, which the
        // caller checks.
        if root_proof_format != ProofFormat::ApplicativeCircuit {
            let actual_outputs: Vec<u32> = serde_json::from_str(
                &std::fs::read_to_string(dir.join("root_outputs.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(
                actual_outputs,
                expected.output_digest.to_vec(),
                "root output values mismatch"
            );
        }

        let actual_packed: PackedNode =
            serde_json::from_str(&std::fs::read_to_string(dir.join("root_packed.json")).unwrap())
                .unwrap();
        assert_eq!(
            actual_packed, expected.packed,
            "packed output tree (topology + values) mismatch"
        );
    }

    /// Folds `n` identical copies of `leaf` (see [`fold_and_check`]).
    fn dupe_and_fold(
        leaf: &LeafInput,
        n: usize,
        dir: &Path,
        root_proof_format: ProofFormat,
        max_concurrency: NonZeroUsize,
    ) {
        let canonical = CanonicalCircuit::build(&circuit_registry(), ProofFormat::Circuit).unwrap();
        fold_and_check(&vec![leaf.clone(); n], dir, &canonical, root_proof_format, max_concurrency);
    }

    /// The leaf simple bootloader's input for the aggregator wrapper task. The wrapper runs one
    /// concat-aggregator task over a bootloader output of `n` copies of `leaf`'s task output, so it
    /// aggregates the same tasks the tree's other leaves prove. The bootloader dumps the preimage
    /// of its hashed output after the execution of the wrapper task.
    fn wrapper_leaf_bl_input_json(
        leaf: &LeafInput,
        n: usize,
        poseidon_dump_path: &Path,
        output_preimage_dump_path: &Path,
    ) -> String {
        let wrapper_path =
            repo_root().join("compiled_cairo_programs/aggregator_wrapper_compiled.json");
        let task_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("test_data/concat_aggregator_compiled.json");
        // A bootloader output: [config (one felt, skipped), n_tasks, records...], one
        // [record_size, program_hash, output...] record per task. Felts go in as quoted `0x`-hex
        // strings.
        let hex_token = |value: usize| format!("{:?}", format!("{value:#x}"));
        let preimage = &leaf.output.preimage;
        let record: Vec<String> = std::iter::once(hex_token(preimage.len() + 1))
            .chain(preimage.iter().map(|felt| format!("{:?}", format!("{felt:#x}"))))
            .collect();
        let bootloader_output = [hex_token(0), hex_token(n)]
            .into_iter()
            .chain(std::iter::repeat_n(record, n).flatten())
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            r#"{{
    "tasks": [{{
        "type": "RunProgramTask",
        "path": {wrapper_path:?},
        "program_input": {{
            "task": {{
                "type": "RunProgramTask",
                "path": {task_path:?},
                "program_input": {{"bootloader_output": [{bootloader_output}]}},
                "program_hash_function": "blake"
            }},
            "poseidon_preimage_dump_path": {poseidon_dump_path:?},
            "fact_topologies_path": null
        }},
        "program_hash_function": "blake"
    }}],
    "fact_topologies_path": null,
    "single_page": true,
    "output_preimage_dump_path": {output_preimage_dump_path:?},
    "output_hash_func": "blake"
}}"#
        )
    }

    /// The applicative flow end to end:
    /// a. Prove the aggregator wrapper's leaf.
    /// b. Fold it as the tree's first leaf, next to the `n` task leaves.
    /// c. Continue the fold into the unpacking verifier's proof.
    /// d. Self-fold that proof into a root the Cairo circuit verifier executes.
    fn applicative_fold_and_unpack(leaf: &LeafInput, n: usize, dir: &Path) {
        use leaf_prover::prove_leaf::prove_leaf_from_files;
        use starknet_crypto::poseidon_hash_many;

        let registry = circuit_registry();
        let canonical = &CanonicalCircuit::build(&registry, ProofFormat::Circuit).unwrap();
        let u32_from_hex =
            |hex: &str| u32::from_str_radix(hex.trim_start_matches("0x"), 16).unwrap();

        // 1. Prove the leaf simple bootloader running the aggregator wrapper over the concat
        //    aggregator, with the same `n` task records the tree's leaves hashed.
        let poseidon_dump_path = dir.join("wrapper_poseidon_preimage.json");
        let preimage_dump_path = dir.join("wrapper_output_preimage.json");
        let input_path = dir.join("wrapper_leaf_bl_input.json");
        std::fs::write(
            &input_path,
            wrapper_leaf_bl_input_json(leaf, n, &poseidon_dump_path, &preimage_dump_path),
        )
        .unwrap();
        let wrapper = prove_leaf_from_files(
            &repo_root().join("compiled_cairo_programs/leaf_simple_bootloader_compiled.json"),
            &Some(input_path),
            &canonical_small_for_tests_circuit_registry_path(),
        );

        // 2. The bootloader dumped the preimage it hashed: the wrapper's program hash (asserted
        //    below), then its output felts — one digest per task, zero padding, and the
        //    poseidon-encoded aggregated output.
        let preimage_felts: Vec<String> =
            serde_json::from_str(&std::fs::read_to_string(&preimage_dump_path).unwrap()).unwrap();
        let wrapper_program_hash = FieldElement252::from_hex(&preimage_felts[0]).unwrap();
        assert_eq!(
            wrapper_program_hash,
            FieldElement252::from_dec_str(&super::program_hash(
                &repo_root().join("compiled_cairo_programs/aggregator_wrapper_compiled.json"),
            ))
            .unwrap(),
            "the leaf hashed a different wrapper program"
        );
        // The wrapper's output words: the other tree slots' digests, then the final digest.
        let output_words: Vec<u32> = preimage_felts[1..].iter().map(|f| u32_from_hex(f)).collect();
        let capacity = applicative_unpacking_verifier::aggregator::CAPACITY;
        assert_eq!(output_words.len(), capacity * DIGEST_N_WORDS);
        let leaf_digest = leaf.output_digest().0;
        for digest in output_words[..n * DIGEST_N_WORDS].chunks(DIGEST_N_WORDS) {
            assert_eq!(digest, leaf_digest, "all the leaves should have the same digest");
        }
        assert!(
            output_words[n * DIGEST_N_WORDS..(capacity - 1) * DIGEST_N_WORDS]
                .iter()
                .all(|w| *w == 0),
            "padding digests must be zero"
        );
        let dumped_poseidon: Vec<String> =
            serde_json::from_str(&std::fs::read_to_string(&poseidon_dump_path).unwrap()).unwrap();
        let poseidon_felts: Vec<FieldElement252> =
            dumped_poseidon.iter().map(|f| FieldElement252::from_hex(f).unwrap()).collect();
        // It opens with the concat aggregator's modified program hash, blake("AGGREGATOR",
        // program hash), as its task is blake-hashed.
        let aggregator_program_hash = FieldElement252::from_dec_str(&super::program_hash(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("test_data/concat_aggregator_compiled.json"),
        ))
        .unwrap();
        assert_eq!(
            poseidon_felts[0],
            starknet_types_core::hash::Blake2Felt252::encode_felt252_data_and_calc_blake_hash(&[
                FieldElement252::from_bytes_be_slice(b"AGGREGATOR"),
                aggregator_program_hash,
            ]),
            "aggregated output opens with another aggregator's program hash"
        );
        let expected_records: Vec<FieldElement252> =
            std::iter::repeat_n(&leaf.output.preimage, n).flatten().copied().collect();
        assert_eq!(
            poseidon_felts[1..],
            expected_records,
            "aggregated output differs from the records"
        );
        let poseidon_hash = poseidon_hash_many(&poseidon_felts);
        let poseidon_bytes = poseidon_hash.to_bytes_le();
        let expected_final_digest: Vec<u32> =
            poseidon_bytes.chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
        assert_eq!(
            output_words[(capacity - 1) * DIGEST_N_WORDS..],
            expected_final_digest,
            "final digest differs from the recomputed poseidon hash"
        );

        // 3. Fold the wrapper's proof — an ordinary leaf whose preimage is the dumped
        //    `[wrapper_program_hash, output...]` — as the tree's first leaf, next to the task
        //    leaves it attests to.
        let wrapper_leaf = LeafInput {
            proof: wrapper,
            output: LeafOutputPreimage {
                hash_type: LeafOutputHashType::Blake2s,
                preimage: preimage_felts
                    .iter()
                    .map(|f| FieldElement252::from_hex(f).unwrap())
                    .collect(),
            },
        };
        let mut leaves = vec![wrapper_leaf];
        leaves.extend(std::iter::repeat_n(leaf.clone(), n));
        fold_and_check(
            &leaves,
            dir,
            canonical,
            ProofFormat::ApplicativeCircuit,
            NonZeroUsize::new(1).unwrap(),
        );

        // 4. In the applicative format the fold continues into the unpacking verifier, so
        //    root.proof is that circuit's proof in the `leaf_prover` output format, carrying the
        //    registry's unpacking-verifier circuit hash, and root_outputs.json is its output, the
        //    digest of the aggregated output.
        let unpacking_proof: leaf_proof_format::SerializedLeafProof =
            serde_json::from_str(&std::fs::read_to_string(dir.join("root.proof")).unwrap())
                .unwrap();
        assert_eq!(
            unpacking_proof.circuit_hash, registry.unpacking_verifiers[0].circuit_hash,
            "the emitted proof is not the registry's unpacking verifier's"
        );
        let unpacking_outputs: Vec<u32> =
            serde_json::from_str(&std::fs::read_to_string(dir.join("root_outputs.json")).unwrap())
                .unwrap();
        assert_eq!(
            unpacking_outputs, expected_final_digest,
            "the unpacking verifier's outputs differ from the aggregated-output digest"
        );

        // 5. Fold the unpacking verifier's proof as the single leaf of a new tree with
        //    `stwo_run_and_prove_recursive_tree`, which self-folds it into a root proof in the
        //    `PoseidonCairoVerifier` format; its packed tree and outputs are checked against a
        //    recomputation, and the Cairo circuit verifier in `stwo_cairo_verifier/` executes it.
        let outer_leaf = LeafInput {
            proof: unpacking_proof,
            output: LeafOutputPreimage {
                hash_type: LeafOutputHashType::Poseidon,
                preimage: poseidon_felts.clone(),
            },
        };
        let outer_dir = dir.join("outer");
        std::fs::create_dir(&outer_dir).unwrap();
        fold_and_check(
            &[outer_leaf],
            &outer_dir,
            canonical,
            ProofFormat::PoseidonCairoVerifier,
            NonZeroUsize::new(1).unwrap(),
        );
    }

    /// Runs the Cairo circuit verifier in `stwo_cairo_verifier/`, built with `features`, on a
    /// Cairo-verifier-format root proof. Needs `scarb` on PATH (see `.tool-versions`). This is what
    /// catches a circuit change the Cairo verifier cannot verify.
    fn scarb_verify(root_proof: &Path, features: &str) {
        let status = std::process::Command::new("scarb")
            .args(["--profile", "proving", "execute", "-p", "stwo_circuit_verifier"])
            .args(["--features", features, "--output", "none", "--arguments-file"])
            .arg(root_proof)
            .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../stwo_cairo_verifier"))
            .status()
            .unwrap();
        assert!(status.success(), "the Cairo circuit verifier rejected the root proof");
    }

    /// A single leaf, self-folded into a root the Cairo circuit verifier in `stwo_cairo_verifier/`
    /// executes.
    #[test]
    fn test_fold_one_leaf() {
        let tmp = tempfile::tempdir().unwrap();
        dupe_and_fold(
            &GENERATED_LEAF,
            1,
            tmp.path(),
            ProofFormat::CairoVerifier,
            NonZeroUsize::new(1).unwrap(),
        );
    }

    /// The applicative flow over three task leaves (see [`applicative_fold_and_unpack`]).
    #[test]
    fn test_fold_three_leaves_applicative() {
        let tmp = tempfile::tempdir().unwrap();
        applicative_fold_and_unpack(&GENERATED_LEAF, 3, tmp.path());
    }

    /// Structural fence for the fold's child-order preservation. With distinct leaves `A` and `B`
    /// laid out `[A, B, B, A, A, A]`, the produced packed tree is
    /// `Composite(Composite(Composite(A, B), Composite(B, A)), Composite(A, A))`.
    /// Folded in the Cairo-verifier format, so a root over two distinct children also runs through
    /// the Cairo circuit verifier.
    #[test]
    fn test_fold_preserves_child_order_with_distinct_leaves() {
        let tmp = tempfile::tempdir().unwrap();
        let tmp_dir = tmp.path();

        // Two distinct real leaves: same leaf circuit, different task outputs → distinct output
        // preimages. Distinctness is a test invariant: with identical leaves the packed tree
        // check could not distinguish reorderings.
        let leaf_a = GENERATED_LEAF.clone();
        let leaf_b = generate_leaf(tmp_dir, &[23, 29, 31]);
        assert_ne!(
            leaf_a.output.preimage, leaf_b.output.preimage,
            "test invariant: A and B must yield distinct preimages"
        );

        let canonical = CanonicalCircuit::build(&circuit_registry(), ProofFormat::Circuit).unwrap();
        fold_and_check(
            &[leaf_a.clone(), leaf_b.clone(), leaf_b, leaf_a.clone(), leaf_a.clone(), leaf_a],
            tmp_dir,
            &canonical,
            ProofFormat::CairoVerifier,
            NonZeroUsize::new(2).unwrap(),
        );
    }
}
