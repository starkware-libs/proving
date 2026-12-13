use std::sync::Arc;
use std::thread;

use super::TwiddleCache;
use crate::core::circle::M31_CIRCLE_LOG_ORDER;
use crate::prover::backend::CpuBackend;

const SMALL_LOG_SIZE: u32 = 5;
const LARGE_LOG_SIZE: u32 = 8;

#[test]
fn test_smaller_request_returns_cached_twiddles() {
    let cache = TwiddleCache::<CpuBackend>::default();
    let large = cache.get(LARGE_LOG_SIZE).unwrap();

    assert!(Arc::ptr_eq(&cache.get(SMALL_LOG_SIZE).unwrap(), &large));
    assert!(Arc::ptr_eq(&cache.get(LARGE_LOG_SIZE).unwrap(), &large));
}

#[test]
fn test_larger_request_replaces_cached_twiddles() {
    let cache = TwiddleCache::<CpuBackend>::default();
    let small = cache.get(SMALL_LOG_SIZE).unwrap();
    let large = cache.get(LARGE_LOG_SIZE).unwrap();

    // The twiddles of a circle domain are those of its half coset.
    assert_eq!(small.root_coset.log_size(), SMALL_LOG_SIZE - 1);
    assert_eq!(large.root_coset.log_size(), LARGE_LOG_SIZE - 1);
    // The larger twiddles now serve the smaller size too.
    assert!(Arc::ptr_eq(&cache.get(SMALL_LOG_SIZE).unwrap(), &large));
}

#[test]
fn test_invalid_size_keeps_cached_twiddles() {
    let cache = TwiddleCache::<CpuBackend>::default();
    let twiddles = cache.get(SMALL_LOG_SIZE).unwrap();

    // No canonic coset has the size of the whole circle.
    assert!(cache.get(M31_CIRCLE_LOG_ORDER).is_err());
    assert!(Arc::ptr_eq(&cache.get(SMALL_LOG_SIZE).unwrap(), &twiddles));
}

#[test]
fn test_concurrent_requests_share_twiddles() {
    let cache = TwiddleCache::<CpuBackend>::default();
    let results: Vec<_> = thread::scope(|scope| {
        let handles: Vec<_> =
            (0..8).map(|_| scope.spawn(|| cache.get(LARGE_LOG_SIZE).unwrap())).collect();
        handles.into_iter().map(|handle| handle.join().unwrap()).collect()
    });

    // The cache holds its lock while it computes, so one thread computes the twiddles and the
    // others get its result.
    assert!(results.iter().all(|twiddles| Arc::ptr_eq(twiddles, &results[0])));
}

#[test]
fn test_poisoned_lock_still_serves() {
    let cache = TwiddleCache::<CpuBackend>::default();
    // Panic while holding the lock, as a failed twiddle computation would.
    let panicked = thread::scope(|scope| {
        scope
            .spawn(|| {
                let _slot = cache.slot.lock().unwrap();
                panic!("Poisons the twiddle cache lock");
            })
            .join()
    });
    assert!(panicked.is_err());
    assert!(cache.slot.is_poisoned());

    assert!(cache.get(SMALL_LOG_SIZE).is_ok());
}
