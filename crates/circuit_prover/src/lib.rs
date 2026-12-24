#![feature(raw_slice_split)]
#![feature(portable_simd)]

pub mod circuit_air;
pub mod circuit_hash;
#[cfg(test)]
mod optional_component_test;
pub mod prover;
#[cfg(test)]
mod sha256_circuit_verify_test;
#[cfg(test)]
mod sha256_cost_test;
#[cfg(test)]
mod sha256_negative_test;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_utils;
pub mod witness;
