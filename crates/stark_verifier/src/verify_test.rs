use circuits::context::TraceContext;
use circuits::extract_bits::extract_bits;
use circuits::test_utils::{packed_values, simd_from_u32s};
use rstest::rstest;

use crate::verify::shifted_row_counts_plus_one;

#[rstest]
#[case::below_shift(15, 1)]
#[case::at_shift(16, 1)]
#[case::above_shift(17, 2)]
fn test_shifted_row_counts_at_bit_boundary(#[case] width: u32, #[case] expected: u32) {
    let mut context = TraceContext::default();
    let rows = simd_from_u32s(&mut context, vec![1 << (width - 1)]);
    let bits = extract_bits(&mut context, &rows, width);
    let bound = shifted_row_counts_plus_one(&mut context, &bits, rows.len());

    assert_eq!(packed_values(&context, &bound)[0].0.0, expected.into());
    context.validate_circuit();
}
