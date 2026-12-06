use orbit_simulation::{Real, check_order, forward_euler::eval};

#[test]
fn euler_error_test() {
    let mut a: [(Real, Real); 4] = [(0.0, 0.0); 4];
    let mut dt = 0.00001;
    for e in &mut a {
        e.0 = dt;
        e.1 = eval(dt, 10.0).unwrap().3.abs();
        dt /= 10.0;
    }
    for i in 0..3 {
        let check = check_order(a[i].0, a[i].1, a[i + 1].0, a[i + 1].1);
        println!(
            "Order for timesteps {:.5e} and {:.5e} is {:.5e}",
            a[i].0,
            a[i + 1].0,
            check
        );
        assert!(
            0.95 < check && check < 1.05,
            "Error at steps {} and {}, order is {:.5e}.",
            i,
            i + 1,
            check
        );
    }
}
