use std::fmt::Debug;

use itertools::{Itertools, chain};
use stwo::core::fields::m31::{M31, P};
use stwo::core::fields::qm31::QM31;

use crate::context::{Context, GuessVar, Var};
use crate::eval;
use crate::extract_bits::{combine_bits, extract_bits};
use crate::ivalue::{IValue, NoValue, qm31_from_u32s};
use crate::ops::{CircuitOps, Constant, Guess, add, eq, guess_m31, mul, sub};
use crate::simd::get_coord;

/// The number of bytes in a `u32`.
pub const U32_N_BYTES: usize = 4;

/// The number of bits in a `u32`.
pub const U32_N_BITS: usize = 32;

#[cfg(test)]
#[path = "wrappers_test.rs"]
pub mod test;

/// Represents a value that should be in the base field `M31`.
///
/// Using the [Guess] trait on [M31Wrapper] and gates that guarantee that the guessed value is
/// indeed in the base field `M31`.
#[derive(Clone, Copy, PartialEq)]
pub struct M31Wrapper<T>(T);

impl<T> M31Wrapper<T> {
    pub fn raw(&self) -> &T {
        &self.0
    }

    pub fn new_unsafe(var: T) -> Self {
        Self(var)
    }
}

impl From<M31> for M31Wrapper<QM31> {
    fn from(value: M31) -> Self {
        M31Wrapper(value.into())
    }
}

impl M31Wrapper<Var> {
    /// Creates a constant `Var` with the given `M31` value.
    pub fn const_m31(context: &mut Context<impl IValue>, value: M31) -> M31Wrapper<Var> {
        Self(context.constant(value.into()))
    }

    pub fn const_from_u32(context: &mut Context<impl IValue>, value: u32) -> M31Wrapper<Var> {
        assert!(value < P, "{value} is >= P");
        Self::const_m31(context, value.into())
    }
}

impl From<NoValue> for M31Wrapper<NoValue> {
    fn from(_: NoValue) -> Self {
        M31Wrapper(NoValue)
    }
}

/// Widens a `u16` to the base field at no cost: a `u16` is stored as `(value, 0, 0, 0)`, which is
/// in `M31`.
impl<T> From<U16Wrapper<T>> for M31Wrapper<T> {
    fn from(value: U16Wrapper<T>) -> Self {
        Self(value.0)
    }
}

impl<Value: IValue> M31Wrapper<Value> {
    /// Embeds a base-field element into a wrapped value (returns `M31Wrapper<impl IValue>`).
    pub fn from_m31(value: M31) -> Self {
        Self(Value::from_qm31(value.into()))
    }
}

impl<Value: IValue> Guess<Value> for M31Wrapper<Value> {
    type Target = M31Wrapper<Var>;

    fn guess(&self, context: &mut Context<Value>) -> Self::Target {
        // `guess_m31` constrains the guessed variable to the base field `M31` during
        // finalization, so no further masking is required here.
        guess_m31(context, *self)
    }
}

impl<Value: IValue> Constant<Value> for M31Wrapper<QM31> {
    type Target = M31Wrapper<Var>;

    fn constant(&self, context: &mut Context<Value>) -> Self::Target {
        M31Wrapper(context.constant(self.0))
    }
}

impl<T: Debug> Debug for M31Wrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "M31({:?})", self.0)
    }
}

impl CircuitOps for M31Wrapper<Var> {
    fn add(context: &mut Context<impl IValue>, a: Self, b: Self) -> Self {
        Self(add(context, *a.raw(), *b.raw()))
    }

    fn sub(context: &mut Context<impl IValue>, a: Self, b: Self) -> Self {
        Self(sub(context, *a.raw(), *b.raw()))
    }

    fn mul(context: &mut Context<impl IValue>, a: Self, b: Self) -> Self {
        Self(mul(context, *a.raw(), *b.raw()))
    }

    fn zero(context: &mut Context<impl IValue>, _like: &Self) -> Self {
        Self(context.zero())
    }

    fn one(context: &mut Context<impl IValue>, _like: &Self) -> Self {
        Self(context.one())
    }
}

/// Represents a value that should be an 8-bit unsigned integer.
///
/// A `u8` is stored in a single `M31` limb as `(value, 0, 0, 0)`. A variable of this type is made
/// only by [Guess], which range-constrains it to `[0, 2^8)`, or by [Constant].
#[derive(Clone, Copy, PartialEq)]
pub struct U8Wrapper<T>(T);

