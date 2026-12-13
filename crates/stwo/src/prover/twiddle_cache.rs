use std::sync::{Arc, Mutex};

use crate::core::poly::circle::{CanonicCoset, InvalidCanonicCosetLogSize};
use crate::prover::backend::Backend;
use crate::prover::poly::twiddles::TwiddleTree;

#[cfg(test)]
#[path = "twiddle_cache_test.rs"]
mod test;

/// Stores computed twiddles. Whenever more twiddles are requested than already computed,
/// more twiddles are computed and stored for later use.
pub struct TwiddleCache<B>
where
    B: Backend,
{
    slot: Mutex<Option<(u32, Arc<TwiddleTree<B>>)>>,
}

impl<B> Default for TwiddleCache<B>
where
    B: Backend,
{
    fn default() -> Self {
        Self { slot: Default::default() }
    }
}

impl<B> TwiddleCache<B>
where
    B: Backend,
{
    /// Returns twiddles of size `log_size` or bigger, computing them
    /// if necessary.
    ///
    /// Fails if no canonic coset has size `log_size`.
    pub fn get(&self, log_size: u32) -> Result<Arc<TwiddleTree<B>>, InvalidCanonicCosetLogSize> {
        let coset = CanonicCoset::try_new(log_size)?;
        // The `unwrap_or_else` is to ignore poisoning. We don't care if a
        // previous precompute_twiddles call panicked.
        let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((cached_size, twiddles)) = slot.as_ref()
            && log_size <= *cached_size
        {
            return Ok(Arc::clone(twiddles));
        }

        let twiddles = Arc::new(B::precompute_twiddles(coset.circle_domain().half_coset));
        *slot = Some((log_size, Arc::clone(&twiddles)));
        Ok(twiddles)
    }
}
