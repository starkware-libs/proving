use std::path::Path;

use stwo_cairo_utils::file_utils::repo_root;

/// The leaf bootloader's input: one simple-output task over `task_output` with a blake program
/// hash, the path to dump the output preimage to, and blake as the output hash.
pub fn leaf_bl_input_json(dump_path: &Path, task_output: &[u32]) -> String {
    let task_path =
        repo_root().join("crates/compiled_cairo_programs/programs/simple_output_compiled.json");
    serde_json::to_string_pretty(&serde_json::json!({
        "task": {
            "type": "RunProgramTask",
            "path": task_path.to_str().unwrap(),
            "program_input": {"output": task_output},
            "program_hash_function": "blake",
        },
        "fact_topologies_path": null,
        "output_preimage_dump_path": dump_path.to_str().unwrap(),
        "output_hash_func": "blake",
    }))
    .unwrap()
}
