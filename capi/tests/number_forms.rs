//! Coverage, generator, and edge-case checks for C `_f32`, `_ratio`, and `_i64` number forms.

mod tool_present;

use core::ptr;
use ricemath_graph_invariants::{Error, Fraction, Graph};
use ricemath_graph_invariants_capi::{
    RM_GRAPHINV_INVALID_INPUT, RM_GRAPHINV_NO_VALUE, RM_GRAPHINV_OK, RmGraphinvErrorDetail,
    RmGraphinvGraph, RmRatio, error_code, f64_to_f32, fault_of, graph_of, i64_to_f64,
    i64_to_fraction, ratio_of, ratio_to_f64, ratio_to_fraction, rm_graphinv_adjacency_spectrum,
    rm_graphinv_adjacency_spectrum_f32, rm_graphinv_error_kind, rm_graphinv_laplacian_spectrum,
    rm_graphinv_laplacian_spectrum_f32, rm_graphinv_normalized_laplacian_spectrum,
    rm_graphinv_normalized_laplacian_spectrum_f32, rm_graphinv_signless_laplacian_spectrum,
    rm_graphinv_signless_laplacian_spectrum_f32,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn declared_c_exports(header: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for line in header.lines() {
        if let Some(at) = line.find("rm_graphinv_") {
            let tail = &line[at..];
            if let Some((name, _)) = tail.split_once('(') {
                if name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                    found.insert(name.to_owned());
                }
            }
        }
    }
    found
}

fn missing_listed_forms(tsv: &str, header: &str, page: &str) -> Vec<String> {
    let declared = declared_c_exports(header);
    let mut lines = tsv.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    let cols: Vec<&str> = lines.next().unwrap_or_default().split('\t').collect();
    let idx = |name: &str| cols.iter().position(|c| *c == name).unwrap();
    let (fn_idx, f32_idx, ratio_idx, int_idx) =
        (idx("function"), idx("f32"), idx("ratio"), idx("integer"));
    let mut missing = Vec::new();
    for line in lines {
        let cells: Vec<&str> = line.split('\t').collect();
        let func = cells[fn_idx];
        for (cell, suffix) in [
            (cells[f32_idx], "_f32"),
            (cells[ratio_idx], "_ratio"),
            (cells[int_idx], "_i64"),
        ] {
            if cell == "-" {
                continue;
            }
            let cname = format!("rm_graphinv_{func}{suffix}");
            let excused = page.contains(&format!("`{cname}`"));
            if !declared.contains(&cname) && !excused {
                missing.push(cname);
            }
        }
    }
    missing
}

