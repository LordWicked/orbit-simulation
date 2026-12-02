use super::vector::*;
use std::fs::File;
use std::io::{self, BufWriter, Write};

/// Implementation of the **Forward Euler** method *(explizites Euler-Verfahren)* as a **first order** solver.
///
/// This uses default values for now as well as a simplified unit circle approach. No masses or constants.
///
/// ### Defaults
/// * r_0 = (1.0, 0.0, 0.0)
/// * v_0 = (0.0, 0.5, 0.0)
pub fn eval(dt: Real, duration: Real) -> io::Result<(Real, Real, Real, Real)> {
    let t_max: u64 = Real::ceil(duration / dt) as u64;

    let mut r = Vector::<Pos>::new(1.0, 0.0, 0.0);
    let mut v = Vector::<Vel>::new(0.0, 0.5, 0.0);

    let file = File::create("output.csv")?;
    let mut stream = BufWriter::new(file);

    let e_in = v.kinetic_energy() + r.potential_energy();
    println!("Initial total energy is {}", e_in);

    writeln!(stream, "#t r_0 r_1 r_2 v_0 v_1 v_2 total_energy")?;
    writeln!(
        stream,
        "0.0 {} {} {} {} {} {} {}",
        r.x, r.y, r.z, v.x, v.y, v.z, e_in
    )?;

    let dt_thresh = t_max / 1000;
    let mut t_thresh = dt_thresh;

    for ts in 0..t_max {
        let t = ts as Real * dt;
        if ts >= t_thresh {
            let e = v.kinetic_energy() + r.potential_energy();
            // println!("{} / {}", t, t_max);
            writeln!(
                stream,
                "{} {} {} {} {} {} {} {}",
                t, r.x, r.y, r.z, v.x, v.y, v.z, e
            )?;
            t_thresh += dt_thresh;
        }

        let a = Vector::<Acc>::new_acceleration(&r);

        // Calculates a timestep over the vector for Forward Euler.
        r = r + v.to_pos(dt);
        v = v + a.to_vel(dt);
    }

    let e = v.kinetic_energy() + r.potential_energy();

    let e = calc_energies(e_in, e);

    println!("Final total energy is {}", e.1);
    println!("absolute energy error : {}", e.2);
    println!("relative energy error : {}", e.3);

    stream.flush()?;
    Ok(e)
}

/// Produces absolute and relative energy error
/// ## Return
/// (
///     initial energy,
///     final energy,
///     absolute error,
///     relative error,
/// )
fn calc_energies(e_in: Real, e: Real) -> (Real, Real, Real, Real) {
    (e_in, e, e - e_in, (e - e_in) / e_in)
}
