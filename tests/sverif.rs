//! SVERIF-2: fresh oracle points and the edge, property and error checks of docs/sverif/dod.md.
//!
//! The rows of `tests/sverif/generated/fresh_points.tsv` come from `tools/sverif/fresh_points.py`
//! (mpmath, route O). Tests marked `#[ignore = "SVERIF F<n>: ..."]` name a finding of
//! `docs/sverif/report.md` and fail on purpose with the code of the base.

mod common;

use ricemath_steam::region4::{saturation_pressure_slope, saturation_temperature_slope};
use ricemath_steam::region5::{region5_ph, region5_ps, region5_thermal_coefficients};
use ricemath_steam::select::{
    quality_ph, quality_ps, state_ph, state_ps, thermal_coefficients_pt, wet_properties_px,
};
use ricemath_steam::{
    Error, Float, State, b23_pressure, b23_temperature, region_of, region1, region2, region3,
    region5, saturated_liquid, saturated_vapor, saturation_pressure, saturation_temperature,
    state_pt, surface_tension, thermal_conductivity_background, viscosity,
};
use std::fs;

use common::Value;

/// One function by name; the result is the state or value as a getter of fields.
fn call<T: Float>(name: &str, field: &str, a: &[T]) -> Result<f64, Error> {
    let a0 = a[0];
    let a1 = a.get(1).copied().unwrap_or(a0);
    let st = |r: Result<State<T>, Error>| r.map(|s| s.field(field));
    let sc = |r: Result<T, Error>| r.map(Float::to_f64);
    match name {
        "region1" => st(region1(a0, a1)),
        "region2" => st(region2(a0, a1)),
        "region3" => st(region3(a0, a1)),
        "region5" => st(region5(a0, a1)),
        "state_pt" => st(state_pt(a0, a1)),
        "state_ph" => st(state_ph(a0, a1)),
        "state_ps" => st(state_ps(a0, a1)),
        "region5_ph" => st(region5_ph(a0, a1)),
        "region5_ps" => st(region5_ps(a0, a1)),
        "saturated_liquid" => st(saturated_liquid(a0)),
        "saturated_vapor" => st(saturated_vapor(a0)),
        "saturation_pressure" => sc(saturation_pressure(a0)),
        "saturation_temperature" => sc(saturation_temperature(a0)),
        "saturation_pressure_slope" => sc(saturation_pressure_slope(a0)),
        "saturation_temperature_slope" => sc(saturation_temperature_slope(a0)),
        "b23_pressure" => sc(b23_pressure(a0)),
        "b23_temperature" => sc(b23_temperature(a0)),
        "surface_tension" => sc(surface_tension(a0)),
        "viscosity" => sc(viscosity(a0, a1)),
        "thermal_conductivity_background" => sc(thermal_conductivity_background(a0, a1)),
        "quality_ph" => sc(quality_ph(a0, a1)),
        "quality_ps" => sc(quality_ps(a0, a1)),
        "region_of" => region_of(a0, a1).map(|r| f64::from(r as u8)),
        "thermal_coefficients_pt" => thermal_coefficients_pt(a0, a1).map(|v| v[0].to_f64()),
        "region5_thermal_coefficients" => {
            region5_thermal_coefficients(a0, a1).map(|v| v[0].to_f64())
        }
        "wet_properties_px" => wet_properties_px(a0, a1).map(|v| v[0].to_f64()),
        _ => panic!("unknown function {name}"),
    }
}

/// Reads the fresh points: (key, args, o, scale, k64, k32).
fn fresh() -> Vec<(String, Vec<f64>, f64, f64, f64, f64)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(
        text.starts_with("# generator: tools/sverif/fresh_points.py "),
        "first line"
    );
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("key\t"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let n = |s: &str| s.parse::<f64>().expect("number");
            let args = f[1..3]
                .iter()
                .filter(|v| **v != "-")
                .map(|v| n(v))
                .collect();
            (f[0].to_string(), args, n(f[3]), n(f[4]), n(f[5]), n(f[6]))
        })
        .collect()
}

/// The rows of finding F2: the saturated liquid within 0.04 K of the upper end of its range.
fn is_finding_row(key: &str, args: &[f64]) -> bool {
    key.starts_with("saturated_liquid.") && args[0] > 623.0 && key != "saturated_liquid.v"
}

