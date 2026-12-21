#!/bin/bash

# All stwo benchmarks require the prover feature. If we hardcode --features prover
# here and the caller adds --features parallel, cargo-criterion forwards
# --features prover parallel to Cargo. Cargo treats parallel as a benchmark
# filter, so the build stays serial.
# Pass the full feature list to this script in one comma-separated argument, e.g.:
#   ./scripts/bench.sh --features prover
#   ./scripts/bench.sh --features prover,parallel
RUSTFLAGS="-Awarnings -C target-cpu=native -C opt-level=3" \
    cargo criterion -p stwo --output-format bencher "$@"
