use circuit_verifier::circuit_components::ComponentId;

use crate::circuit_air::components::{
    range_check_16, verify_bitwise_xor_4, verify_bitwise_xor_7, verify_bitwise_xor_8,
    verify_bitwise_xor_9, verify_bitwise_xor_12,
};

/// The generated provers of the table components have the fixed log sizes of their ids: the trace
/// of a table component has its declared size.
#[test]
fn test_table_log_sizes_match_fixed_log_size() {
    let table_log_sizes = [
        (ComponentId::VerifyBitwiseXor8, verify_bitwise_xor_8::LOG_SIZE),
        (ComponentId::VerifyBitwiseXor12, verify_bitwise_xor_12::LOG_SIZE),
        (ComponentId::VerifyBitwiseXor4, verify_bitwise_xor_4::LOG_SIZE),
        (ComponentId::VerifyBitwiseXor7, verify_bitwise_xor_7::LOG_SIZE),
        (ComponentId::VerifyBitwiseXor9, verify_bitwise_xor_9::LOG_SIZE),
        (ComponentId::RangeCheck16, range_check_16::LOG_SIZE),
    ];
    for (id, log_size) in table_log_sizes {
        assert_eq!(id.fixed_log_size(), Some(log_size), "{}", id.name());
    }
    // Every component of fixed size is a table component.
    assert!(
        ComponentId::ALL
            .into_iter()
            .filter(|id| id.fixed_log_size().is_some())
            .eq(table_log_sizes.map(|(id, _)| id))
    );
}