fn replay_fresh<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let mut bad = Vec::new();
    let rows = fresh();
    for (key, args, o, scale, k64, k32) in &rows {
        let (name, field) = key.split_once('.').unwrap_or((key, ""));
        let a: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
        let k = if T::MANTISSA_DIGITS == 53 { k64 } else { k32 };
        if T::MANTISSA_DIGITS == 53 && is_finding_row(key, args) {
            continue; // covered by the ignored test of SVERIF F2
        }
        match call(name, field, &a) {
            Ok(y) if (y - o).abs() <= k * eps * scale => {}
            other => bad.push(format!("{key}{args:?}: oracle {o:e}, got {other:?}")),
        }
    }
    assert!(rows.len() > 200, "too few rows");
    assert!(
        bad.is_empty(),
        "{} failed rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn fresh_points_f64() {
    replay_fresh::<f64>();
}

#[test]
fn fresh_points_f32() {
    replay_fresh::<f32>();
}

#[test]
fn fresh_points_are_new() {
    let fx = |n: &str| {
        fs::read_to_string(format!("{}/tests/fixtures/{n}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    };
    let old: Vec<String> = [fx("values.tsv"), fx("values_f32.tsv")]
        .iter()
        .flat_map(|t| t.lines().filter(|l| !l.starts_with('#')))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            format!("{}|{}|{}", f[0].split('.').next().unwrap_or(""), f[1], f[2])
        })
        .collect();
    for (key, args, ..) in fresh() {
        let name = key.split('.').next().unwrap_or("");
        let a1 = args.get(1).map_or("-".to_string(), |v| format!("{v:?}"));
        assert!(
            !old.contains(&format!("{name}|{:?}|{a1}", args[0])),
            "{key} {args:?} is a fixture input"
        );
    }
}

/// Function, valid first argument, name of the first and of the second argument.
const FUNCS_TEXT: &str = "region1 10 p t;region2 1 p t;region3 400 rho t;region5 1 p t;state_pt 1 p t;\
state_ph 1 p h;state_ps 1 p s;region5_ph 1 p h;region5_ps 1 p s;viscosity 100 rho t;\
thermal_conductivity_background 100 rho t;region_of 1 p t;thermal_coefficients_pt 1 p t;\
region5_thermal_coefficients 1 p t;quality_ph 1 p h;quality_ps 1 p s;wet_properties_px 1 p x;\
saturated_liquid 500 t t;saturated_vapor 500 t t;saturation_pressure 500 t t;\
saturation_temperature 1 p p;saturation_pressure_slope 500 t t;saturation_temperature_slope 1 p p;\
b23_pressure 700 t t;b23_temperature 50 p p;surface_tension 400 t t";

fn funcs() -> Vec<(&'static str, f64, &'static str, &'static str)> {
    FUNCS_TEXT
        .split(';')
        .map(|e| {
            let f: Vec<&str> = e.split(' ').collect();
            (f[0], f[1].parse().expect("number"), f[2], f[3])
        })
        .collect()
}

fn is_two(name: &str) -> bool {
    !matches!(
        name,
        "saturated_liquid"
            | "saturated_vapor"
            | "saturation_pressure"
            | "saturation_temperature"
            | "saturation_pressure_slope"
            | "saturation_temperature_slope"
            | "b23_pressure"
            | "b23_temperature"
            | "surface_tension"
    )
}

fn bad_input<T: Float>(bad: T) {
    for (name, v1, n1, n2) in funcs() {
        let ok = T::from_f64(v1);
        // first argument bad
        let r = call(
            name,
            "h",
            &[bad, T::from_f64(1.0)][..if is_two(name) { 2 } else { 1 }],
        );
        assert!(
            matches!(&r, Err(Error::InvalidInput { name: n, .. }) if *n == n1),
            "{name}({bad:?}): {r:?}"
        );
        if is_two(name) {
            let r = call(name, "h", &[ok, bad]);
            assert!(
                matches!(&r, Err(Error::InvalidInput { name: n, .. }) if *n == n2),
                "{name}(_, {bad:?}): {r:?}"
            );
            let r = call(name, "h", &[bad, bad]);
            assert!(
                matches!(&r, Err(Error::InvalidInput { name: n, .. }) if *n == n1),
                "{name}(bad, bad): {r:?}"
            );
        }
    }
}

#[test]
fn nan_is_invalid_input_in_both_types() {
    bad_input(f64::NAN);
    bad_input(f32::NAN);
}

#[test]
fn infinities_are_invalid_input_in_both_types() {
    for s in [1.0, -1.0] {
        bad_input(s * f64::INFINITY);
        bad_input(if s > 0.0 {
            f32::INFINITY
        } else {
            f32::NEG_INFINITY
        });
    }
}

#[test]
fn zero_and_negative_are_invalid_input() {
    for bad in [0.0_f64, -1.0, -0.0] {
        for (name, ..) in funcs().iter().filter(|f| {
            !matches!(
                f.0,
                "viscosity" | "thermal_conductivity_background" | "region3"
            )
        }) {
            let a = [bad, 500.0][..if is_two(name) { 2 } else { 1 }].to_vec();
            let r = call::<f64>(name, "h", &a);
            assert!(
                matches!(r, Err(Error::InvalidInput { .. })),
                "{name}({bad}): {r:?}"
            );
        }
    }
}

#[test]
fn largest_finite_value_is_never_a_wrong_number() {
    for (name, v1, ..) in funcs() {
        let two = is_two(name);
        for big in [f64::MAX, f64::from(f32::MAX)] {
            let r = call::<f64>(name, "h", &[big, big][..if two { 2 } else { 1 }]);
            assert!(r.is_err(), "{name}({big:e}) gave {r:?}");
            let r = call::<f32>(name, "h", &[f32::MAX, f32::MAX][..if two { 2 } else { 1 }]);
            assert!(r.is_err(), "{name} f32 max gave {r:?}");
            let _ = v1;
        }
    }
}

#[test]
fn tiny_values_give_error_or_finite_never_nan() {
    for (name, ..) in funcs() {
        for tiny in [1e-300_f64, f64::from_bits(1)] {
            if let Ok(v) = call::<f64>(
                name,
                "h",
                &[tiny, 500.0][..if is_two(name) { 2 } else { 1 }],
            ) {
                assert!(v.is_finite(), "{name}({tiny:e}) = {v}");
            }
        }
        if let Ok(v) = call::<f32>(
            name,
            "h",
            &[f32::from_bits(1), 500.0][..if is_two(name) { 2 } else { 1 }],
        ) {
            assert!(v.is_finite(), "{name} f32 subnormal = {v}");
        }
    }
}

/// (function, arguments, the argument that is out of range, or "" when inside).
const ENDS: [(&str, &[f64], &str); 36] = [
    ("region1", &[100.0, 273.15], ""),
    ("region1", &[50.0, 623.15], ""),
    ("region1", &[50.0, 624.0], "t"),
    ("region1", &[101.0, 400.0], "p"),
    ("region1", &[50.0, 273.0], "t"),
    ("region2", &[1.0, 1073.15], ""),
    ("region2", &[1.0, 1074.0], "t"),
    ("region3", &[400.0, 863.15], ""),
    ("region3", &[400.0, 623.0], "t"),
    ("region3", &[400.0, 864.0], "t"),
    ("region5", &[50.0, 2273.15], ""),
    ("region5", &[1.0, 1073.15], ""),
    ("region5", &[51.0, 1500.0], "p"),
    ("region5", &[1.0, 2274.0], "t"),
    ("region5", &[1.0, 1073.0], "t"),
    ("saturation_pressure", &[273.15], ""),
    ("saturation_pressure", &[647.096], ""),
    ("saturation_pressure", &[648.0], "t"),
    ("saturation_temperature", &[22.064], ""),
    ("saturation_temperature", &[22.1], "p"),
    ("saturation_temperature", &[0.0005], "p"),
    ("b23_pressure", &[863.15], ""),
    ("b23_temperature", &[100.0], ""),
    ("b23_temperature", &[101.0], "p"),
    ("surface_tension", &[647.096], ""),
    ("surface_tension", &[648.0], "t"),
    ("viscosity", &[0.0, 1173.15], ""),
    ("viscosity", &[10.0, 1174.0], "t"),
    ("thermal_conductivity_background", &[0.0, 1173.15], ""),
    ("thermal_conductivity_background", &[10.0, 1174.0], "t"),
    ("region_of", &[50.0, 2273.15], ""),
    ("region_of", &[1.0, 2274.0], "t"),
    ("state_pt", &[100.0, 273.15], ""),
    ("state_pt", &[101.0, 400.0], "p"),
    ("saturated_liquid", &[623.15], ""),
    ("saturated_vapor", &[273.15], ""),
];

fn ends<T: Float>() {
    for (name, a, out) in ENDS {
        let a: Vec<T> = a.iter().map(|&v| T::from_f64(v)).collect();
        let r = call(name, "h", &a);
        if out.is_empty() {
            assert!(r.is_ok(), "{name}{a:?} should be inside: {r:?}");
        } else {
            let want = matches!(&r, Err(Error::OutOfRange { name: n, .. }) if *n == out);
            assert!(want, "{name}{a:?}: {r:?}");
        }
    }
}

#[test]
fn range_ends_accepted_and_beyond_rejected_f64() {
    ends::<f64>();
}

#[test]
fn range_ends_accepted_and_beyond_rejected_f32() {
    ends::<f32>();
}

#[test]
fn critical_temperature_rounded_in_f32_gives_zero_surface_tension() {
    let t = 647.096_f32;
    assert!(
        f64::from(t) > 647.096,
        "premise: the f32 value is above the decimal value"
    );
    assert_eq!(surface_tension(t).expect("accepted"), 0.0);
    let p = saturation_pressure(t).expect("accepted");
    assert!((f64::from(p) - 22.064).abs() < 1e-5, "{p}");
}

#[test]
fn state_pt_region3_is_out_of_range_for_p() {
    let r = state_pt(60.0_f64, 700.0);
    assert!(
        matches!(r, Err(Error::OutOfRange { name: "p", .. })),
        "{r:?}"
    );
}

#[test]
fn state_pt_equals_the_region_function_bit_for_bit() {
    for (p, t, r) in [(10.0, 400.0, 1), (1.0, 500.0, 2), (1.0, 1500.0, 5)] {
        let a = state_pt(p, t).expect("state");
        let b = match r {
            1 => region1(p, t),
            2 => region2(p, t),
            _ => region5(p, t),
        }
        .expect("region");
        assert_eq!(a, b);
    }
}

#[test]
fn identities_h_rho_cp_cv_on_fresh_points() {
    let mut n = 0;
    for (key, a, ..) in fresh()
        .iter()
        .filter(|r| r.0.rsplit('.').next() == Some("h") && !r.0.starts_with("region3"))
    {
        let name = key.split('.').next().unwrap_or("");
        let s = |f: &str| call::<f64>(name, f, &a.clone()).expect("state");
        let (h, u, v) = (s("h"), s("u"), s("v"));
        let p = if name.starts_with("saturated") {
            call::<f64>("saturation_pressure", "", &a[..1]).expect("ps")
        } else {
            a[0]
        };
        assert!(
            (h - (u + p * 1000.0 * v)).abs() <= 1e-9 * h.abs().max(1.0),
            "{key}: h = u + pv"
        );
        assert!((s("rho") * v - 1.0).abs() < 1e-12, "{key}: rho v");
        assert!(s("cp") > s("cv") && s("cv") > 0.0, "{key}: cp > cv > 0");
        n += 1;
    }
    assert!(n >= 8, "{n}");
}

#[test]
fn saturation_is_monotone_and_round_trips() {
    let mut last = 0.0;
    for i in 1..60 {
        let t = 273.15 + f64::from(i) * 6.2;
        let p = saturation_pressure(t).expect("ps");
        assert!(p > last, "ps rises at {t}");
        last = p;
        let back = saturation_temperature(p).expect("ts");
        assert!(((back - t) / t).abs() < 1e-9, "round trip {t}: {back}");
    }
}

#[test]
fn determinism_two_calls_are_bit_identical() {
    assert_eq!(region2(1.0_f64, 700.0), region2(1.0_f64, 700.0));
    assert_eq!(region3(322.0_f32, 650.0), region3(322.0_f32, 650.0));
}

#[test]
fn fixture_replay_still_runs() {
    let r = common::replay::<f64, _, _>("region1", |a| region1(a[0], a[1]));
    assert!(r.counts().0 > 0);
}

#[test]
fn f1_round_trip_at_the_lower_end_of_the_saturation_line() {
    let p = saturation_pressure(273.15_f64).expect("ps");
    let t =
        saturation_temperature(p).expect("a pressure given by the crate itself must be accepted");
    assert!(((t - 273.15) / 273.15).abs() < 1e-9, "{t}");
    let p32 = saturation_pressure(273.15_f32).expect("ps f32");
    let t32 = saturation_temperature(p32).expect("the f32 pressure must be accepted");
    let want = f64::from(273.15_f32);
    assert!(((f64::from(t32) - want) / want).abs() < 1e-9, "{t32}");
}

#[test]
#[ignore = "SVERIF F2: saturated_liquid near 623.15 K exceeds the fixture bound of cv, w and h"]
fn f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound() {
    let eps = f64::EPSILON;
    let mut bad = Vec::new();
    for (key, args, o, scale, k64, _) in fresh().iter().filter(|r| is_finding_row(&r.0, &r.1)) {
        let field = key.split_once('.').map_or("", |x| x.1);
        let y = call::<f64>("saturated_liquid", field, args).expect("inside the range");
        if (y - o).abs() > k64 * eps * scale {
            bad.push(format!(
                "{key}{args:?}: oracle {o:e}, got {y:e}, bound {:e}",
                k64 * eps * scale
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}
