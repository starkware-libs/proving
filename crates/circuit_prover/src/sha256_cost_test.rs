//! Cost pins of the SHA-256 components: columns per component,
//! padded rows and cells of a one-block circuit, and the proof size with and without SHA-256. A
//! change to any of these numbers shows up here first.

use circuit_verifier::circuit_components::ComponentId;
use circuit_verifier::components::{sha_256_rounds, sha_256_schedule, u_32_add};
use circuits::context::Context;
use circuits_stark_verifier::proof_info::ProofInfo;
use stwo::core::fields::qm31::QM31;
use stwo::core::fri::FriParams;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;

use crate::prover::CircuitProver;
use crate::prover::test::build_fibonacci_context;
use crate::test_utils::build_sha256_context;

/// Columns of one component: base trace, preprocessed, interaction.
#[derive(Debug, PartialEq, Eq)]
struct Columns {
    trace: usize,
    preprocessed: usize,
    interaction: usize,
}

impl Columns {
    fn total(&self) -> usize {
        self.trace + self.preprocessed + self.interaction
    }
}

const SHA256_ROUNDS_COLUMNS: Columns = Columns { trace: 536, preprocessed: 29, interaction: 64 };
const SHA256_SCHEDULE_COLUMNS: Columns = Columns { trace: 656, preprocessed: 25, interaction: 72 };
const U32_ADD_COLUMNS: Columns = Columns { trace: 8, preprocessed: 4, interaction: 20 };
/// Columns a SHA-256 circuit adds to the AIR: the three components' columns, nothing shared.
const SHA256_COLUMNS_ADDED: usize = 1414;
/// Gates per 64-byte block: `sha256_rounds`, `sha256_schedule`, `u32_add`.
const GATES_PER_BLOCK: [usize; 3] = [16, 6, 8];
/// Rows of a one-block circuit, each component padded to a power of two ≥ 16.
const ONE_BLOCK_ROWS: [usize; 3] = [16, 16, 16];
/// Cells (columns × padded rows) of a one-block circuit: 629·16 + 753·16 + 32·16.
const ONE_BLOCK_CELLS: [usize; 3] = [10064, 12048, 512];

/// FRI parameters of a production-sized proof (those of `test_privacy_proof_info`).
fn production_fri_params() -> FriParams {
    FriParams {
        pow_bits: 26,
        log_blowup_factor: 2,
        log_last_layer_degree_bound: 0,
        n_queries: 43,
        fold_step: 4,
        fold_pow_bits: 24,
    }
}

/// The [`ProofInfo`] of `context`'s circuit (padded as the prover pads it) under `fri_params`.
fn proof_info(context: Context<QM31>, fri_params: FriParams) -> ProofInfo {
    let mut context = context.finalize(false);
    let prover = CircuitProver::<Blake2sMerkleChannel>::new(&mut context, fri_params);
    ProofInfo::from_config(&prover.circuit_config().proof_config())
}

