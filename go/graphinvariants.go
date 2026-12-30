package graphinvariants

// Version is the version of the Rust crate ported by this module.
const Version = "0.2.0"

// Float is the supported floating-point precision, including user-defined types.
type Float interface{ ~float32 | ~float64 }
