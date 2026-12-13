//! The caches a prover keeps between proofs.

use crate::prover::backend::Backend;
use crate::prover::mempool::BaseColumnPool;
use crate::prover::twiddle_cache::TwiddleCache;

/// The twiddles and the base column pool a prover reuses between proofs.
///
/// Neither depends on what is proven, so provers of different statements can share one instance.
pub struct ProverCaches<B: Backend> {
    pub twiddles: TwiddleCache<B>,
    pub base_column_pool: BaseColumnPool<B>,
}

impl<B: Backend> Default for ProverCaches<B> {
    fn default() -> Self {
        Self { twiddles: TwiddleCache::default(), base_column_pool: BaseColumnPool::default() }
    }
}
