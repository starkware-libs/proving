use circuit_common::finalize::{ComponentSizes, compute_padded_sizes, raw_component_sizes};
use circuit_common::preprocessed::layout_from_component_sizes;
use circuit_prover::test_utils::build_sha256_context;
use circuits::context::TraceContext;
use itertools::Itertools;

use super::*;

/// The number of rows a non-SHA circuit gets per unit of `n_padding`: every `add_into` call in
/// the `*_zk_blinding` functions adds a qm31_ops row. Per call of:
const QM31_OPS_ROWS_PER_UNIT: usize = 3 * QM31_OPS_BLINDING_FACTOR // qm31_zk_blinding.
    + EQ_BLINDING_FACTOR // eq_zk_blinding.
    + 3 * TRIPLE_XOR_BLINDING_FACTOR // triple_xor_zk_blinding.
    + M31_TO_U32_BLINDING_FACTOR // m31_to_u32_zk_blinding.
    + 6 * BLAKE_G_GATE_BLINDING_FACTOR; // blake_g_gate_zk_blinding.

/// The extra qm31_ops rows per unit of `n_padding` when the SHA-256 components are present. Per
/// call of:
const SHA256_QM31_OPS_ROWS_PER_UNIT: usize = 2 * U32_ADD_BLINDING_FACTOR // u32_add_zk_blinding.
    + 16 * SHA256_SCHEDULE_BLINDING_FACTOR // sha256_schedule_zk_blinding.
    + 12 * SHA256_ROUNDS_BLINDING_FACTOR; // sha256_rounds_zk_blinding.

/// Pins the blinding factors derived from the generated column counts of the SHA-256 components.
#[test]
fn test_sha256_blinding_factors() {
    assert_eq!(U32_ADD_N_RANDOM_BITS, 64);
    assert_eq!(SHA256_SCHEDULE_N_RANDOM_BITS, 512);
    assert_eq!(SHA256_ROUNDS_N_RANDOM_BITS, 384);
    // ceil(columns * 31 / random bits): (8 + 20) * 31 / 64, (656 + 72) * 31 / 512,
    // (536 + 64) * 31 / 384.
    assert_eq!(U32_ADD_BLINDING_FACTOR, 14);
    assert_eq!(SHA256_SCHEDULE_BLINDING_FACTOR, 45);
    assert_eq!(SHA256_ROUNDS_BLINDING_FACTOR, 49);
}

/// Checks the number of rows `add_zk_blinding` adds to each component of a circuit without
/// SHA-256 gates: no SHA-256 rows, so the SHA-256 entries of the padded sizes stay 0 (absent) and
/// the preprocessed layout keeps the same set of columns. The padded sizes of the other
/// components, and so the log sizes of their columns, may grow.
#[test]
fn test_add_zk_blinding_row_counts() {
    const N_PADDING: usize = 3;

    let mut context = TraceContext::default().finalize(false);
    let before = raw_component_sizes(&context);
    let padded_before = compute_padded_sizes(&context);
    add_zk_blinding(&mut context, [7; 32], N_PADDING);
    let after = raw_component_sizes(&context);
    let padded_after = compute_padded_sizes(&context);

    assert_eq!(
        after.zip(&before, |after, before| after - before),
        ComponentSizes {
            eq: N_PADDING * EQ_BLINDING_FACTOR,
            qm31_ops: N_PADDING * QM31_OPS_ROWS_PER_UNIT,
            m31_to_u32: N_PADDING * M31_TO_U32_BLINDING_FACTOR,
            triple_xor: N_PADDING * TRIPLE_XOR_BLINDING_FACTOR,
            blake_g_gate: N_PADDING * BLAKE_G_GATE_BLINDING_FACTOR,
            ..ComponentSizes::ZERO
        }
    );
    assert_eq!((after.u32_add, after.sha256_schedule, after.sha256_rounds), (0, 0, 0));
    assert_eq!(
        (padded_after.u32_add, padded_after.sha256_schedule, padded_after.sha256_rounds),
        (0, 0, 0)
    );
    // The preprocessed layout has the same columns: blinding adds no column of an absent
    // component. Compared as sorted lists of ids: the layout is ordered by log size, which
    // blinding may change, so the column order is not part of the claim.
    let layout_columns = |sizes: &ComponentSizes| {
        layout_from_component_sizes(sizes)
            .keys()
            .map(|column| column.id.clone())
            .sorted()
            .collect_vec()
    };
    assert_eq!(layout_columns(&padded_after), layout_columns(&padded_before));
    context.validate_circuit();
}

/// Checks the number of rows `add_zk_blinding` adds to each component of a circuit with SHA-256
/// gates, and that every blinding row is a valid row (the blinded circuit passes `check`).
#[test]
fn test_add_zk_blinding_row_counts_sha256() {
    const N_PADDING: usize = 2;

    // One SHA-256 hash of a one-block message, so the three SHA-256 components are present.
    let mut context = build_sha256_context(b"abc").finalize(false);
    let before = raw_component_sizes(&context);
    assert!(
        [before.u32_add, before.sha256_schedule, before.sha256_rounds].iter().all(|&rows| rows > 0)
    );
    add_zk_blinding(&mut context, [7; 32], N_PADDING);
    let after = raw_component_sizes(&context);

    assert_eq!(
        after.zip(&before, |after, before| after - before),
        ComponentSizes {
            eq: N_PADDING * EQ_BLINDING_FACTOR,
            qm31_ops: N_PADDING * (QM31_OPS_ROWS_PER_UNIT + SHA256_QM31_OPS_ROWS_PER_UNIT),
            m31_to_u32: N_PADDING * M31_TO_U32_BLINDING_FACTOR,
            triple_xor: N_PADDING * TRIPLE_XOR_BLINDING_FACTOR,
            blake_g_gate: N_PADDING * BLAKE_G_GATE_BLINDING_FACTOR,
            u32_add: N_PADDING * U32_ADD_BLINDING_FACTOR,
            sha256_schedule: N_PADDING * SHA256_SCHEDULE_BLINDING_FACTOR,
            sha256_rounds: N_PADDING * SHA256_ROUNDS_BLINDING_FACTOR,
        }
    );
    context.validate_circuit();
}
