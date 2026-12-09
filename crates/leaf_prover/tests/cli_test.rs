#![cfg(feature = "slow-tests")]

use std::fs;
use std::process::Command;

use leaf_prover::test_support::leaf_bl_input_json;
use stwo_cairo_utils::file_utils::repo_root;

#[test]
fn run_leaf_prover_binary() {
    let tmp_dir = tempfile::tempdir().expect("Cannot create temporary directory");
    let tmp_dir_path = tmp_dir.path();
    let program_input = tmp_dir_path.join("leaf_input.json");
    let dump_path = tmp_dir_path.join("preimage.json");
    fs::write(&program_input, leaf_bl_input_json(&dump_path, &[11, 13, 17])).unwrap();
    let registry = repo_root().join(
        "crates/stwo_run_and_prove_recursive_tree/test_data/\
         canonical_small_for_tests_circuit_registry.json",
    );
    let output_path = tmp_dir_path.join("leaf_prover_output.json");
    let status = Command::new(env!("CARGO_BIN_EXE_leaf-prover"))
        .arg("--program_input")
        .arg(&program_input)
        .arg("--circuit_registry_json")
        .arg(registry)
        .arg("--output_path")
        .arg(&output_path)
        .status()
        .expect("Cannot get exit status");
    assert!(status.success(), "binary exited with status: {status}");

    let output = fs::read_to_string(output_path).unwrap();
    let expected_output_path =
        repo_root().join("crates/leaf_prover/tests/data/expected_output.json");
    if std::env::var("FIX").is_ok() {
        fs::write(&expected_output_path, &output).unwrap_or_else(|err| {
            panic!("Error writing to {}: {err}", expected_output_path.display())
        });
    } else {
        let expected_output = fs::read_to_string(&expected_output_path)
            .unwrap_or_else(|err| panic!("Cannot read {}: {err}", expected_output_path.display()));
        assert!(
            output == expected_output,
            "Leaf prover output != expected. Run with FIX=1 to fix expected output."
        );
    }
}
