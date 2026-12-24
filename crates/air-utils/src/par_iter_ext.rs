//! [`IndexedParallelIteratorExt::for_each_noinline`], for row loops with large per-row locals.

use rayon::iter::IndexedParallelIterator;
use rayon::iter::plumbing::{Consumer, Folder, Reducer};

/// Extension methods for Rayon indexed parallel iterators.
pub trait IndexedParallelIteratorExt: IndexedParallelIterator {
    /// Like [`rayon::iter::ParallelIterator::for_each`], but runs `op` in a leaf frame that is
    /// never inlined into Rayon's recursive split frames, so `op`'s stack is reserved once at the
    /// leaf instead of at every split level.
    ///
    /// Rayon calls `bridge_producer_consumer::helper` recursively, once per split level. With
    /// `for_each`, LLVM may inline the per-item loop and `op` into that helper when they share a
    /// codegen unit (e.g. release or bench profiles with `codegen-units = 1`), so a closure with a
    /// large stack frame (a wide trace row) is reserved at every level and overflows a worker
    /// thread's stack. Here the leaf logic is `#[inline(never)]`: `op` is inlined into
    /// `consume_iter`, so there is one extra call per leaf, not per item.
    ///
    /// # Example
    ///
    /// ```
    /// use rayon::prelude::*;
    /// use stwo_air_utils::par_iter_ext::IndexedParallelIteratorExt;
    ///
    /// let mut values = vec![0u32; 1 << 10];
    /// values.par_iter_mut().enumerate().for_each_noinline(|(i, v)| {
    ///     *v = i.try_into().unwrap();
    /// });
    /// ```
    fn for_each_noinline<OP>(self, op: OP)
    where
        OP: Fn(Self::Item) + Sync + Send,
    {
        self.drive(NoInlineForEach { op: &op })
    }
}
impl<I: IndexedParallelIterator> IndexedParallelIteratorExt for I {}

/// A `for_each` consumer whose leaf loop is never inlined into Rayon's recursion.
struct NoInlineForEach<'f, OP> {
    op: &'f OP,
}

impl<'f, OP, T> Consumer<T> for NoInlineForEach<'f, OP>
where
    OP: Fn(T) + Sync,
{
    type Folder = NoInlineForEach<'f, OP>;
    type Reducer = NoopReducer;
    type Result = ();

    // Each half only needs `op`: a `for_each` consumer has no per-item state to split at `index`.
    fn split_at(self, _index: usize) -> (Self, Self, NoopReducer) {
        (NoInlineForEach { op: self.op }, self, NoopReducer)
    }

    fn into_folder(self) -> Self {
        self
    }

    fn full(&self) -> bool {
        false
    }
}

impl<OP, T> Folder<T> for NoInlineForEach<'_, OP>
where
    OP: Fn(T),
{
    type Result = ();

    #[inline(never)]
    fn consume(self, item: T) -> Self {
        (self.op)(item);
        self
    }

    #[inline(never)]
    fn consume_iter<I>(self, iter: I) -> Self
    where
        I: IntoIterator<Item = T>,
    {
        iter.into_iter().for_each(self.op);
        self
    }

    fn complete(self) {}

    fn full(&self) -> bool {
        false
    }
}

struct NoopReducer;

impl Reducer<()> for NoopReducer {
    fn reduce(self, _left: (), _right: ()) {}
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;

    use rayon::prelude::*;
    use stwo::core::fields::m31::M31;
    use stwo::prover::backend::simd::m31::{N_LANES, PackedM31};

    use super::IndexedParallelIteratorExt;
    use crate::trace::component_trace::ComponentTrace;

    #[test]
    fn test_for_each_noinline_zipped_iterators() {
        crate::ensure_rayon_pool();

        const LOG_SIZE: u32 = 8;
        let mut first = ComponentTrace::<2>::zeroed(LOG_SIZE);
        let mut second = ComponentTrace::<1>::zeroed(LOG_SIZE);
        (first.par_iter_mut(), second.par_iter_mut())
            .into_par_iter()
            .enumerate()
            .for_each_noinline(|(packed_row, (row, other))| {
                let value = PackedM31::from_array(std::array::from_fn(|lane| {
                    M31::from(u32::try_from(packed_row * N_LANES + lane).unwrap())
                }));
                *row[0] = value;
                *row[1] = value + PackedM31::broadcast(M31::from(1));
                *other[0] = value;
            });
        for row in 0..1 << LOG_SIZE {
            let r = M31::from(u32::try_from(row).unwrap());
            assert_eq!(first.row_at(row), [r, r + M31::from(1)]);
            assert_eq!(second.row_at(row), [r]);
        }
    }

    /// A 128 KiB per-row local on a 384 KiB-stack pool with 8 threads. Rayon splits at least
    /// log2(8) + 1 levels deep, so if the body were inlined into Rayon's recursion it would need
    /// over 512 KiB and overflow; plain `for_each` does overflow this test under
    /// `codegen-units = 1`.
    ///
    /// Limitation: this only detects a regression of the no-inline property when the test is
    /// built optimized with `codegen-units = 1` (e.g. `--profile bench`). Under the dev profile,
    /// which CI uses for this crate, nothing is inlined into Rayon's split frames, so plain
    /// `for_each` passes too and the test only checks that the leaf frame fits. What exercises the
    /// property on real trace rows is an optimized SHA-256 proving run with 1024 or 4096 blocks
    /// on the default 2 MiB worker stack, which is not part of CI either.
    ///
    /// Ignored on threadless wasm targets (e.g. `wasm32-wasip1`), where rayon cannot spawn the
    /// worker threads of this pool (see `ensure_rayon_pool`).
    #[test]
    #[cfg_attr(target_arch = "wasm32", ignore = "needs real worker threads")]
    fn test_for_each_noinline_large_local_small_stack() {
        const N_LOCAL: usize = 32 * 1024;
        const LOG_SIZE: u32 = 16;
        let mut trace = ComponentTrace::<1>::zeroed(LOG_SIZE);
        let mut other = ComponentTrace::<1>::zeroed(LOG_SIZE);
        let pool =
            rayon::ThreadPoolBuilder::new().num_threads(8).stack_size(384 * 1024).build().unwrap();
        pool.install(|| {
            (trace.par_iter_mut(), other.par_iter_mut())
                .into_par_iter()
                .enumerate()
                .for_each_noinline(|(_, (row, other_row))| {
                    let mut local = [1u32; N_LOCAL];
                    black_box(&mut local);
                    *row[0] = PackedM31::broadcast(M31(local[N_LOCAL - 1]));
                    *other_row[0] = *row[0];
                });
        });

        for row in 0..1 << LOG_SIZE {
            assert_eq!(trace.row_at(row), [M31(1)], "trace row {row}");
            assert_eq!(other.row_at(row), [M31(1)], "other row {row}");
        }
    }
}