impl<T> U8Wrapper<T> {
    pub fn raw(&self) -> &T {
        &self.0
    }
}

impl<Value: IValue> U8Wrapper<Value> {
    /// Embeds a `u8` into a wrapped value, as `(value, 0, 0, 0)`.
    pub fn from_u8(value: u8) -> Self {
        Self(Value::from_qm31(qm31_from_u32s(value.into(), 0, 0, 0)))
    }
}

impl From<u8> for U8Wrapper<QM31> {
    fn from(value: u8) -> Self {
        Self::from_u8(value)
    }
}

impl From<NoValue> for U8Wrapper<NoValue> {
    fn from(_: NoValue) -> Self {
        Self(NoValue)
    }
}

impl<Value: IValue> Guess<Value> for U8Wrapper<Value> {
    type Target = U8Wrapper<Var>;

    /// Guesses the byte and `255 - byte`, each as a [U16Wrapper], and constrains their sum to
    /// `255`. Both range checks are needed: each forces its value below `2^16`, so the sum is
    /// below `2^17 < P` and equals `255` without wrapping, which forces the byte into `[0, 2^8)`.
    /// A byte in `[256, 2^16)` is rejected by the complement's check, since `255 - byte` wraps to
    /// at least `P - 2^16`; a byte of `2^16` or more is rejected by its own check (for `P - 1` the
    /// complement is `256`, which passes).
    fn guess(&self, context: &mut Context<Value>) -> Self::Target {
        let byte = U16Wrapper::new_unsafe(self.0).guess(context);
        let complement_value = Value::from_qm31(qm31_from_u32s(255, 0, 0, 0)) - self.0;
        let complement = U16Wrapper::new_unsafe(complement_value).guess(context);
        let sum = add(context, *byte.raw(), *complement.raw());
        let max_byte = context.constant(qm31_from_u32s(255, 0, 0, 0));
        eq(context, sum, max_byte);
        U8Wrapper(*byte.raw())
    }
}

impl<Value: IValue> Constant<Value> for U8Wrapper<QM31> {
    type Target = U8Wrapper<Var>;

    fn constant(&self, context: &mut Context<Value>) -> Self::Target {
        U8Wrapper(context.constant(self.0))
    }
}

impl<T: Debug> Debug for U8Wrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "U8({:?})", self.0)
    }
}

/// Represents a value that should be a 16-bit unsigned integer.
///
/// A `u16` is stored in a single `M31` limb as `(value, 0, 0, 0)`. Using the [Guess] trait on
/// [U16Wrapper] guesses that limb and range-constrains it to `[0, 2^16)` during finalization, so
/// the guessed value is guaranteed to be a valid `u16`.
#[derive(Clone, Copy, PartialEq)]
pub struct U16Wrapper<T>(T);

impl<T> U16Wrapper<T> {
    pub fn raw(&self) -> &T {
        &self.0
    }

    pub fn new_unsafe(var: T) -> Self {
        Self(var)
    }
}

impl<Value: IValue> U16Wrapper<Value> {
    /// Embeds a `u16` into a wrapped value, as `(value, 0, 0, 0)`.
    pub fn from_u16(value: u16) -> Self {
        Self(Value::from_qm31(qm31_from_u32s(value.into(), 0, 0, 0)))
    }
}

impl From<u16> for U16Wrapper<QM31> {
    fn from(value: u16) -> Self {
        Self(qm31_from_u32s(value.into(), 0, 0, 0))
    }
}

impl From<NoValue> for U16Wrapper<NoValue> {
    fn from(_: NoValue) -> Self {
        Self(NoValue)
    }
}

impl U16Wrapper<Var> {
    /// Creates a constant [Var] with the given `u16` value, as `(value, 0, 0, 0)`.
    pub fn const_u16(context: &mut Context<impl IValue>, value: u16) -> U16Wrapper<Var> {
        Self(context.constant(qm31_from_u32s(value.into(), 0, 0, 0)))
    }

    /// Returns the `u16` `low + 256 * high` of its two little-endian bytes.
    pub fn from_bytes(
        context: &mut Context<impl IValue>,
        [low, high]: [U8Wrapper<Var>; 2],
    ) -> U16Wrapper<Var> {
        let base = context.constant(qm31_from_u32s(256, 0, 0, 0));
        // Two bytes make at most `2^16 - 1`.
        Self(eval!(context, (*low.raw()) + ((*high.raw()) * (base))))
    }

