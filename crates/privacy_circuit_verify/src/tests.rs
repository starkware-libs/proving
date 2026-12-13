use std::collections::HashSet;

use crate::{
    get_large_proofs_circuit_registry, get_proof_config, get_recursive_circuit_config,
    get_small_proofs_circuit_registry,
};

const CONJECTURED_SECURITY_BITS: u32 = 96;

#[test]
fn check_proof_config() {
    for registry in [get_small_proofs_circuit_registry(), get_large_proofs_circuit_registry()] {
        for leaf_verifier in &registry.leaf_verifiers {
            let proof_config = get_proof_config(
                &get_recursive_circuit_config(&leaf_verifier.preprocessed_root.0).unwrap(),
            );
            // All circuit components should be enabled.
            assert!(proof_config.component_shapes.iter().all(|s| s.trace_columns > 0));
        }
    }
}

/// [`get_recursive_circuit_config`] finds a leaf verifier by its preprocessed root alone, so no two
/// leaf verifiers of the privacy registries may share a root.
#[test]
fn check_leaf_verifier_roots_are_distinct() {
    let roots: Vec<_> = [get_small_proofs_circuit_registry(), get_large_proofs_circuit_registry()]
        .into_iter()
        .flat_map(|registry| &registry.leaf_verifiers)
        .map(|leaf_verifier| leaf_verifier.preprocessed_root.0)
        .collect();
    assert_eq!(roots.iter().collect::<HashSet<_>>().len(), roots.len());
}

#[test]
fn check_circuit_verifier_configs() {
    for registry in [get_small_proofs_circuit_registry(), get_large_proofs_circuit_registry()] {
        // Check that the circuit pcs config is secure enough
        for circuit_proof_config in registry.circuit_proof_configs.values() {
            assert!(
                circuit_proof_config.fri_params.pow_bits
                    + circuit_proof_config.fri_params.n_queries as u32
                        * circuit_proof_config.fri_params.log_blowup_factor
                    >= CONJECTURED_SECURITY_BITS,
                "The recursive circuit pcs config is not secure enough."
            );
        }

        assert!(
            registry.cairo_prover_params.fri_params.pow_bits
                + registry.cairo_prover_params.fri_params.n_queries as u32
                    * registry.cairo_prover_params.fri_params.log_blowup_factor
                >= CONJECTURED_SECURITY_BITS,
            "The cairo circuit pcs config is not secure enough."
        );

        // Without zk blinding the circuit proof reveals values of the Cairo proof it verifies.
        assert!(
            registry.leaf_verifiers.iter().all(|leaf_verifier| leaf_verifier.zk_blinding),
            "A privacy leaf verifier has no zk blinding."
        );
    }
}

#[cfg(feature = "slow-tests")]
pub mod slow_tests {
    use std::path::PathBuf;

    use cairo_vm::vm::runners::cairo_pie::CairoPie;
    use circuit_params::assert_committed_registry_is_up_to_date;
    use circuits::utils::le_u32s_from_bytes;
    use privacy_common::consts::{
        MAX_RECURSIVE_PROOF_UNCOMPRESSED_BYTES, RECURSIVE_PROOF_UNCOMPRESSED_BYTES,
    };
    use privacy_prove::{privacy_recursive_prove, small_proofs_prover};
    use tracing_subscriber::fmt;

    use crate::{
        get_proof_config, get_recursive_circuit_config, get_small_proofs_circuit_registry,
    };

    #[test]
    fn check_recursive_circuit_proof_deserializes() {
        let _ = fmt().with_max_level(tracing::Level::INFO).try_init();

        let project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let pie_path = project_dir.join("../privacy_prove/test_data/privacy_tx_cairo_pie.zip");
        let pie = CairoPie::read_zip_file(&pie_path).unwrap();
        let proof_output = privacy_recursive_prove(pie, &small_proofs_prover().unwrap()).unwrap();
        let (header, compressed_proof) = crate::split_proof_header(&proof_output.proof).unwrap();

        // The config lookup below accepts a root of either registry. A small proof must carry a
        // root of the small one.
        let preprocessed_root = le_u32s_from_bytes(header.preprocessed_root);
        assert!(
            get_small_proofs_circuit_registry()
                .leaf_verifiers
                .iter()
                .any(|leaf_verifier| leaf_verifier.preprocessed_root.0 == preprocessed_root),
            "The small proof's root is not a leaf verifier of the small proofs registry."
        );
        let proof_config =
            get_proof_config(&get_recursive_circuit_config(&preprocessed_root).unwrap());
        let proof_bytes =
            crate::decompress_proof(compressed_proof, MAX_RECURSIVE_PROOF_UNCOMPRESSED_BYTES)
                .unwrap();
        let mut serialized_proof: &[u8] = &proof_bytes;
        circuit_serialize::deserialize::deserialize_proof_with_config(
            &mut serialized_proof,
            &proof_config,
        )
        .unwrap();
        assert!(serialized_proof.is_empty());
    }

    #[test]
    fn check_small_proof_uncompressed_size() {
        let _ = fmt().with_max_level(tracing::Level::INFO).try_init();

        let project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let pie_path = project_dir.join("../privacy_prove/test_data/privacy_tx_cairo_pie.zip");
        let pie = CairoPie::read_zip_file(&pie_path).unwrap();
        let proof_output = privacy_recursive_prove(pie, &small_proofs_prover().unwrap()).unwrap();

        let (_header, compressed_proof) = crate::split_proof_header(&proof_output.proof).unwrap();
        let proof_bytes = zstd::decode_all(compressed_proof).unwrap();
        assert_eq!(
            proof_bytes.len(),
            RECURSIVE_PROOF_UNCOMPRESSED_BYTES,
            "Update RECURSIVE_PROOF_UNCOMPRESSED_BYTES in consts.rs to {}",
            proof_bytes.len()
        );
    }

    #[test]
    fn large_proofs_registry_matches_definition() {
        const LARGE_REGISTRY_PATH: &str =
            "crates/privacy_common/large_proofs_circuit_registry.json";
        const LARGE_REGISTRY_DEFINITION: &str =
            "circuit_registry_definitions/privacy_large_proofs/definition.json";

        assert_committed_registry_is_up_to_date(LARGE_REGISTRY_DEFINITION, LARGE_REGISTRY_PATH);
    }

    #[test]
    fn small_proofs_registry_matches_definition() {
        const SMALL_REGISTRY_PATH: &str =
            "crates/privacy_common/small_proofs_circuit_registry.json";
        const SMALL_REGISTRY_DEFINITION: &str =
            "circuit_registry_definitions/privacy_small_proofs/definition.json";

        assert_committed_registry_is_up_to_date(SMALL_REGISTRY_DEFINITION, SMALL_REGISTRY_PATH);
    }
}
