use stwo::core::fields::qm31::QM31;

use crate::context::TraceContext;
use crate::ivalue::IValue;
use crate::ops::{Constant, Guess};
use crate::utils::{pack_be_u32s, words_from_be_bytes, words_from_le_bytes};
use crate::wrappers::U8Wrapper;

#[test]
fn test_words_from_le_bytes_pads_the_last_word_with_high_zero_bytes() {
    let mut context = TraceContext::default();
    let [byte_1, byte_3, byte_4] = [0xab, 0xcd, 0x7f].map(U8Wrapper::from).guess(&mut context);
    let bytes = [
        U8Wrapper::from(0x01).constant(&mut context),
        byte_1,
        U8Wrapper::from(0x02).constant(&mut context),
        byte_3,
        byte_4,
    ];
    let words = words_from_le_bytes(&mut context, &bytes);

    let [first, second] = words.as_slice() else { panic!("expected two words, got {words:?}") };
    assert_eq!(first.get_value(&context), QM31::pack_u32(0xcd02_ab01));
    assert_eq!(second.get_value(&context), QM31::pack_u32(0x7f));
    // The zero padding adds no gate: the last word is its only byte's variable.
    assert_eq!(second.raw(), byte_4.raw());
    assert!(context.finalize(false).is_circuit_valid());
}

#[test]
fn test_words_from_be_bytes_pads_the_last_word_with_low_zero_bytes() {
    let mut context = TraceContext::default();
    let [byte_1, byte_3, byte_4] = [0xab, 0xcd, 0x7f].map(U8Wrapper::from).guess(&mut context);
    let bytes = [
        U8Wrapper::from(0x01).constant(&mut context),
        byte_1,
        U8Wrapper::from(0x02).constant(&mut context),
        byte_3,
        byte_4,
    ];
    let words = words_from_be_bytes(&mut context, &bytes);

    let [first, second] = words.as_slice() else { panic!("expected two words, got {words:?}") };
    assert_eq!(first.get_value(&context), QM31::pack_u32(0x01ab_02cd));
    assert_eq!(second.get_value(&context), QM31::pack_u32(0x7f00_0000));
    assert!(context.finalize(false).is_circuit_valid());
}

#[test]
fn test_words_from_bytes_of_no_bytes() {
    let mut context = TraceContext::default();
    assert_eq!(words_from_le_bytes(&mut context, &[]), vec![]);
    assert_eq!(words_from_be_bytes(&mut context, &[]), vec![]);
}

#[test]
fn test_pack_be_u32s() {
    assert_eq!(pack_be_u32s(&[]), Vec::<u32>::new());
    assert_eq!(pack_be_u32s(&[1, 2, 3, 4, 5, 6, 7, 8]), vec![0x01020304, 0x05060708]);
    // A partial last word is padded with zero low bytes.
    assert_eq!(pack_be_u32s(&[1, 2, 3, 4, 5]), vec![0x01020304, 0x05000000]);
}
