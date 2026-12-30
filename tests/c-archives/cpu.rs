//! Say if this processor has an x86-64 level: `cpu v3` or `cpu v4`.
//! Exit 0 when it has the level, 1 when it has not, 2 on a wrong argument or a non-x86-64 target.

#[cfg(target_arch = "x86_64")]
fn has_v3() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("avx")
        && has!("avx2")
        && has!("bmi1")
        && has!("bmi2")
        && has!("f16c")
        && has!("fma")
        && has!("lzcnt")
        && has!("movbe")
}

#[cfg(target_arch = "x86_64")]
fn has_v4() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has_v3()
        && has!("avx512f")
        && has!("avx512bw")
        && has!("avx512cd")
        && has!("avx512dq")
        && has!("avx512vl")
}

#[cfg(target_arch = "x86_64")]
fn main() {
    let code = match std::env::args().nth(1).as_deref() {
        Some("v3") | Some("x86-64-v3") => i32::from(!has_v3()),
        Some("v4") | Some("x86-64-v4") => i32::from(!has_v4()),
        _ => 2,
    };
    std::process::exit(code);
}

#[cfg(not(target_arch = "x86_64"))]
fn main() {
    std::process::exit(2);
}
