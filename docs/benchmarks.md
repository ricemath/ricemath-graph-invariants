
# Benchmarks

## Modular power for a 62-bit odd prime (spanning tree count)

Method: 200 000 pairs of a random base below the prime `4611686018427387847` and a random 64-bit
exponent. Each pair is timed once with the plain product (`u128` remainder) and once with the
Montgomery form (`R = 2^64`, a branch on each exponent bit). The benchmark is the ignored test
`bench_pow_mod` in `src/trees.rs`; run it with
`cargo test --release --lib -- --ignored --nocapture bench_pow_mod`. It checks that both
forms give equal results. The correctness tests compare the two forms on random odd moduli of every bit length.

| Code | Time for 200 000 powers | Ratio |
|---|---|---|
| plain product (before) | 922 ms to 928 ms | 1 |
| Montgomery form (after) | 111 ms to 131 ms | 7.1 to 8.3 times faster |

The target of three times faster is met. The numbers vary from run to run.
