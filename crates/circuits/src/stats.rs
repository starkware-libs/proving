#[derive(Debug, Default, PartialEq)]
pub struct Stats {
    pub equals: usize,
    pub add: usize,
    pub sub: usize,
    pub mul: usize,
    /// The number of inversions. Note that each inversion also increments [Self::mul],
    /// [Self::guess] and [Self::equals] by 1.
    pub inv: usize,
    /// The number of divisions. Note that each division also increments [Self::mul],
    /// [Self::guess] and [Self::equals] by 1. The caller must ensure the divisor is non-zero.
    pub div: usize,
    pub pointwise_mul: usize,
    pub guess: usize,
    pub blake_updates: usize,
    /// The number of SHA-256 compressions. Each compression also increments
    /// [Self::sha256_schedule], [Self::sha256_rounds] and [Self::u32_add].
    pub sha256_compressions: usize,
    /// The number of inputs to permutation gates.
    pub permutation_inputs: usize,
    pub outputs: usize,
    pub triple_xor: usize,
    pub m31_to_u32: usize,
    pub u32_add: usize,
    pub sha256_schedule: usize,
    pub sha256_rounds: usize,
}
