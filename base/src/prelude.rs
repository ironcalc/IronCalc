//! What the standard prelude gives for free and `core` does not.
//! Every module imports it when the crate is built without `std`.

pub(crate) use alloc::borrow::ToOwned;
pub(crate) use alloc::boxed::Box;
pub(crate) use alloc::string::{String, ToString};
pub(crate) use alloc::vec::Vec;
/// Floating point functions (`sqrt`, `sin`, `floor`, ...) come from `libm`
pub(crate) use num_traits::Float;

/// The methods of `f64` that are neither in `core` nor in `num_traits::Float`
pub(crate) trait FloatExt {
    fn rem_euclid(self, rhs: f64) -> f64;
}

impl FloatExt for f64 {
    fn rem_euclid(self, rhs: f64) -> f64 {
        let r = self % rhs;
        if r < 0.0 {
            r + rhs.abs()
        } else {
            r
        }
    }
}
