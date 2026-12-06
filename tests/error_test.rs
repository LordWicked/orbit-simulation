use orbit_simulation::{Real, forward_euler::eval};

#[test]
fn euler_error_test() {
    let mut a: [(Real, Real); 4] = [(0.0, 0.0); 4];
    let mut dt = 0.0001;
    for i in 0..4 {
        a[i].0 = dt;
        a[i].1 = eval(dt, 10.0).unwrap().3.abs();
        dt /= 10.0;
    }
    for i in 0..3 {
        // assert_eq!(a[i].1, a[i+1].1 * 10.0); 
        let check = check_order_one(a[i].0, a[i].1, a[i+1].0, a[i+1].1);
        println!("Order for timesteps {} and {} is {}", a[i].0, a[i+1].0, check.1);
        assert!(check.0, "Error at steps {} and {}, order is {}.", i, i+1, check.1);
    }
}

fn check_order_one(dt_1: Real, err_1: Real, dt_2: Real, err_2: Real) -> (bool, Real) {
    let ln_error = (err_1 / err_2).ln();
    let ln_dt = (dt_1 / dt_2).ln();
    let order = ln_error / ln_dt;
    (0.8 < order && order < 1.2, order) 
}