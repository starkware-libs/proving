use std::path::Path;
use std::process::Command;

use tempfile::TempDir;

const BINARY: &str = env!("CARGO_BIN_EXE_stwo-vm-runner");

/// The privacy simple bootloader's input: a task that outputs `[0, 1, 2]` and the path to dump
/// the output preimage to. The task carries the simple output program inline, not as a path, so
/// the run covers that form of a task.
fn privacy_bl_input_json(output_preimage_dump_path: &Path) -> String {
    let task_program_path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../cairo-program-runner-lib/resources/compiled_programs/test_programs/\
         simple_output_compiled.json",
    );
    let task_program: serde_json::Value = serde_json::from_slice(
        &std::fs::read(&task_program_path).expect("failed to read the simple output program"),
    )
    .expect("the simple output program is not valid JSON");
    serde_json::json!({
        "task": {
            "type": "RunProgramTask",
            "program": task_program,
            "program_input": {"output": [0, 1, 2]},
            "program_hash_function": "blake",
        },
        "output_preimage_dump_path": output_preimage_dump_path,
    })
    .to_string()
}

#[test]
fn runs_with_all_optional_args() {
    let tempdir = TempDir::new().expect("failed to create tempdir");
    let exec_resources = tempdir.path().join("execution_resources.json");
    let prover_input = tempdir.path().join("prover_input.json");
    let vm_exec_resources = tempdir.path().join("vm_execution_resources.json");
    let output_preimage_dump = tempdir.path().join("output_preimage_dump.json");

    let program = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../compiled_cairo_programs/privacy_simple_bootloader_compiled.json");
    let program_input = tempdir.path().join("bl_input.json");
    std::fs::write(&program_input, privacy_bl_input_json(&output_preimage_dump))
        .expect("failed to write the program input");

    let output = Command::new(BINARY)
        .args([
            "--program",
            program.to_str().unwrap(),
            "--program_input",
            program_input.to_str().unwrap(),
            "--layout",
            "all_cairo_stwo",
            "--output_execution_resources_path",
            exec_resources.to_str().unwrap(),
            "--output_prover_input_path",
            prover_input.to_str().unwrap(),
            "--output_vm_execution_resources_path",
            vm_exec_resources.to_str().unwrap(),
            "--secure_run",
        ])
        .output()
        .expect("failed to spawn vm-runner");

    assert!(
        output.status.success(),
        "vm-runner exited with {}:\nstdout:\n{}\nstderr:\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );

    for path in [&exec_resources, &prover_input, &vm_exec_resources, &output_preimage_dump] {
        let bytes = std::fs::read(path)
            .unwrap_or_else(|e| panic!("failed to read output file {path:?}: {e}"));
        serde_json::from_slice::<serde_json::Value>(&bytes)
            .unwrap_or_else(|e| panic!("output file {path:?} is not valid JSON: {e}"));
    }
}
