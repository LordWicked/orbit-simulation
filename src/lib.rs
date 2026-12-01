#[cfg(feature = "single-precision")]
pub type Real = f32;

#[cfg(not(feature = "single-precision"))]
pub type Real = f64;

pub mod forward_euler;

pub const G: Real = 6.674_30e-11;

pub mod vector;
