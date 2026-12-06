#[cfg(feature = "single-precision")]
pub type Real = f32;

#[cfg(not(feature = "single-precision"))]
pub type Real = f64;

pub mod forward_euler;

pub const G: Real = 6.674_30e-11;

pub mod vector;

/// Returns the order of integrator function using two timesteps and according relative error
pub fn check_order(dt_1: Real, err_1: Real, dt_2: Real, err_2: Real) -> Real {
    let ln_error = (err_1 / err_2).ln();
    let ln_dt = (dt_1 / dt_2).ln();
    ln_error / ln_dt
}
