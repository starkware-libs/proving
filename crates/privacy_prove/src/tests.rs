#[cfg(feature = "slow-tests")]
pub mod slow_tests {
    use std::path::PathBuf;

    use cairo_vm::vm::runners::cairo_pie::CairoPie;
    use privacy_circuit_verify::verify_recursive_circuit;
    use tracing_subscriber::fmt;

    use crate::{privacy_recursive_prove, privacy_recursive_prove_large, small_proofs_prover};

    // TODO(noa): Add a flow test with a PIE that declares only the output builtin, to check that
    // the privacy bootloader's component exercises alone cover every component the circuit needs.
    #[test]
    fn test_privacy_recursive_prove_and_verify() {
        let _ = fmt().with_max_level(tracing::Level::INFO).try_init();

        let project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let pie_path = project_dir.join("test_data/privacy_tx_cairo_pie.zip");
        let pie = CairoPie::read_zip_file(&pie_path).unwrap();

        let prover = small_proofs_prover().unwrap();

        // Prove and verify twice. The first proof fills the prover's precomputes and the second
        // proves from them.
        for _ in 0..2 {
            let proof_output = privacy_recursive_prove(pie.clone(), &prover).unwrap();
            verify_recursive_circuit(&proof_output).unwrap();
        }
    }

    #[test]
    fn test_privacy_recursive_prove_large() {
        let _ = fmt().with_max_level(tracing::Level::INFO).try_init();

        let project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let pie_path = project_dir.join("test_data/privacy_tx_cairo_pie.zip");
        let pie = CairoPie::read_zip_file(&pie_path).unwrap();

        // Prove and verify
        let proof_output = privacy_recursive_prove_large(pie).unwrap();
        verify_recursive_circuit(&proof_output).unwrap();
    }
}
