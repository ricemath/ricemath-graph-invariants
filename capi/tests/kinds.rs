//! Injects the boundary kinds 4, 5 and 100 into the public C status decoders.
#[cfg(test)]
mod kinds {
    use core::ffi::CStr;
    use ricemath_graph_invariants_capi::{
        RM_GRAPHINV_PANIC, RM_GRAPHINV_UNKNOWN_ERROR, rm_graphinv_error_kind,
        rm_graphinv_error_kind_name,
    };
    fn name(code: i32) -> &'static CStr {
        // SAFETY: the function returns a static nul-terminated string for every code.
        unsafe { CStr::from_ptr(rm_graphinv_error_kind_name(code)) }
    }
    #[test]
    fn injected_kinds_decode_to_documented_names() {
        assert_eq!((RM_GRAPHINV_PANIC, RM_GRAPHINV_UNKNOWN_ERROR), (4, 5));
        for (kind, expected) in [(4, c"panic"), (5, c"unknown_error"), (100, c"unknown")] {
            for position in [0, 1, 2] {
                let code = kind + 256 * position;
                assert_eq!(rm_graphinv_error_kind(code), kind, "code {code}");
                assert_eq!(name(code), expected, "code {code}");
            }
        }
    }
}
