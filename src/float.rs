//! The float trait of the crate: the operations that the spectrum functions need, for `f32`
//! and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! The square root goes through the crate `libm` (it is correctly rounded there, as IEEE 754
//! asks), so a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the spectrum functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + Default
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 1/2.
    const HALF: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value of an unsigned integer (exact for `f64`; nearest for `f32` when `v > 2^24`).
    fn from_u32(v: u32) -> Self;
    /// The value of a count (exact up to `2^24` for `f32`); `u32::MAX` as a float when
    /// `v > u32::MAX`.
    fn from_usize(v: usize) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

macro_rules! impl_common {
    ($t:ty, $bits:ty) => {
        const ZERO: Self = 0.0;
        const ONE: Self = 1.0;
        const HALF: Self = 0.5;
        const EPSILON: Self = <$t>::EPSILON;
        const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

        #[inline]
        fn from_u32(v: u32) -> Self {
            Self::from_f64(f64::from(v))
        }
        #[inline]
        fn from_usize(v: usize) -> Self {
            Self::from_u32(u32::try_from(v).unwrap_or(u32::MAX))
        }
        #[inline]
        fn abs(self) -> Self {
            <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
        }
        #[inline]
        fn is_finite(self) -> bool {
            <$t>::is_finite(self)
        }
    };
}

impl Float for f32 {
    impl_common!(f32, u32);

    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the rounding of f64 to the nearest f32 is the purpose of this function"
    )]
    fn from_f64(v: f64) -> Self {
        v as f32
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }
}

impl Float for f64 {
    impl_common!(f64, u64);

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: T) -> bool {
        a.to_f64().to_bits() == b.to_f64().to_bits()
    }

    #[test]
    fn libm_sqrt_is_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::sqrt(2.0_f64), core::f64::consts::SQRT_2));
    }

    #[test]
    fn conversions_and_constants() {
        assert!(same(<f32 as Float>::from_f64(0.5), 0.5_f32));
        assert!(same(<f64 as Float>::from_u32(7), 7.0));
        assert!(same(<f32 as Float>::from_usize(5), 5.0));
        assert!(same(
            <f64 as Float>::from_usize(usize::MAX),
            4_294_967_295.0
        ));
        assert!(same(Float::to_f64(0.5_f32), 0.5));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f32 as Float>::EPSILON, f32::EPSILON));
        assert!(same(<f64 as Float>::HALF + <f64 as Float>::HALF, 1.0));
        assert!(same(<f32 as Float>::ZERO + <f32 as Float>::ONE, 1.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
        assert!(same(Float::abs(-0.0_f64), 0.0));
        assert!(Float::is_finite(1.0_f64) && !Float::is_finite(f32::NAN));
    }
}