#[test]
fn c_number_forms_cover_the_list_and_match_plain_spectra() {
    // Given a form in docs/number-forms.tsv, when the coverage test runs, then C has it or its page says why not.
    let root = repo_root();
    let tsv = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_graphinv.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    let readme = fs::read_to_string(root.join("capi/README.md")).unwrap();

    assert!(header.contains("typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;"));
    for doc in [&page, &readme] {
        assert!(doc.contains("## Number types"));
        assert!(doc.contains("rm_ratio"));
        assert!(doc.contains("_i64"));
        assert!(doc.contains("2^53"));
    }

    let missing = missing_listed_forms(&tsv, &header, &page);
    assert!(missing.is_empty(), "missing C forms: {missing:?}");

    let declared = declared_c_exports(&header);
    for line in tsv.lines().skip(1).filter(|l| !l.starts_with('#')) {
        let cells: Vec<&str> = line.split('\t').collect();
        let func = cells[1];
        if cells[4] == "-" {
            assert!(!declared.contains(&format!("rm_graphinv_{func}_ratio")));
        }
        if cells[5] == "-" {
            assert!(!declared.contains(&format!("rm_graphinv_{func}_i64")));
        }
    }

    type DoubleSpectrum = unsafe extern "C" fn(
        *const RmGraphinvGraph,
        *mut f64,
        usize,
        *mut usize,
        *mut RmGraphinvErrorDetail,
    ) -> i32;
    type FloatSpectrum = unsafe extern "C" fn(
        *const RmGraphinvGraph,
        *mut f32,
        usize,
        *mut usize,
        *mut RmGraphinvErrorDetail,
    ) -> i32;
    let pairs: [(DoubleSpectrum, FloatSpectrum); 4] = [
        (
            rm_graphinv_adjacency_spectrum,
            rm_graphinv_adjacency_spectrum_f32,
        ),
        (
            rm_graphinv_laplacian_spectrum,
            rm_graphinv_laplacian_spectrum_f32,
        ),
        (
            rm_graphinv_signless_laplacian_spectrum,
            rm_graphinv_signless_laplacian_spectrum_f32,
        ),
        (
            rm_graphinv_normalized_laplacian_spectrum,
            rm_graphinv_normalized_laplacian_spectrum_f32,
        ),
    ];
    for graph in [Graph::path(4).unwrap(), Graph::petersen()] {
        let c_graph = graph_of(&graph);
        for (plain_fn, f32_fn) in pairs {
            let mut out64 = [0.0_f64; 32];
            let mut out32 = [0.0_f32; 32];
            let mut count64 = 0_usize;
            let mut count32 = 0_usize;
            // SAFETY: separate writable buffers of length 32 and nonnull graph/count pointers.
            let rc64 = unsafe {
                plain_fn(
                    &raw const c_graph,
                    out64.as_mut_ptr(),
                    32,
                    &raw mut count64,
                    ptr::null_mut(),
                )
            };
            // SAFETY: separate writable buffers of length 32 and nonnull graph/count pointers.
            let rc32 = unsafe {
                f32_fn(
                    &raw const c_graph,
                    out32.as_mut_ptr(),
                    32,
                    &raw mut count32,
                    ptr::null_mut(),
                )
            };
            assert_eq!(
                (rc64, rc32, count64, count32),
                (0, 0, graph.order(), graph.order())
            );
            for i in 0..count64 {
                assert!(
                    (f64::from(out32[i]) - out64[i]).abs() < 1e-4,
                    "mismatch at {i}: {} vs {}",
                    out32[i],
                    out64[i]
                );
            }
        }
    }
}

#[test]
fn coverage_check_fails_when_a_listed_form_is_missing() {
    let root = repo_root();
    let tsv = fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = fs::read_to_string(root.join("capi/include/ricemath_graphinv.h")).unwrap();
    let page = fs::read_to_string(root.join("docs/c-api.md")).unwrap();

    let stripped = header.replace("rm_graphinv_adjacency_spectrum_f32(", "rm_removed(");
    assert_eq!(
        missing_listed_forms(&tsv, &stripped, &page),
        vec!["rm_graphinv_adjacency_spectrum_f32".to_owned()]
    );

    let added = format!("{tsv}metric\tdiameter_extra\tf64\trounded\t-\trounded\tyes\t\t1.0\t\n");
    assert_eq!(
        missing_listed_forms(&added, &header, &page),
        vec![
            "rm_graphinv_diameter_extra_f32".to_owned(),
            "rm_graphinv_diameter_extra_ratio".to_owned(),
            "rm_graphinv_diameter_extra_i64".to_owned(),
        ]
    );
    let excused_page = format!(
        "{page}\nNot exported: `rm_graphinv_diameter_extra_f32`, `rm_graphinv_diameter_extra_ratio`, `rm_graphinv_diameter_extra_i64`.\n"
    );
    assert!(missing_listed_forms(&added, &header, &excused_page).is_empty());
}

fn c_status<T: Copy>(
    inputs: &[&str],
    out: *mut T,
    detail: *mut RmGraphinvErrorDetail,
    action: impl FnOnce() -> Result<T, Error>,
) -> i32 {
    if out.is_null() {
        let code = 3 + 256 * i32::try_from(inputs.len()).unwrap();
        if !detail.is_null() {
            let e = Error::InvalidInput {
                name: "out",
                reason: "the pointer is null",
            };
            let mut d = fault_of(&e, inputs).detail();
            d.code = code;
            // SAFETY: nonnull caller-owned detail struct in test.
            unsafe { detail.write(d) };
        }
        return code;
    }
    match action() {
        Ok(value) => {
            // SAFETY: nonnull caller-owned output in test.
            unsafe { out.write(value) };
            RM_GRAPHINV_OK
        }
        Err(err) => {
            if !detail.is_null() {
                // SAFETY: nonnull caller-owned detail struct in test.
                unsafe { detail.write(fault_of(&err, inputs).detail()) };
            }
            error_code(&err, inputs)
        }
    }
}

