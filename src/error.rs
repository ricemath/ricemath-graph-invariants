//! The error type of every function, and the shared input checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a vertex count above
    /// [`MAX_VERTICES`](crate::MAX_VERTICES), a vertex out of range, a loop or a repeated
    /// edge, a graph above the limit of a function, or an output slice that is too short.
    InvalidInput {
        /// The name of the argument, as in the signature of the function.
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the result does not exist (for example the diameter of a
    /// graph that is not connected), it does not fit the result type, or an iteration did
    /// not converge.
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error [`Error::InvalidInput`] of the argument `name`.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// The error [`Error::NoValue`].
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// The error [`Error::NoValue`] of an integer result that does not fit its type.
pub(crate) fn overflow() -> Error {
    no_value("the result or an intermediate value does not fit the integer type")
}

/// Checks that an output slice `out` holds at least `n` values.
pub(crate) fn check_out<T>(out: &[T], n: usize) -> Result<(), Error> {
    if out.len() >= n {
        Ok(())
    } else {
        Err(invalid("out", "must hold at least one value per vertex"))
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, check_out, invalid, no_value, overflow};

    #[test]
    fn checks() {
        assert_eq!(check_out(&[0.0_f64; 3], 3), Ok(()));
        assert_eq!(check_out(&[0.0_f32; 4], 3), Ok(()));
        assert!(matches!(
            check_out(&[0.0_f64; 2], 3),
            Err(Error::InvalidInput { name: "out", .. })
        ));
        assert_eq!(
            invalid("x", "y"),
            Error::InvalidInput {
                name: "x",
                reason: "y"
            }
        );
        assert_eq!(no_value("r"), Error::NoValue { reason: "r" });
        assert!(matches!(overflow(), Error::NoValue { .. }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "g",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input g: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
