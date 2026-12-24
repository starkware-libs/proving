//! Prover time of `sha256_u32s` of messages filling 1, 16, 256, 1024 and 4096 SHA-256 blocks,
//! proven under [`FriParams::test_params`]. Each size reports the total time of one proof.
//!
//! The total is not proportional to the number of blocks: at every size here the trace stays at the
//! 2^20 rows of the mandatory `verify_bitwise_xor_12` table, the largest component, so each proof
//! pays a fixed cost independent of the message. Dividing a total by its number of blocks therefore
//! mostly measures that fixed cost. The marginal cost of a block is the difference between the
//! totals of two sizes divided by the difference of their numbers of blocks.
//!
//! This bench profile (LTO, one codegen unit) inlines the witness generators' per-row closures into
//! rayon's recursion, so the large sizes also guard against per-row stack frames overflowing a
//! worker thread's stack.

use circuit_prover::prover::CircuitProver;
use circuit_prover::test_utils::build_sha256_context;
use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use stwo::core::fri::FriParams;
use stwo::core::vcs_lifted::blake2_merkle::Blake2sMerkleChannel;

/// The longest message that pads to `n_blocks` 64-byte blocks: the padding takes at least 9 bytes.
fn message(n_blocks: usize) -> Vec<u8> {
    (0..64 * n_blocks - 9).map(|i| (i * 37 + 11) as u8).collect()
}

pub fn sha256_prove(c: &mut Criterion) {
    let mut group = c.benchmark_group("sha256_prove");
    for n_blocks in [1, 16, 256, 1024, 4096] {
        let mut context = build_sha256_context(&message(n_blocks)).finalize(false);
        let prover =
            CircuitProver::<Blake2sMerkleChannel>::new(&mut context, FriParams::test_params());
        // The preprocessed tree is committed once per circuit; keep it out of the measurement.
        prover.prove_circuit(context.values()).unwrap();
        group.bench_function(BenchmarkId::new("blocks", n_blocks), |b| {
            b.iter(|| prover.prove_circuit(context.values()).unwrap())
        });
    }
}

criterion_group!(
    name = sha256;
    config = Criterion::default().sample_size(10);
    targets = sha256_prove);
criterion_main!(sha256);