extern "C" fn sample_scale(x: f64, out: *mut f64, detail: *mut RmGraphinvErrorDetail) -> i32 {
    c_status(&["x", "out"], out, detail, || Ok(x * 2.0))
}

extern "C" fn sample_scale_f32(x: f32, out: *mut f32, detail: *mut RmGraphinvErrorDetail) -> i32 {
    c_status(&["x", "out"], out, detail, || {
        f64_to_f32(f64::from(x) * 2.0)
    })
}

extern "C" fn sample_scale_ratio(
    x: RmRatio,
    out: *mut f64,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    c_status(&["x", "out"], out, detail, || {
        Ok(ratio_to_f64(x, "x")? * 2.0)
    })
}

extern "C" fn sample_scale_i64(x: i64, out: *mut f64, detail: *mut RmGraphinvErrorDetail) -> i32 {
    c_status(&["x", "out"], out, detail, || Ok(i64_to_f64(x, "x")? * 2.0))
}

extern "C" fn sample_half_ratio(
    x: RmRatio,
    out: *mut RmRatio,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    c_status(&["x", "out"], out, detail, || {
        let frac = ratio_to_fraction(x, "x")?;
        let two = Fraction::from_int(2);
        let res = frac
            .checked_div(two)
            .ok_or(Error::NoValue { reason: "overflow" })?;
        ratio_of(res)
    })
}

extern "C" fn sample_half_i64(
    x: i64,
    out: *mut RmRatio,
    detail: *mut RmGraphinvErrorDetail,
) -> i32 {
    c_status(&["x", "out"], out, detail, || {
        let frac = i64_to_fraction(x);
        let two = Fraction::from_int(2);
        let res = frac
            .checked_div(two)
            .ok_or(Error::NoValue { reason: "overflow" })?;
        ratio_of(res)
    })
}

