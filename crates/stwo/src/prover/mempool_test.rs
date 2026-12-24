use super::BaseColumnPool;
use crate::prover::backend::CpuBackend;

const SMALL_LOG_SIZE: u32 = 4;
const LARGE_LOG_SIZE: u32 = 6;

#[test]
fn test_clear_drops_buffers_of_every_size() {
    let pool = BaseColumnPool::<CpuBackend>::new();
    pool.reserve(SMALL_LOG_SIZE, 2);
    pool.reserve(LARGE_LOG_SIZE, 1);
    assert_eq!(pool.num_buffers(SMALL_LOG_SIZE), 2);
    assert_eq!(pool.num_buffers(LARGE_LOG_SIZE), 1);

    pool.clear();

    assert_eq!(pool.num_buffers(SMALL_LOG_SIZE), 0);
    assert_eq!(pool.num_buffers(LARGE_LOG_SIZE), 0);
}

#[test]
fn test_cleared_pool_keeps_buffers_given_back() {
    let pool = BaseColumnPool::<CpuBackend>::new();
    pool.reserve(SMALL_LOG_SIZE, 1);
    pool.clear();

    pool.give_back(SMALL_LOG_SIZE, vec![Default::default(); 1 << SMALL_LOG_SIZE]);

    assert_eq!(pool.num_buffers(SMALL_LOG_SIZE), 1);
    assert_eq!(pool.take(SMALL_LOG_SIZE).len(), 1 << SMALL_LOG_SIZE);
    assert_eq!(pool.num_buffers(SMALL_LOG_SIZE), 0);
}
