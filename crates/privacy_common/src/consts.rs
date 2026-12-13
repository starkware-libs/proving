/// Uncompressed size in bytes of the serialized recursive circuit proof.
pub const RECURSIVE_PROOF_UNCOMPRESSED_BYTES: usize = 263_788;

/// Multiplicative safety factor applied to the proof size constant to derive the decompression
/// limit used in `verify_recursive_circuit` as zip-bomb protection.
pub const PROOF_MAX_DECOMPRESSED_RATIO: usize = 2;

/// Maximum allowed uncompressed size in bytes when decompressing the recursive circuit proof.
/// Used in `verify_recursive_circuit` to prevent zip-bomb attacks.
pub const MAX_RECURSIVE_PROOF_UNCOMPRESSED_BYTES: usize =
    RECURSIVE_PROOF_UNCOMPRESSED_BYTES * PROOF_MAX_DECOMPRESSED_RATIO;

pub const LARGE_PROOFS_CIRCUIT_REGISTRY_JSON: &str =
    include_str!("../large_proofs_circuit_registry.json");
pub const SMALL_PROOFS_CIRCUIT_REGISTRY_JSON: &str =
    include_str!("../small_proofs_circuit_registry.json");
