#[test]
fn test_privacy_bootloader_program_hash_snapshot() {
    use cairo_program_runner_lib::compute_program_hash_chain;
    use cairo_program_runner_lib::types::HashFunc;
    use expect_test::expect;
    use privacy_common::get_privacy_bootloader_program;

    let bootloader_program = get_privacy_bootloader_program().unwrap();
    let stripped_program = bootloader_program.get_stripped_program().unwrap();
    let program_hash = compute_program_hash_chain(&stripped_program, 0, HashFunc::Blake)
        .expect("Failed to compute program hash.");

    // Source code for this compiled privacy bootloader can be found at:
    // repo: https://github.com/starkware-industries/starkware
    // commit: "58466f57d36c66c7d210946db89f046289860f11"
    // Built (with debug info) via the standard BUILD target, then stripped of debug info to keep
    // the checked-in file small, from the starkware repo root:
    //   bazel build
    // //src/starkware/cairo/bootloaders/simple_bootloader:privacy_simple_bootloader_program
    //   jq --indent 4 '.debug_info = null' \
    //     "$(bazel info
    // bazel-bin)/src/starkware/cairo/bootloaders/simple_bootloader/
    // privacy_simple_bootloader_compiled.json" \
    //     > privacy_simple_bootloader_compiled.json
    let expected_hash_str =
        expect!["169617072202372577763609192033090615953548145241272420325800262881167904631"];
    expected_hash_str.assert_eq(&program_hash.to_string());
}

#[cfg(feature = "slow-tests")]
pub mod slow_tests {
    use std::path::PathBuf;
    use std::sync::Arc;

    use cairo_vm::vm::runners::cairo_pie::CairoPie;
    use leaf_prover::precomputes::RecursiveProverPrecomputes;
    use privacy_circuit_verify::verify_recursive_circuit;
    use tracing_subscriber::fmt;

    use crate::{privacy_recursive_prove, privacy_recursive_prove_large};

    // TODO(noa): Add a flow test with a PIE that declares only the output builtin, to check that
    // the privacy bootloader's component exercises alone cover every component the circuit needs.
    #[test]
    fn test_privacy_recursive_prove_and_verify() {
        let _ = fmt().with_max_level(tracing::Level::INFO).try_init();

        let project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let pie_path = project_dir.join("test_data/privacy_tx_cairo_pie.zip");
        let pie = CairoPie::read_zip_file(&pie_path).unwrap();

        let precomputes = Arc::new(RecursiveProverPrecomputes::default());

        // Prove and verify twice. The first proof fills the precomputes and the second proves
        // from them.
        for _ in 0..2 {
            let proof_output = privacy_recursive_prove(pie.clone(), precomputes.clone()).unwrap();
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