#[test]
fn rounded_and_exact_forms_handle_examples_2_pow_53_plus_1_zero_den_and_f32_overflow() {
    // Example calls: plain, _f32, rounded _ratio/_i64, and exact _ratio/_i64.
    let mut plain = 0.0_f64;
    let mut single = 0.0_f32;
    let mut rounded = 0.0_f64;
    let mut rounded_int = 0.0_f64;
    assert_eq!(sample_scale(1.5, &raw mut plain, ptr::null_mut()), 0);
    assert_eq!(
        sample_scale_f32(1.5_f32, &raw mut single, ptr::null_mut()),
        0
    );
    assert_eq!(
        sample_scale_ratio(
            RmRatio { num: 3, den: 2 },
            &raw mut rounded,
            ptr::null_mut()
        ),
        0
    );
    assert_eq!(
        sample_scale_i64(3, &raw mut rounded_int, ptr::null_mut()),
        0
    );
    assert_eq!(plain.to_bits(), 3.0_f64.to_bits());
    assert_eq!(single.to_bits(), 3.0_f32.to_bits());
    assert_eq!(rounded.to_bits(), plain.to_bits());
    assert_eq!(rounded_int.to_bits(), 6.0_f64.to_bits());

    let mut exact_r = RmRatio { num: 0, den: 1 };
    let mut exact_i = RmRatio { num: 0, den: 1 };
    assert_eq!(
        sample_half_ratio(
            RmRatio { num: 1, den: 2 },
            &raw mut exact_r,
            ptr::null_mut()
        ),
        0
    );
    assert_eq!(exact_r, RmRatio { num: 1, den: 4 });
    assert_eq!(
        sample_half_i64(i64::from(3_i32), &raw mut exact_i, ptr::null_mut()),
        0
    );
    assert_eq!(exact_i, RmRatio { num: 3, den: 2 });

    // Given 2^53 + 1, when a function with a rounded ratio or _i64 form gets it, then the result is an error.
    let above_f64: i64 = (1_i64 << 53) + 1;
    let mut untouched = -77.0_f64;
    let code_ratio = sample_scale_ratio(
        RmRatio {
            num: above_f64,
            den: 1,
        },
        &raw mut untouched,
        ptr::null_mut(),
    );
    assert_eq!(
        rm_graphinv_error_kind(code_ratio),
        RM_GRAPHINV_INVALID_INPUT
    );
    assert_eq!(code_ratio, 257);
    assert_eq!(untouched.to_bits(), (-77.0_f64).to_bits());

    let code_i64 = sample_scale_i64(above_f64, &raw mut untouched, ptr::null_mut());
    assert_eq!(rm_graphinv_error_kind(code_i64), RM_GRAPHINV_INVALID_INPUT);
    assert_eq!(code_i64, 257);
    assert_eq!(untouched.to_bits(), (-77.0_f64).to_bits());

    // Exact _ratio and _i64 keep 2^53 + 1 exact, and return NoValue when the result overflows rm_ratio.
    assert_eq!(
        sample_half_ratio(
            RmRatio {
                num: above_f64,
                den: 1
            },
            &raw mut exact_r,
            ptr::null_mut()
        ),
        0
    );
    assert_eq!(
        exact_r,
        RmRatio {
            num: above_f64,
            den: 2
        }
    );
    assert_eq!(
        sample_half_i64(above_f64, &raw mut exact_i, ptr::null_mut()),
        0
    );
    assert_eq!(
        exact_i,
        RmRatio {
            num: above_f64,
            den: 2
        }
    );
    let overflow = ratio_of(Fraction::new(1, i128::from(i64::MAX) + 1).unwrap());
    assert_eq!(
        rm_graphinv_error_kind(error_code(&overflow.unwrap_err(), &[])),
        RM_GRAPHINV_NO_VALUE
    );

    // Denominator of 0 is an InvalidInput error in both rounded and exact ratio forms.
    assert_eq!(
        sample_scale_ratio(
            RmRatio { num: 1, den: 0 },
            &raw mut untouched,
            ptr::null_mut()
        ),
        257
    );
    assert_eq!(
        sample_half_ratio(
            RmRatio { num: 1, den: 0 },
            &raw mut exact_r,
            ptr::null_mut()
        ),
        257
    );

    // A result above the range of f32 returns NoValue and leaves out untouched.
    let mut single_out = 12.5_f32;
    let code_f32 = sample_scale_f32(f32::MAX, &raw mut single_out, ptr::null_mut());
    assert_eq!(rm_graphinv_error_kind(code_f32), RM_GRAPHINV_NO_VALUE);
    assert_eq!(single_out.to_bits(), 12.5_f32.to_bits());
}

fn run_gen_capi(target_root: &Path, check: bool) -> (bool, String) {
    let script = repo_root().join("tools/gen_capi.py");
    let mut cmd = Command::new("python3");
    cmd.arg("-I").arg(script).arg("--root").arg(target_root);
    if check {
        cmd.arg("--check");
    }
    let out = cmd.output().unwrap();
    let combined = [out.stdout, out.stderr].concat();
    (out.status.success(), String::from_utf8(combined).unwrap())
}

