use circuits::context::{FinalizedContext, TraceContext};
use circuits::ivalue::IValue;
use circuits::ops::Guess;
use circuits::sha256::{SHA256_IV, sha256_compress, u32_add};
use circuits::wrappers::U32Wrapper;
use stwo::core::fields::qm31::QM31;

use crate::N_LANES;
use crate::finalize::{
    ComponentSizes, compute_padded_sizes, pad_context, padded_sizes, raw_component_sizes,
};

/// Sizes with every component empty except `qm31_ops`.
fn only_qm31_ops(qm31_ops: usize) -> ComponentSizes {
    ComponentSizes { qm31_ops, ..ComponentSizes::ZERO }
}

/// The sizes of the three SHA-256 components, as `(u32_add, sha256_schedule, sha256_rounds)`.
fn sha256_sizes(sizes: &ComponentSizes) -> (usize, usize, usize) {
    (sizes.u32_add, sizes.sha256_schedule, sizes.sha256_rounds)
}

/// An empty finalized circuit: no gates beyond those `finalize` adds.
fn empty_context() -> FinalizedContext<QM31> {
    TraceContext::default().finalize(false)
}

/// A finalized circuit whose only SHA-256 gates are `n_adds` `u32_add` gates of guessed words.
fn u32_add_context(n_adds: usize) -> FinalizedContext<QM31> {
    let mut ctx = TraceContext::default();
    for i in 0..n_adds {
        let [a, b] = [i as u32, 0x8000_0000].map(QM31::pack_u32).guess(&mut ctx);
        u32_add(&mut ctx, a, b);
    }
    ctx.finalize(false)
}

/// A finalized circuit of `n_blocks` chained SHA-256 compressions of guessed state and blocks
/// (8 + 16 input wires per block).
pub(crate) fn sha256_context(n_blocks: usize) -> FinalizedContext<QM31> {
    let mut ctx = TraceContext::default();
    let mut state = SHA256_IV.map(QM31::pack_u32).guess(&mut ctx);
    for block_idx in 0..n_blocks {
        let block: [u32; 16] = std::array::from_fn(|i| {
            u32::try_from(block_idx * 16 + i).unwrap().wrapping_mul(0x9e37_79b9)
        });
        let block: [U32Wrapper<_>; 16] = block.map(QM31::pack_u32).guess(&mut ctx);
        state = sha256_compress(&mut ctx, state, block);
    }
    ctx.finalize(false)
}

/// Empty non-SHA-256 components still get `N_LANES` rows; an empty SHA-256 component is absent
/// and gets none.
#[test]
fn test_padded_sizes_leave_empty_sha256_absent() {
    let expected = ComponentSizes {
        eq: N_LANES,
        qm31_ops: 32,
        m31_to_u32: N_LANES,
        triple_xor: N_LANES,
        blake_g_gate: N_LANES,
        ..ComponentSizes::ZERO
    };
    assert_eq!(padded_sizes(&only_qm31_ops(17)), expected);
    assert_eq!(
        padded_sizes(&only_qm31_ops(0)),
        ComponentSizes { qm31_ops: N_LANES, ..expected.clone() }
    );

    // A present SHA-256 component is padded as usual.
    let sizes = ComponentSizes { u32_add: 3, sha256_rounds: 17, ..only_qm31_ops(17) };
    assert_eq!(sha256_sizes(&padded_sizes(&sizes)), (N_LANES, 0, 32));
}

#[test]
fn test_pad_context_empty_leaves_sha256_absent() {
    let mut context = empty_context();
    pad_context(&mut context);
    let sizes = raw_component_sizes(&context);
    assert_eq!(sha256_sizes(&sizes), (0, 0, 0));
    assert_eq!(sizes.blake_g_gate, N_LANES);
    assert!(
        sizes.to_string().ends_with("u32_add=absent, sha256_schedule=absent, sha256_rounds=absent")
    );
    context.validate_circuit();
    context.circuit().check_yields();
}

/// A circuit with only `u32_add` gates pads `u32_add` and leaves the other two SHA-256
/// components absent.
#[test]
fn test_pad_context_only_u32_add() {
    let mut context = u32_add_context(3);
    assert_eq!(sha256_sizes(&raw_component_sizes(&context)), (3, 0, 0));
    let target = compute_padded_sizes(&context);
    assert_eq!(sha256_sizes(&target), (N_LANES, 0, 0));

    pad_context(&mut context);
    assert_eq!(raw_component_sizes(&context), target);
    context.validate_circuit();
    context.circuit().check_yields();
}

/// Pads a circuit of `n_blocks` SHA-256 compressions and checks the raw and padded sizes of the
/// three SHA-256 components, and that the padded circuit (padding gates included) still holds.
fn check_sha256_padding(
    n_blocks: usize,
    raw: (usize, usize, usize),
    padded: (usize, usize, usize),
) {
    let mut context = sha256_context(n_blocks);
    assert_eq!(sha256_sizes(&raw_component_sizes(&context)), raw);

    let target = compute_padded_sizes(&context);
    pad_context(&mut context);
    let after = raw_component_sizes(&context);
    assert_eq!(after, target);
    assert_eq!(sha256_sizes(&after), padded);
    context.validate_circuit();
    context.circuit().check_yields();
}

#[test]
fn test_pad_context_one_sha256_block() {
    check_sha256_padding(1, (8, 6, 16), (16, 16, 16));
}

#[test]
fn test_pad_context_three_sha256_blocks() {
    check_sha256_padding(3, (24, 18, 48), (32, 32, 64));
}

#[test]
fn test_display() {
    let sizes =
        ComponentSizes { eq: 2, qm31_ops: 17, triple_xor: 16, u32_add: 5, ..ComponentSizes::ZERO };
    assert_eq!(
        sizes.to_string(),
        "eq= 2 (log: 1),  qm31_ops=17 (log: 5), m31_to_u32= 0 (log: 0), triple_xor=16 (log: 4), \
         blake_g_gate= 0 (log: 0), u32_add= 5 (log: 3), sha256_schedule=absent, \
         sha256_rounds=absent"
    );
}
