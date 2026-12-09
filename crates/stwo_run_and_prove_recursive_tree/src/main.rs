//! CLI entry point for the recursive circuit-proof tree binary.
//!
//! See `lib.rs` for the algorithm. The CLI takes the leaves list, the circuit prover params, and
//! the root output paths; the rest of the proving configuration is fixed by the canonical
//! circuit shape (see `canonical`).

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::process::ExitCode;

use circuit_registry::CircuitRegistry;
use clap::Parser;
use stwo_cairo_utils::binary_utils::run_binary;
use stwo_run_and_prove_recursive_tree::{
    ProofFormat, RecursiveTreeError, RootOutputPaths, load_leaves,
    stwo_run_and_prove_recursive_tree,
};
use tracing::{Level, info, span};

/// CLI arguments. Names use `snake_case` to match the existing pipeline convention of
/// `--<file_name>=<path>`.
#[derive(Parser, Debug)]
#[clap(author, version, about, long_about = None)]
struct Args {
    /// JSON manifest `{"leaves": ["<path>", ...]}` listing one leaf input file per leaf, in fold
    /// order: a `leaf_prover` output with the backend-injected fields flattened in (see
    /// `LeafInput`). Named `--program_input` to match the sibling binaries' CLI convention.
    #[clap(long = "program_input")]
    program_input: PathBuf,

    /// Output path for the root circuit proof, in the format `--proof_format` selects.
    #[clap(long = "proof_path")]
    proof_path: PathBuf,

    /// Packed tree JSON. Required for poseidon_cairo_verifier and optional for
    /// applicative_circuit.
    #[clap(
        long = "packed_node_tree_path",
        required_if_eq("proof_format", "poseidon_cairo_verifier")
    )]
    packed_node_tree_path: Option<PathBuf>,

    /// The circuit registry of the circuits being folded — the same file the leaf prover ran with.
    /// Supplies the circuit proofs' prover params, the registry's padding target and the
    /// multiverifier circuit hashes every fold proof is held to.
    #[clap(long = "circuit_registry_json")]
    circuit_registry_json: PathBuf,

    /// Maximum number of pair reductions proven in parallel within a layer.
    #[clap(long = "max_concurrency", default_value_t = NonZeroUsize::new(1).unwrap())]
    max_concurrency: NonZeroUsize,

    /// Who consumes the root proof:
    /// - `poseidon_cairo_verifier` emits the felt252 arguments stream of the Cairo circuit
    ///   verifier built with `poseidon252_verifier` (the outer bootloader's), the root proven with
    ///   the Poseidon252 Merkle channel under the registry's `cairo_verifier_root` config. The
    ///   registry must have one.
    /// - `applicative_circuit` takes the first leaf as the aggregator wrapper's and the others as
    ///   its tasks', in the wrapper's task order, proves the applicative unpacking verifier over
    ///   the folded tree, and emits that proof in the `leaf_prover` output format, as the outer
    ///   tree's leaf.
    #[clap(long = "proof_format", value_enum, verbatim_doc_comment)]
    proof_format: ProofFormat,
}

fn main() -> ExitCode {
    run_binary(run, "stwo_run_and_prove_recursive_tree")
}

fn run() -> Result<(), RecursiveTreeError> {
    let _span = span!(Level::INFO, "stwo_run_and_prove_recursive_tree::run").entered();
    let args = Args::parse();
    let leaves = load_leaves(&args.program_input)?;
    let registry = CircuitRegistry::from_path(&args.circuit_registry_json)?;
    info!(n_leaves = leaves.len(), "Starting in-binary recursive circuit-proof tree reduction.");
    stwo_run_and_prove_recursive_tree(
        leaves,
        &registry,
        &RootOutputPaths {
            proof: &args.proof_path,
            packed_node_tree: args.packed_node_tree_path.as_deref(),
        },
        args.max_concurrency,
        args.proof_format,
    )
}