#[test]
fn generator_writes_full_text_wrappers_and_rejects_missing_forms() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let tmp = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("capi-number-forms-gen");
    let _ = fs::remove_dir_all(&tmp);
    for dir in ["src", "capi/src", "capi/include", "docs"] {
        fs::create_dir_all(tmp.join(dir)).unwrap();
    }
    fs::write(
        tmp.join("src/demo.rs"),
        "pub fn scale(x: f64) -> Result<f64, Error> { Ok(x * 2.0) }\n\
         pub fn half(x: f64) -> f64 { x * 0.5 }\n",
    )
    .unwrap();
    fs::write(
        tmp.join("capi/src/lib.rs"),
        "record!(RmRatio, \"Signed ratio.\", num: i64 => \"n\", den: i64 => \"d\");\n\
         record!(RmGraphinvErrorDetail, \"Detail.\", code: i32 => \"c\");\n\
         /// Scales x.\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn rm_graphinv_scale(x: f64, out: *mut f64, detail: *mut RmGraphinvErrorDetail) -> i32 { 0 }\n\
         /// Halves x.\n\
         #[unsafe(no_mangle)]\n\
         pub unsafe extern \"C\" fn rm_graphinv_half(x: f64, out: *mut f64, detail: *mut RmGraphinvErrorDetail) -> i32 { 0 }\n\
         include!(\"generated_forms.rs\");\n",
    )
    .unwrap();
    fs::write(
        tmp.join("docs/number-forms.tsv"),
        "module\tfunction\tf64\tf32\tuncertain\tratio\tinteger\tformula\texample\treason\n\
         demo\tscale\tf64\trounded\t-\trounded\tyes\t\t1.5\t\n\
         demo\thalf\tf64\trounded\t-\texact\tyes\tx / 2\t0.5\t\n\
         demo\tskip_me\t-\t-\t-\t-\t-\t\t\tno real number\n",
    )
    .unwrap();
    fs::write(tmp.join("docs/c-api.md"), "## Number types\n").unwrap();

    let (ok, msg) = run_gen_capi(&tmp, false);
    assert!(ok, "{msg}");
    let (ok_check, msg_check) = run_gen_capi(&tmp, true);
    assert!(ok_check, "{msg_check}");

    let generated = fs::read_to_string(tmp.join("capi/src/generated_forms.rs")).unwrap();
    assert!(generated.starts_with("// @generated"));
    assert!(!generated.contains("[`rm_graphinv_"));
    for expected in [
        "pub unsafe extern \"C\" fn rm_graphinv_scale_f32(",
        "pub unsafe extern \"C\" fn rm_graphinv_scale_ratio(",
        "pub unsafe extern \"C\" fn rm_graphinv_scale_i64(",
        "pub unsafe extern \"C\" fn rm_graphinv_half_f32(",
        "pub unsafe extern \"C\" fn rm_graphinv_half_ratio(",
        "pub unsafe extern \"C\" fn rm_graphinv_half_i64(",
    ] {
        assert!(
            generated.contains(expected),
            "missing {expected} in:\n{generated}"
        );
    }
    assert!(!generated.contains("skip_me"));

    let header = fs::read_to_string(tmp.join("capi/include/ricemath_graphinv.h")).unwrap();
    for proto in [
        "int32_t rm_graphinv_scale_f32(float x, float *out, rm_graphinv_error_detail *detail);",
        "int32_t rm_graphinv_scale_ratio(rm_ratio x, double *out, rm_graphinv_error_detail *detail);",
        "int32_t rm_graphinv_scale_i64(int64_t x, double *out, rm_graphinv_error_detail *detail);",
        "int32_t rm_graphinv_half_f32(float x, float *out, rm_graphinv_error_detail *detail);",
        "int32_t rm_graphinv_half_ratio(rm_ratio x, rm_ratio *out, rm_graphinv_error_detail *detail);",
        "int32_t rm_graphinv_half_i64(int64_t x, rm_ratio *out, rm_graphinv_error_detail *detail);",
    ] {
        assert!(header.contains(proto), "missing {proto} in:\n{header}");
    }

    // Missing native form fails --check.
    fs::write(
        tmp.join("docs/number-forms.tsv"),
        "module\tfunction\tf64\tf32\tuncertain\tratio\tinteger\tformula\texample\treason\n\
         demo\tscale\tf64\tnative\t-\t-\t-\t\t1.5\t\n",
    )
    .unwrap();
    let (ok_missing, msg_missing) = run_gen_capi(&tmp, true);
    assert!(
        !ok_missing && msg_missing.contains("missing C number form rm_graphinv_scale_f32"),
        "{msg_missing}"
    );
    let _ = fs::remove_dir_all(&tmp);
}
