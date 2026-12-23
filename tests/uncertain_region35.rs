//! Finite-difference check of the region 3 and region 5 gradients.
use ricemath_steam::region3::*;
use ricemath_steam::region5::*;
#[test]
fn fd() {
    let h = 1e-5;
    let f = |rho: f64, t: f64| region3(rho, t).unwrap();
    let g = region3_propagate(&[500.0, 650.0], &[0.0; 2], None).unwrap();
    for k in 0..10 { let a = g[k].unwrap();
        let d = (f(500.0+h,650.0).h - f(500.0-h,650.0).h)/(2.0*h);
        if k==5 { assert!((a.gradient[0]-d).abs() < 1e-6*d.abs().max(1e-3), "{} {}", a.gradient[0], d); } }
    let g = region3_pt_propagate(&[40.0, 700.0], &[0.0; 2], None).unwrap();
    let f = |p: f64, t: f64| region3_pt(p, t).unwrap();
    let d = (f(40.0+h,700.0).h - f(40.0-h,700.0).h)/(2.0*h);
    assert!((g[5].unwrap().gradient[0]-d).abs() < 1e-5*d.abs(), "{} {}", g[5].unwrap().gradient[0], d);
    let g = saturated_liquid_region3_propagate(&[640.0], &[0.0]).unwrap();
    let f = |t: f64| saturated_liquid_region3(t).unwrap();
    let d = (f(640.0+h).h - f(640.0-h).h)/(2.0*h);
    assert!((g[5].unwrap().gradient[0]-d).abs() < 1e-5*d.abs(), "{} {}", g[5].unwrap().gradient[0], d);
    let g = saturated_vapor_region3_propagate(&[640.0], &[0.0]).unwrap();
    let f = |t: f64| saturated_vapor_region3(t).unwrap();
    let d = (f(640.0+h).s - f(640.0-h).s)/(2.0*h);
    assert!((g[6].unwrap().gradient[0]-d).abs() < 1e-5*d.abs(), "{} {}", g[6].unwrap().gradient[0], d);
    let g = region5_propagate(&[1.0, 1500.0], &[0.0; 2], None).unwrap();
    let d = (region5(1.0,1500.0+h).unwrap().h - region5(1.0,1500.0-h).unwrap().h)/(2.0*h);
    assert!((g[5].unwrap().gradient[1]-d).abs() < 1e-6*d.abs());
}