    /// Packs little-endian `bits` into a `u16`, returning `Σ bits[i] * (1 << i)`.
    ///
    /// Assumes each `bits[i]` is 0 or 1, as [extract_bits] makes them. `bits` must have between 1
    /// and 16 elements.
    pub fn from_bits(context: &mut Context<impl IValue>, bits: &[M31Wrapper<Var>]) -> Self {
        assert!(
            (1..=16).contains(&bits.len()),
            "a u16 is made of 1 to 16 bits, got {}.",
            bits.len()
        );
        // A sum of at most 16 bits is in `[0, 2^16)`.
        Self(*combine_bits(context, bits).raw())
    }
}

impl<Value: IValue> Guess<Value> for U16Wrapper<Value> {
    type Target = U16Wrapper<Var>;

    fn guess(&self, context: &mut Context<Value>) -> Self::Target {
        // The guessed variable is range-constrained to `[0, 2^16)` during finalization (see
        // `Context::finalize_guessed_vars`), so no further masking is required here.
        context.stats.guess += 1;
        let out = context.new_var(*self.raw());
        context.guessed_vars.as_mut().unwrap().push(GuessVar::U16(out));
        U16Wrapper(out)
    }
}

impl<T: Debug> Debug for U16Wrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "U16({:?})", self.0)
    }
}

/// Represents a value that should be a 32-bit unsigned integer.
///
/// A `u32` is packed into a `QM31` as `(low_u16, high_u16, 0, 0)` (see
/// [`IValue::pack_u32`]). Using the [Guess] trait on [U32Wrapper] guesses the two 16-bit limbs
/// separately — each range-constrained to `[0, 2^16)` as a [U16Wrapper] — and recombines them, so
/// the guessed value is guaranteed to be a valid `u32`.
#[derive(Clone, Copy, PartialEq)]
pub struct U32Wrapper<T>(T);

impl<T> U32Wrapper<T> {
    pub fn raw(&self) -> &T {
        &self.0
    }

    pub fn new_unsafe(var: T) -> Self {
        Self(var)
    }
}

impl U32Wrapper<NoValue> {
    pub fn no_value() -> Self {
        Self(NoValue)
    }
}

impl<Value: IValue> U32Wrapper<Value> {
    /// Converts a [U32Wrapper<QM31>] into a [U32Wrapper<impl IValue>].
    pub fn from_u32wrapper_qm31(value: U32Wrapper<QM31>) -> Self {
        Self(Value::from_qm31(*value.raw()))
    }
}

impl From<NoValue> for U32Wrapper<NoValue> {
    fn from(_: NoValue) -> Self {
        Self(NoValue)
    }
}

/// Widens a `u16` to a `u32` at no cost: a `u16` stored as `(value, 0, 0, 0)` is also the packing
/// `(low_u16, high_u16, 0, 0)` of the `u32` `value`, with a zero high limb.
impl<T> From<U16Wrapper<T>> for U32Wrapper<T> {
    fn from(value: U16Wrapper<T>) -> Self {
        Self(value.0)
    }
}

impl U32Wrapper<Var> {
    /// Creates a constant [Var] with the given `u32` value (represented as `low + i * high`).
    pub fn const_u32(context: &mut Context<impl IValue>, value: u32) -> U32Wrapper<Var> {
        QM31::pack_u32(value).constant(context)
    }

    pub fn get_value<Value: IValue>(self, context: &Context<Value>) -> U32Wrapper<Value> {
        U32Wrapper(context.get(self.0))
    }

    /// Returns the `u32` `low + 2^16 * high`, packed as `low + high * i`.
    pub fn from_limbs(
        context: &mut Context<impl IValue>,
        low: U16Wrapper<Var>,
        high: U16Wrapper<Var>,
    ) -> U32Wrapper<Var> {
        let i = context.i();
        // Two limbs in `[0, 2^16)` make a valid `u32` packing.
        U32Wrapper(eval!(context, (*low.raw()) + ((*high.raw()) * (i))))
    }

    /// Returns the `u32` whose little-endian bytes are `bytes`.
    pub fn from_le_bytes(
        context: &mut Context<impl IValue>,
        [byte_0, byte_1, byte_2, byte_3]: [U8Wrapper<Var>; U32_N_BYTES],
    ) -> U32Wrapper<Var> {
        let low = U16Wrapper::from_bytes(context, [byte_0, byte_1]);
        let high = U16Wrapper::from_bytes(context, [byte_2, byte_3]);
        Self::from_limbs(context, low, high)
    }

