//! Checks that docs/benchmarks.md gives the run details and the processor range of the Montgomery ratio.

const PAGE: &str = include_str!("../docs/benchmarks.md");

#[test]
fn benchmark_page_gives_processor_rustc_date_and_command() {
    // Given the speed page, when its run details are read, then the processor family, rustc, date and command are named.
    assert!(
        PAGE.contains("processor family x86-64"),
        "processor family missing"
    );
    assert!(PAGE.contains("rustc 1.100.0"), "rustc version missing");
    assert!(PAGE.contains("2026-12-27"), "date missing");
    assert!(
        PAGE.contains("cargo test --release --lib -- --ignored --nocapture bench_pow_mod"),
        "command missing"
    );
}

#[test]
fn benchmark_page_says_the_ratio_depends_on_the_processor_and_gives_the_range() {
    // Given the speed page, when the ratio is read, then it says it depends on the processor and gives 1.4 to 8.3 times.
    assert!(
        PAGE.contains("The ratio depends on the processor"),
        "dependence sentence missing"
    );
    assert!(
        PAGE.contains("1.4 times (123 ms and 89 ms)"),
        "newer processor number missing"
    );
    assert!(PAGE.contains("1.4 to 8.3 times faster"), "range missing");
}
