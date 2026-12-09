use cairo_vm::types::errors::program_errors::ProgramError;
use cairo_vm::types::program::Program;

pub mod program_hashes;

#[cfg(test)]
mod tests;

/// Loads the bundled Cairo bootloader whose execution a registry's leaf circuits verify.
pub fn bootloader_program(is_privacy_registry: bool) -> Result<Program, ProgramError> {
    let bytes: &[u8] = if is_privacy_registry {
        include_bytes!("../programs/privacy_simple_bootloader_compiled.json")
    } else {
        include_bytes!("../programs/leaf_simple_bootloader_compiled.json")
    };
    Program::from_bytes(bytes, Some("main"))
}
