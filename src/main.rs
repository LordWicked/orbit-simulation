// use std::env::{self, Args};

use orbit_simulation::forward_euler;

fn main() -> Result<(), std::io::Error> {
    // let args: Vec<String> = env::args().collect();
    let _ = forward_euler::eval(0.0000001, 10.0);
    Ok(())
}
