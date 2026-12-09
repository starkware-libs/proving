use std::path::Path;

use leaf_prover::prove_leaf::prove_leaf_from_files;

#[test]
#[should_panic(expected = "Cannot read the circuit registry from")]
fn test_missing_circuit_registry_panics() {
    prove_leaf_from_files(&None, Path::new("no_such_registry.json"));
}
