
# Benchmarks

## Modular power for a 62-bit odd prime (spanning tree count)

Method: 200 000 pairs of a random base below the prime `4611686018427387847` and a random 64-bit
exponent. Each pair is timed once with the plain product (`u128` remainder) and once with the
Montgomery form (`R = 2^64`, a branch on each exponent bit). The benchmark is the ignored test
`bench_pow_mod` in `src/trees.rs`; run it with
`cargo test --release --lib -- --ignored --nocapture bench_pow_mod`. It checks that both
forms give equal results. The correctness tests compare the two forms on random odd moduli of every bit length.

Run details: processor family x86-64 (the model name is not recorded here); rustc 1.100.0 (0ef1bc386 2026-11-09); date 2026-12-27; command `cargo test --release --lib -- --ignored --nocapture bench_pow_mod`.

| Code | Time for 200 000 powers | Ratio |
|---|---|---|
| plain product (before) | 922 ms to 928 ms | 1 |
| Montgomery form (after) | 111 ms to 131 ms | 7.1 to 8.3 times faster |

The target of three times faster is met. The numbers vary from run to run.

The ratio depends on the processor: the same command on a newer x86-64 processor gave 1.4 times (123 ms and 89 ms), because newer processors divide much faster. The range measured so far is 1.4 to 8.3 times faster, the lower end being the newer processor named above.