    /// Returns the `u32` whose big-endian bytes are `bytes`.
    pub fn from_be_bytes(
        context: &mut Context<impl IValue>,
        [byte_3, byte_2, byte_1, byte_0]: [U8Wrapper<Var>; U32_N_BYTES],
    ) -> U32Wrapper<Var> {
        Self::from_le_bytes(context, [byte_0, byte_1, byte_2, byte_3])
    }

    /// Packs little-endian `bits` into a `u32`, returning `Σ bits[i] * (1 << i)`.
    ///
    /// Assumes each `bits[i]` is 0 or 1, as [extract_bits] makes them. `bits` must have at most 32
    /// elements: the first 16 make the low limb, the rest the high limb. No bits give zero.
    pub fn from_bits(context: &mut Context<impl IValue>, bits: &[M31Wrapper<Var>]) -> Self {
        assert!(
            bits.len() <= U32_N_BITS,
            "a u32 holds at most {U32_N_BITS} bits, got {}.",
            bits.len()
        );
        let (low_bits, high_bits) = bits.split_at(bits.len().min(16));
        // A limb with no bits is the canonical zero, which the arithmetic skips.
        let [low, high] = [low_bits, high_bits].map(|limb_bits| {
            if limb_bits.is_empty() {
                U16Wrapper(context.zero())
            } else {
                U16Wrapper::from_bits(context, limb_bits)
            }
        });
        Self::from_limbs(context, low, high)
    }

    /// Returns the low 16-bit limb of the `u32`.
    ///
    /// Adds no range check: the limb is in `[0, 2^16)` only if `self` is a valid `u32` packing,
    /// e.g. one made by [Guess].
    pub fn low(&self, context: &mut Context<impl IValue>) -> U16Wrapper<Var> {
        // The limbs of a valid `u32` packing are in `[0, 2^16)`.
        U16Wrapper::new_unsafe(*get_coord(context, &self.0, 0).raw())
    }

    /// Returns the high 16-bit limb of the `u32`.
    ///
    /// Adds no range check: the limb is in `[0, 2^16)` only if `self` is a valid `u32` packing,
    /// e.g. one made by [Guess].
    pub fn high(&self, context: &mut Context<impl IValue>) -> U16Wrapper<Var> {
        // The limbs of a valid `u32` packing are in `[0, 2^16)`.
        U16Wrapper::new_unsafe(*get_coord(context, &self.0, 1).raw())
    }

    /// Returns the bits of the `u32`, least significant first.
    ///
    /// Decomposes each 16-bit limb with [extract_bits], which also range-constrains the limbs: a
    /// value whose first two coordinates are not in `[0, 2^16)` violates a circuit constraint.
    /// The last two coordinates are not read, so they are not constrained to be zero.
    pub fn bits(&self, context: &mut Context<impl IValue>) -> [M31Wrapper<Var>; U32_N_BITS] {
        let low = M31Wrapper::from(self.low(context));
        let high = M31Wrapper::from(self.high(context));
        let bits =
            chain!(extract_bits(context, &low, 16), extract_bits(context, &high, 16)).collect_vec();
        bits.try_into().unwrap()
    }
}

impl<Value: IValue> Guess<Value> for U32Wrapper<Value> {
    type Target = U32Wrapper<Var>;

    fn guess(&self, context: &mut Context<Value>) -> Self::Target {
        // A `u32` is stored as `(low_u16, high_u16, 0, 0)`. Guess each 16-bit limb separately so
        // that each is range-constrained to `[0, 2^16)` during finalization, then recombine them
        // into the packed representation.
        let value = Value::unpack_u32(self.raw());
        let low =
            U16Wrapper::<Value>::from_u16((value & 0xffff).try_into().unwrap()).guess(context);
        let high = U16Wrapper::<Value>::from_u16((value >> 16).try_into().unwrap()).guess(context);
        U32Wrapper::from_limbs(context, low, high)
    }
}

impl<Value: IValue> Constant<Value> for U32Wrapper<QM31> {
    type Target = U32Wrapper<Var>;

    fn constant(&self, context: &mut Context<Value>) -> Self::Target {
        U32Wrapper(context.constant(self.0))
    }
}

impl<T: Debug> Debug for U32Wrapper<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "U32({:?})", self.0)
    }
}
