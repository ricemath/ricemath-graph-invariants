
# Benchmarks

## Modular power for a 62-bit odd prime (spanning tree count)

Method: 200 000 pairs of a random base below the prime `4611686018427387847` and a random 64-bit
exponent. Each pair is timed once with the plain product (`u128` remainder) and once with the
Montgomery form (`R = 2^64`). The timing was made with a temporary ignored test that is not
kept in the repository; the correctness tests of `src/trees.rs` compare the two forms on
random odd moduli of every bit length.

| Code | Time for 200 000 powers | Ratio |
|---|---|---|
| plain product (before) | 156 ms to 221 ms | 1 |
| Montgomery form (after) | 96 ms to 128 ms | 1.6 to 1.7 times faster |

The target of three times faster was not reached in this run. The measured ratio is below it.
The numbers vary from run to run on the same machine.
