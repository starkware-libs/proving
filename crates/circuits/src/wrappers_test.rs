use expect_test::expect;
use stwo::core::fields::m31::P;
use stwo::core::fields::qm31::QM31;

use crate::context::{Context, TraceContext};
use crate::ivalue::{NoValue, qm31_from_u32s};
use crate::ops::{Constant, Guess};
use crate::wrappers::{M31Wrapper, U8Wrapper, U16Wrapper, U32Wrapper};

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
