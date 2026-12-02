use orbit_simulation::forward_euler::eval;

#[test]
fn large_ts_energy() {
    assert_eq!(
        eval(0.01, 10.0).unwrap_or_default(),
        (
            -0.875,
            0.3939872474753643,
            1.2689872474753643,
            -1.4502711399718449
        )
    );
}

#[test]
fn small_ts_energy() {
    assert_eq!(
        eval(0.0001, 10.0).unwrap_or_default(),
        (
            -0.875,
            -0.8000802281845583,
            0.07491977181544174,
            -0.08562259636050484
        )
    );
}

#[test]
fn accurate_ts_energy() {
    assert_eq!(
        eval(0.0000001, 10.0).unwrap_or_default(),
        (
            -0.875,
            -0.8748970249995396,
            0.00010297500046041463,
            -0.00011768571481190244
        )
    );
}