#[test]
fn test_sha256_one_block_cost() {
    // The generated evaluators' constants.
    assert_eq!(
        [sha_256_rounds::N_TRACE_COLUMNS, sha_256_rounds::N_INTERACTION_COLUMNS],
        [SHA256_ROUNDS_COLUMNS.trace, SHA256_ROUNDS_COLUMNS.interaction]
    );
    assert_eq!(
        [sha_256_schedule::N_TRACE_COLUMNS, sha_256_schedule::N_INTERACTION_COLUMNS],
        [SHA256_SCHEDULE_COLUMNS.trace, SHA256_SCHEDULE_COLUMNS.interaction]
    );
    assert_eq!(
        [u_32_add::N_TRACE_COLUMNS, u_32_add::N_INTERACTION_COLUMNS],
        [U32_ADD_COLUMNS.trace, U32_ADD_COLUMNS.interaction]
    );

    let mut context = build_sha256_context(b"abc").finalize(false);
    let circuit = context.circuit();
    assert_eq!(
        [circuit.sha256_rounds.len(), circuit.sha256_schedule.len(), circuit.u32_add.len()],
        GATES_PER_BLOCK
    );
    let prover = CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
    let layout = prover.preprocessed_circuit().preprocessed_trace.log_sizes();
    let component_log_sizes = &prover.circuit_config().component_log_sizes;
    let n_preprocessed =
        |prefix: &str| layout.keys().filter(|id| id.id.starts_with(prefix)).count();

    let measured = [
        (ComponentId::Sha256Rounds, "sha256_rounds"),
        (ComponentId::Sha256Schedule, "sha256_schedule"),
        (ComponentId::U32Add, "u32_add"),
    ]
    .map(|(id, prefix)| {
        let log_size = component_log_sizes.get(id).unwrap_or_else(|| panic!("{prefix} is absent"));
        let eval = id.evaluator::<QM31>();
        let columns = Columns {
            trace: eval.trace_columns(),
            preprocessed: n_preprocessed(prefix),
            interaction: eval.interaction_columns(),
        };
        (columns, 1usize << log_size)
    });
    let [rounds, schedule, add] = &measured;
    assert_eq!(rounds.0, SHA256_ROUNDS_COLUMNS);
    assert_eq!(schedule.0, SHA256_SCHEDULE_COLUMNS);
    assert_eq!(add.0, U32_ADD_COLUMNS);
    assert_eq!(measured.each_ref().map(|(_, rows)| *rows), ONE_BLOCK_ROWS);
    assert_eq!(measured.each_ref().map(|(columns, rows)| columns.total() * rows), ONE_BLOCK_CELLS);
    assert_eq!(
        measured.iter().map(|(columns, _)| columns.total()).sum::<usize>(),
        SHA256_COLUMNS_ADDED
    );
}

/// The proof size of a one-block SHA-256 circuit, and that a circuit without SHA-256 gates
/// (fibonacci) pays nothing for the SHA-256 components: its size is that of the eleven-component
/// AIR. The difference in columns between the two is exactly the SHA-256 components' columns.
#[test]
fn test_sha256_proof_info() {
    // The eleven-component AIR, without any SHA-256 component.
    const FIBONACCI_PROOF_BYTES: usize = 306132;
    const FIBONACCI_TEST_PARAMS_PROOF_BYTES: usize = 40796;
    // The one-block ("abc") SHA-256 circuit: 1414 more columns at the same trace size.
    const SHA256_ONE_BLOCK_PROOF_BYTES: usize = 572204;
    const SHA256_ONE_BLOCK_TEST_PARAMS_PROOF_BYTES: usize = 80628;

    let fibonacci = proof_info(build_fibonacci_context(), production_fri_params());
    let sha256 = proof_info(build_sha256_context(b"abc"), production_fri_params());
    println!("fibonacci {fibonacci}");
    println!("sha256 one block {sha256}");
    let fibonacci_test_params = proof_info(build_fibonacci_context(), FriParams::test_params());
    let sha256_test_params = proof_info(build_sha256_context(b"abc"), FriParams::test_params());

    let added: [usize; 4] = std::array::from_fn(|tree| {
        sha256.n_columns_per_trace[tree] - fibonacci.n_columns_per_trace[tree]
    });
    assert_eq!(
        added,
        [
            SHA256_ROUNDS_COLUMNS.preprocessed
                + SHA256_SCHEDULE_COLUMNS.preprocessed
                + U32_ADD_COLUMNS.preprocessed,
            SHA256_ROUNDS_COLUMNS.trace + SHA256_SCHEDULE_COLUMNS.trace + U32_ADD_COLUMNS.trace,
            SHA256_ROUNDS_COLUMNS.interaction
                + SHA256_SCHEDULE_COLUMNS.interaction
                + U32_ADD_COLUMNS.interaction,
            0,
        ]
    );
    assert_eq!(added.iter().sum::<usize>(), SHA256_COLUMNS_ADDED);
    assert_eq!(sha256.log_trace_size, fibonacci.log_trace_size);

    assert_eq!(fibonacci.total_bytes(), FIBONACCI_PROOF_BYTES);
    assert_eq!(fibonacci_test_params.total_bytes(), FIBONACCI_TEST_PARAMS_PROOF_BYTES);
    assert_eq!(sha256.total_bytes(), SHA256_ONE_BLOCK_PROOF_BYTES);
    assert_eq!(sha256_test_params.total_bytes(), SHA256_ONE_BLOCK_TEST_PARAMS_PROOF_BYTES);
}
