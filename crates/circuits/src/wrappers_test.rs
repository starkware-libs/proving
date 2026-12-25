use expect_test::expect;
use rstest::rstest;
use stwo::core::fields::m31::{M31, P};
use stwo::core::fields::qm31::QM31;

use crate::context::{Context, TraceContext, Var};
use crate::ivalue::{IValue, NoValue, qm31_from_u32s};
use crate::ops::{Constant, Guess, guess};
use crate::test_utils::guess_m31_from_u32;
use crate::wrappers::{M31Wrapper, U8Wrapper, U16Wrapper, U32_N_BITS, U32Wrapper};

#[test]
fn test_m31_wrapper_guess_circuit() {
    let mut context = Context::<NoValue>::default();
    let res = M31Wrapper::from(NoValue).guess(&mut context);
    context.finalize_guessed_vars();
    expect!["M31([3])"].assert_eq(&format!("{res:?}"));
    expect![[r#"
        {
            (0 + 0i) + (0 + 0i)u: [0],
            (1 + 0i) + (0 + 0i)u: [1],
            (0 + 0i) + (1 + 0i)u: [2],
        }
    "#]]
    .assert_debug_eq(&context.constants());
    expect![[r#"
        [3] = [3] x [1]
        output [2]

    "#]]
    .assert_debug_eq(&context.circuit);
}

#[test]
fn test_u16_wrapper_guess_circuit() {
    let mut context = Context::<NoValue>::default();
    let res = U16Wrapper::from(NoValue).guess(&mut context);
    context.finalize_guessed_vars();
    expect!["U16([3])"].assert_eq(&format!("{res:?}"));
    expect![[r#"
        {
            (0 + 0i) + (0 + 0i)u: [0],
            (1 + 0i) + (0 + 0i)u: [1],
            (0 + 0i) + (1 + 0i)u: [2],
        }
    "#]]
    .assert_debug_eq(&context.constants());
    expect![[r#"
        [3] = m31_to_u32([3])
        output [2]

    "#]]
    .assert_debug_eq(&context.circuit);
}

#[test]
fn test_u32_wrapper_guess_circuit() {
    let mut context = Context::<NoValue>::default();
    let res = U32Wrapper::from(NoValue).guess(&mut context);
    context.finalize_guessed_vars();
    expect!["U32([7])"].assert_eq(&format!("{res:?}"));
    expect![[r#"
        {
            (0 + 0i) + (0 + 0i)u: [0],
            (1 + 0i) + (0 + 0i)u: [1],
            (0 + 0i) + (1 + 0i)u: [2],
            (0 + 1i) + (0 + 0i)u: [5],
        }
    "#]]
    .assert_debug_eq(&context.constants());
    expect![[r#"
        [7] = [3] + [6]
        [6] = [4] * [5]
        [3] = m31_to_u32([3])
        [4] = m31_to_u32([4])
        output [2]

    "#]]
    .assert_debug_eq(&context.circuit);
}

#[test]
fn test_u8_wrapper_guess_circuit() {
    let mut context = Context::<NoValue>::default();
    let res = U8Wrapper::from(NoValue).guess(&mut context);
    context.finalize_guessed_vars();
    expect!["U8([3])"].assert_eq(&format!("{res:?}"));
    expect![[r#"
        {
            (0 + 0i) + (0 + 0i)u: [0],
            (1 + 0i) + (0 + 0i)u: [1],
            (0 + 0i) + (1 + 0i)u: [2],
            (255 + 0i) + (0 + 0i)u: [6],
        }
    "#]]
    .assert_debug_eq(&context.constants());
    expect![[r#"
        [5] = [3] + [4]
        [5] = [6]
        [3] = m31_to_u32([3])
        [4] = m31_to_u32([4])
        output [2]

    "#]]
    .assert_debug_eq(&context.circuit);
}

#[test]
fn test_u8_wrapper_guess_accepts_every_byte() {
    let mut context = TraceContext::default();
    let bytes: Vec<U8Wrapper<QM31>> = (0..=u8::MAX).map(U8Wrapper::from).collect();
    let byte_vars = bytes.guess(&mut context);
    for (value, byte_var) in (0..=u8::MAX).zip(byte_vars) {
        assert_eq!(context.get(*byte_var.raw()), qm31_from_u32s(value.into(), 0, 0, 0));
    }
    assert!(context.finalize(false).is_circuit_valid());
}

#[test]
fn test_u8_wrapper_guess_rejects_256() {
    let mut context = TraceContext::default();
    U8Wrapper(qm31_from_u32s(256, 0, 0, 0)).guess(&mut context);
    // The complement `255 - 256` is `P - 1`, which fails the 16-bit range check.
    assert!(!context.finalize(false).is_circuit_valid());
}

#[test]
fn test_u8_wrapper_guess_rejects_p_minus_1() {
    let mut context = TraceContext::default();
    U8Wrapper(qm31_from_u32s(P - 1, 0, 0, 0)).guess(&mut context);
    // The complement `255 - (P - 1)` is `256`, which passes its 16-bit range check, and the sum
    // is `255` modulo `P`; only the byte's own 16-bit range check rejects it.
    assert!(!context.finalize(false).is_circuit_valid());
}

#[test]
fn test_u8_wrapper_constant() {
    let mut context = TraceContext::default();
    let byte = U8Wrapper::from(0xab).constant(&mut context);
    assert_eq!(context.get(*byte.raw()), qm31_from_u32s(0xab, 0, 0, 0));
}

#[test]
fn test_u16_wrapper_const_u16() {
    let mut context = TraceContext::default();
    let value = U16Wrapper::const_u16(&mut context, 0xbeef);
    assert_eq!(context.get(*value.raw()), qm31_from_u32s(0xbeef, 0, 0, 0));
}

#[test]
fn test_u16_wrapper_widenings_keep_the_value() {
    let value = U16Wrapper::from(0xbeef);
    assert_eq!(U32Wrapper::from(value), QM31::pack_u32(0xbeef));
    assert_eq!(M31Wrapper::from(value), M31Wrapper::from(M31::from(0xbeef)));
}

#[test]
fn test_u32_wrapper_from_limbs_matches_guess() {
    let mut context = TraceContext::default();
    let low = U16Wrapper::from(0x5678).guess(&mut context);
    let high = U16Wrapper::from(0x1234).guess(&mut context);
    let packed = U32Wrapper::from_limbs(&mut context, low, high);
    let guessed = QM31::pack_u32(0x1234_5678).guess(&mut context);
    assert_eq!(context.get(*packed.raw()), context.get(*guessed.raw()));
    assert!(context.finalize(false).is_circuit_valid());

    // Packing two guessed limbs makes the same circuit as guessing the `u32`.
    let mut limbs_context = Context::<NoValue>::default();
    let low = U16Wrapper::from(NoValue).guess(&mut limbs_context);
    let high = U16Wrapper::from(NoValue).guess(&mut limbs_context);
    U32Wrapper::from_limbs(&mut limbs_context, low, high);
    let mut guess_context = Context::<NoValue>::default();
    U32Wrapper::from(NoValue).guess(&mut guess_context);
    assert_eq!(limbs_context.circuit, guess_context.circuit);
}

#[test]
fn test_u32_wrapper_limbs() {
    let mut context = TraceContext::default();
    let word = QM31::pack_u32(0x1234_5678).guess(&mut context);
    let low = word.low(&mut context);
    let high = word.high(&mut context);
    assert_eq!(context.get(*low.raw()), qm31_from_u32s(0x5678, 0, 0, 0));
    assert_eq!(context.get(*high.raw()), qm31_from_u32s(0x1234, 0, 0, 0));
    assert!(context.finalize(false).is_circuit_valid());
}

#[test]
fn test_u16_wrapper_from_bytes_is_little_endian() {
    let mut context = TraceContext::default();
    let bytes = [0x34, 0x12].map(U8Wrapper::from).guess(&mut context);
    let value = U16Wrapper::from_bytes(&mut context, bytes);
    assert_eq!(context.get(*value.raw()), qm31_from_u32s(0x1234, 0, 0, 0));
    assert!(context.finalize(false).is_circuit_valid());
}

#[test]
fn test_u32_wrapper_from_le_bytes() {
    let mut context = TraceContext::default();
    let [byte_1, byte_3] = [0xcd, 0x7f].map(U8Wrapper::from).guess(&mut context);
    let bytes = [
        U8Wrapper::from(0x01).constant(&mut context),
        byte_1,
        U8Wrapper::from(0x02).constant(&mut context),
        byte_3,
    ];
    let word = U32Wrapper::from_le_bytes(&mut context, bytes);
    assert_eq!(word.get_value(&context), QM31::pack_u32(0x7f02_cd01));
    assert!(context.finalize(false).is_circuit_valid());
}

#[test]
fn test_u32_wrapper_from_be_bytes() {
    let mut context = TraceContext::default();
    let [byte_1, byte_3] = [0xcd, 0x7f].map(U8Wrapper::from).guess(&mut context);
    let bytes = [
        U8Wrapper::from(0x01).constant(&mut context),
        byte_1,
        U8Wrapper::from(0x02).constant(&mut context),
        byte_3,
    ];
    let word = U32Wrapper::from_be_bytes(&mut context, bytes);
    assert_eq!(word.get_value(&context), QM31::pack_u32(0x01cd_027f));
    assert!(context.finalize(false).is_circuit_valid());
}

#[test]
fn test_u32_wrapper_bits() {
    let value = 0xa1b2_c3d4;
    let mut context = TraceContext::default();
    let word = QM31::pack_u32(value).guess(&mut context);
    let bits = word.bits(&mut context);

    for (i, bit) in bits.iter().enumerate() {
        assert_eq!(context.get(*bit.raw()), qm31_from_u32s((value >> i) & 1, 0, 0, 0), "bit {i}");
    }
    assert!(context.finalize(false).is_circuit_valid());
}

#[test]
fn test_u32_wrapper_bits_rejects_a_limb_out_of_range() {
    let mut context = TraceContext::default();
    let word = U32Wrapper::new_unsafe(guess(&mut context, qm31_from_u32s(1 << 16, 0, 0, 0)));
    word.bits(&mut context);
    assert!(!context.finalize(false).is_circuit_valid());
}

#[rstest]
#[case::low_limb(10, 0x3d4)]
#[case::both_limbs(19, 0x0002_c3d4)]
#[case::all(32, 0xa1b2_c3d4)]
#[case::none(0, 0)]
fn test_u32_wrapper_from_bits(#[case] n_bits: usize, #[case] expected: u32) {
    let mut context = TraceContext::default();
    let word = QM31::pack_u32(0xa1b2_c3d4).guess(&mut context);
    let bits = word.bits(&mut context);
    let res = U32Wrapper::from_bits(&mut context, &bits[..n_bits]);
    assert_eq!(res.get_value(&context), QM31::pack_u32(expected));
    assert!(context.finalize(false).is_circuit_valid());
}

#[rstest]
#[case::one(1, 0)]
#[case::some(10, 0x3d4)]
#[case::all(16, 0xc3d4)]
fn test_u16_wrapper_from_bits(#[case] n_bits: usize, #[case] expected: u32) {
    let mut context = TraceContext::default();
    let word = QM31::pack_u32(0xa1b2_c3d4).guess(&mut context);
    let bits = word.bits(&mut context);
    let res = U16Wrapper::from_bits(&mut context, &bits[..n_bits]);
    assert_eq!(context.get(*res.raw()), qm31_from_u32s(expected, 0, 0, 0));
}

#[rstest]
#[case::none(0)]
#[case::too_many(17)]
#[should_panic(expected = "a u16 is made of 1 to 16 bits")]
fn test_u16_wrapper_from_bits_rejects_a_bad_length(#[case] n_bits: usize) {
    let mut context = TraceContext::default();
    let word = QM31::pack_u32(1).guess(&mut context);
    let bits = word.bits(&mut context);
    U16Wrapper::from_bits(&mut context, &bits[..n_bits]);
}

#[test]
#[should_panic(expected = "a u32 holds at most 32 bits, got 33.")]
fn test_u32_wrapper_from_bits_rejects_33_bits() {
    let mut context = TraceContext::default();
    let bits: Vec<M31Wrapper<Var>> =
        (0..U32_N_BITS + 1).map(|_| guess_m31_from_u32(&mut context, 0)).collect();
    U32Wrapper::from_bits(&mut context, &bits);
}
