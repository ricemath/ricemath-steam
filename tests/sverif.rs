//! SVERIF-2: fresh oracle points and the edge, property and error checks of docs/sverif/dod.md.
//!
//! The rows of `tests/sverif/generated/fresh_points.tsv` come from `tools/sverif/fresh_points.py`
//! (mpmath, route O). Release verification rows are extracted independently from the
//! registered IF97 release by `tools/oracle/gen_release_tables.py` (route T).

mod common;

use ricemath_steam::region3::{region3_pt, saturated_liquid_region3, saturated_vapor_region3};
use ricemath_steam::region4::{
    saturation_pressure_slope, saturation_temperature_slope, vaporization_enthalpy,
};
use ricemath_steam::region5::{region5_ph, region5_ps, region5_thermal_coefficients};
use ricemath_steam::select::{
    Region, quality_ph, quality_ps, state_ph, state_ps, thermal_coefficients_pt, wet_properties_px,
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
    let coefficient = match field {
        "kappa" => 1,
        "mu" => 2,
        _ => 0,
    };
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
        "region3_pt" => st(region3_pt(a0, a1)),
        "saturated_liquid_region3" => st(saturated_liquid_region3(a0)),
        "saturated_vapor_region3" => st(saturated_vapor_region3(a0)),
        "vaporization_enthalpy" => sc(vaporization_enthalpy(a0)),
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
        "thermal_coefficients_pt" => {
            thermal_coefficients_pt(a0, a1).map(|v| v[coefficient].to_f64())
        }
        "region5_thermal_coefficients" => {
            region5_thermal_coefficients(a0, a1).map(|v| v[coefficient].to_f64())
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

fn replay_fresh<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let mut bad = Vec::new();
    let rows = fresh();
    for (key, args, o, scale, k64, k32) in &rows {
        if key.starts_with("critical:") {
            continue; // the spec anchors of D2.24, see `d2_24_critical_anchors`
        }
        let (name, field) = key.split_once('.').unwrap_or((key, ""));
        let a: Vec<T> = args.iter().map(|&v| T::from_f64(v)).collect();
        let k = if T::MANTISSA_DIGITS == 53 { k64 } else { k32 };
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
        if key.starts_with("critical:") {
            continue; // spec constants, not drawn inputs
        }
        let name = key.split('.').next().unwrap_or("");
        let a1 = args.get(1).map_or("-".to_string(), |v| format!("{v:?}"));
        assert!(
            !old.contains(&format!("{name}|{:?}|{a1}", args[0])),
            "{key} {args:?} is a fixture input"
        );
    }
}

/// The fresh rows of one key.
fn fresh_of(key: &str) -> Vec<(Vec<f64>, f64, f64, f64, f64)> {
    fresh()
        .into_iter()
        .filter(|r| r.0 == key)
        .map(|(_, a, o, scale, k64, k32)| (a, o, scale, k64, k32))
        .collect()
}

#[test]
fn d2_14_to_d2_21_each_extra_function_has_10_fresh_points() {
    let keys = "region3_pt.rho saturated_liquid_region3.rho saturated_vapor_region3.rho \
        saturation_pressure_slope saturation_temperature_slope vaporization_enthalpy \
        region5_thermal_coefficients.alpha thermal_coefficients_pt.alpha region5_ph.t region5_ps.t \
        state_ph.t state_ps.t quality_ph quality_ps wet_properties_px";
    for key in keys.split_whitespace() {
        assert!(
            fresh_of(key).len() >= 10,
            "{key}: fewer than 10 fresh points"
        );
    }
}

/// D2.20 in one type: the forward value at the result t meets the target within one t step
/// (the forward change over one step) plus the forward rounding (k of the data file).
fn inverse_forward_meets_the_target<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let r = 0.461_526;
    for name in ["region5_ph", "region5_ps", "state_ph", "state_ps"] {
        let rows = fresh_of(&format!("{name}.t"));
        assert_eq!(rows.len(), 10, "{name}");
        for (a, _, _, k64, k32) in rows {
            let k = if T::MANTISSA_DIGITS == 53 { k64 } else { k32 };
            let (p, x) = (T::from_f64(a[0]), T::from_f64(a[1]));
            let st = match name {
                "region5_ph" => region5_ph(p, x),
                "region5_ps" => region5_ps(p, x),
                "state_ph" => state_ph(p, x),
                _ => state_ps(p, x),
            }
            .expect(name);
            let t = st.t.to_f64();
            let fwd = if name.starts_with("region5") {
                region5(p, st.t)
            } else {
                state_pt(p, st.t)
            }
            .expect("forward");
            let fld = if name.ends_with('h') { "h" } else { "s" };
            let target = x.to_f64();
            let got = fwd.field(fld);
            let cp = fwd.cp.to_f64();
            let (slope, floor) = if fld == "h" { (cp, r * t) } else { (cp / t, r) };
            let step = slope * t * eps;
            let bound = step + k * eps * target.abs().max(floor);
            assert!(
                (got - target).abs() <= bound,
                "{name}({a:?}): t {t}, forward {got}, target {target}, bound {bound:e}"
            );
        }
    }
}

#[test]
fn d2_20_inverse_forward_value_meets_the_target_within_one_step_f64() {
    inverse_forward_meets_the_target::<f64>();
}

#[test]
fn d2_20_inverse_forward_value_meets_the_target_within_one_step_f32() {
    inverse_forward_meets_the_target::<f32>();
}

/// D2.24 in one type: `saturation_pressure(647.096)` and `region3(322, 647.096).p` give 22.064 `MPa`.
fn critical_anchors<T: Float>() {
    let eps = T::EPSILON.to_f64();
    let tc = T::from_f64(647.096);
    for (key, got) in [
        (
            "critical:saturation_pressure",
            saturation_pressure(tc).map(Float::to_f64),
        ),
        (
            "critical:region3.p",
            region3(T::from_f64(322.0), tc).map(|s| s.p.to_f64()),
        ),
    ] {
        let rows = fresh_of(key);
        assert_eq!(rows.len(), 1, "{key}");
        let (_, o, scale, k64, k32) = rows[0].clone();
        let k = if T::MANTISSA_DIGITS == 53 { k64 } else { k32 };
        assert!(
            (o - 22.064).abs() <= 1e-6 * 22.064,
            "{key}: oracle {o} is not 22.064"
        );
        let y = got.expect(key);
        assert!(
            (y - o).abs() <= k * eps * scale,
            "{key}: oracle {o}, got {y}, k {k}"
        );
    }
}

#[test]
fn d2_24_critical_anchors_f64() {
    critical_anchors::<f64>();
}

#[test]
fn d2_24_critical_anchors_f32() {
    critical_anchors::<f32>();
}

/// Function, valid first argument, name of the first and of the second argument.
const FUNCS_TEXT: &str = "region1 10 p t;region2 1 p t;region3 400 rho t;region5 1 p t;state_pt 1 p t;\
state_ph 1 p h;state_ps 1 p s;region5_ph 1 p h;region5_ps 1 p s;viscosity 100 rho t;\
thermal_conductivity_background 100 rho t;region_of 1 p t;thermal_coefficients_pt 1 p t;\
region5_thermal_coefficients 1 p t;quality_ph 1 p h;quality_ps 1 p s;wet_properties_px 1 p x;\
saturated_liquid 500 t t;saturated_vapor 500 t t;saturation_pressure 500 t t;\
saturation_temperature 1 p p;saturation_pressure_slope 500 t t;saturation_temperature_slope 1 p p;\
b23_pressure 700 t t;b23_temperature 50 p p;surface_tension 400 t t;region3_pt 50 p t;\
saturated_liquid_region3 640 t t;saturated_vapor_region3 640 t t;vaporization_enthalpy 500 t t";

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
            | "saturated_liquid_region3"
            | "saturated_vapor_region3"
            | "vaporization_enthalpy"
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
fn edge_loops_cover_the_30_public_functions() {
    assert_eq!(funcs().len(), 30, "D3.1 to D3.5 loop over 30 functions");
    let added = "region3_pt saturated_liquid_region3 saturated_vapor_region3 vaporization_enthalpy";
    for name in added.split_whitespace() {
        assert!(funcs().iter().any(|f| f.0 == name), "{name} not looped");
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
        let t = 273.15_f64 + f64::from(i) * 6.2;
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

/// SVERIF F2: the f64 saturated liquid and vapor above 623 K meet the k64 of the fixture header
/// (`saturated_liquid` u, h, cv, w widened by owner decision, `docs/sverif/report.md` F2).
#[test]
fn f2_saturated_liquid_near_the_upper_end_meets_the_fixture_bound() {
    let eps = f64::EPSILON;
    let mut bad = Vec::new();
    let mut seen = [0_usize; 2];
    for (key, args, o, scale, k64, _) in fresh().iter().filter(|r| r.1[0] > 623.0) {
        let Some((name, field)) = key.split_once('.') else {
            continue;
        };
        let slot = match name {
            "saturated_liquid" => 0,
            "saturated_vapor" => 1,
            _ => continue,
        };
        seen[slot] += 1;
        let y = call::<f64>(name, field, args).expect("inside the range");
        if (y - o).abs() > k64 * eps * scale {
            bad.push(format!(
                "{key}{args:?}: oracle {o:e}, got {y:e}, bound {:e}",
                k64 * eps * scale
            ));
        }
    }
    assert!(
        seen[0] >= 4 && seen[1] >= 4,
        "too few rows above 623 K: {seen:?}"
    );
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The functions that return a `State`.
const STATES: &str = "region1 region2 region3 region5 state_pt state_ph state_ps region5_ph \
region5_ps region3_pt saturated_liquid saturated_vapor saturated_liquid_region3 saturated_vapor_region3";

/// Every output of one call: all fields of a state, all items of an array, or the scalar.
fn outputs<T: Float>(name: &str, a: &[T]) -> Result<Vec<f64>, Error> {
    const FIELDS: [&str; 10] = ["p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"];
    let (a0, a1) = (a[0], a.get(1).copied().unwrap_or(a[0]));
    let arr = |v: &[T]| v.iter().map(|x| x.to_f64()).collect::<Vec<f64>>();
    match name {
        "thermal_coefficients_pt" => thermal_coefficients_pt(a0, a1).map(|v| arr(&v)),
        "region5_thermal_coefficients" => region5_thermal_coefficients(a0, a1).map(|v| arr(&v)),
        "wet_properties_px" => wet_properties_px(a0, a1).map(|v| arr(&v)),
        _ => {
            if !STATES.split_whitespace().any(|n| n == name) {
                return call(name, "", a).map(|v| vec![v]);
            }
            FIELDS.iter().map(|f| call(name, f, a)).collect()
        }
    }
}

/// Five points of regions 1 and 2, and five of region 5, as (p, t).
const LOW: [(f64, f64); 5] = [
    (10.0, 400.0),
    (1.0, 500.0),
    (0.1, 350.0),
    (5.0, 700.0),
    (20.0, 600.0),
];
const HIGH: [(f64, f64); 5] = [
    (1.0, 1500.0),
    (10.0, 1200.0),
    (30.0, 2000.0),
    (0.5, 1100.0),
    (50.0, 1800.0),
];

/// Five valid inputs of every public function: the fresh points, and forward values for the inverses.
fn five_inputs() -> Vec<(String, Vec<f64>)> {
    let mut out: Vec<(String, Vec<f64>)> = Vec::new();
    for (key, args, ..) in fresh() {
        let name = key.split('.').next().unwrap_or("").to_string();
        if !out.iter().any(|(n, a)| *n == name && *a == args)
            && out.iter().filter(|(n, _)| *n == name).count() < 5
        {
            out.push((name, args));
        }
    }
    for (p, t) in LOW {
        let st = state_pt(p, t).expect("state");
        out.push(("state_ph".into(), vec![p, st.h]));
        out.push(("state_ps".into(), vec![p, st.s]));
        out.push(("thermal_coefficients_pt".into(), vec![p, t]));
        out.push(("region_of".into(), vec![p, t]));
    }
    for (p, t) in HIGH {
        let st = region5(p, t).expect("state");
        out.push(("region5_ph".into(), vec![p, st.h]));
        out.push(("region5_ps".into(), vec![p, st.s]));
        out.push(("region5_thermal_coefficients".into(), vec![p, t]));
    }
    for (p, x) in [(1.0, 0.3), (0.1, 0.5), (5.0, 0.9), (10.0, 0.1), (0.01, 0.7)] {
        let ts = saturation_temperature(p).expect("ts");
        let (l, g) = (
            saturated_liquid(ts).expect("l"),
            saturated_vapor(ts).expect("g"),
        );
        out.push(("quality_ph".into(), vec![p, x * g.h + (1.0 - x) * l.h]));
        out.push(("quality_ps".into(), vec![p, x * g.s + (1.0 - x) * l.s]));
        out.push(("wet_properties_px".into(), vec![p, x]));
    }
    out
}

/// The functions whose f32 output differs from the rounded f64 output (finding F5 lists them).
fn rounding_differences(only: Option<&str>) -> Vec<String> {
    let points = five_inputs();
    let mut bad = Vec::new();
    for (name, ..) in funcs()
        .into_iter()
        .filter(|f| only.is_none_or(|o| o == f.0))
    {
        let mine: Vec<_> = points.iter().filter(|(n, _)| n == name).collect();
        assert!(mine.len() >= 5, "{name}: {} inputs", mine.len());
        for (_, a64) in mine {
            // The f32 call reads the f32 input; the f64 call reads the same value widened.
            let a32: Vec<f32> = a64.iter().map(|&v| <f32 as Float>::from_f64(v)).collect();
            let a64: Vec<f64> = a32.iter().map(|&v| f64::from(v)).collect();
            let y64 = outputs::<f64>(name, &a64).expect("f64 accepted");
            let y32 = outputs::<f32>(name, &a32).expect("f32 accepted");
            for (i, (w, g)) in y64.iter().zip(&y32).enumerate() {
                let want = <f32 as Float>::from_f64(*w).to_bits();
                if want != <f32 as Float>::from_f64(*g).to_bits() {
                    bad.push(format!("{name}{a64:?}[{i}]: f64 {w:e}, f32 {g:e}"));
                }
            }
        }
    }
    bad
}

#[test]
fn f32_result_is_the_f64_result_rounded_once_bit_for_bit() {
    let bad = rounding_differences(None);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn f5_vaporization_enthalpy_f32_is_the_f64_result_rounded_once() {
    let bad = rounding_differences(Some("vaporization_enthalpy"));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Relative bound of the Clapeyron check: region 4, region 1 and region 2 are separate fits.
const CLAPEYRON_REL: f64 = 1e-3;

#[test]
fn clapeyron_relation_at_10_temperatures() {
    for i in 0..10 {
        let t = 280.0 + f64::from(i) * 37.0;
        let p = saturation_pressure(t).expect("ps");
        let dv = saturated_vapor(t).expect("g").v - saturated_liquid(t).expect("l").v;
        // MPa m^3/kg is 1000 kJ/kg.
        let rhs = 1000.0 * t * saturation_pressure_slope(t).expect("slope") * dv;
        let h = vaporization_enthalpy(t).expect("latent");
        assert!(((h - rhs) / h).abs() < CLAPEYRON_REL, "{t} K: {h} vs {rhs}");
        let inv = saturation_temperature_slope(p).expect("inverse slope");
        let back = saturation_pressure_slope(saturation_temperature(p).expect("ts"));
        assert!(
            (inv * back.expect("slope") - 1.0).abs() < 1e-9,
            "D4.8 at {p} MPa"
        );
    }
}

#[test]
fn cp_minus_cv_equals_the_thermal_identity() {
    for (p, t) in LOW {
        let st = state_pt(p, t).expect("state");
        let [alpha, kappa, _] = thermal_coefficients_pt(p, t).expect("coefficients");
        let rhs = 1000.0 * t * st.v * alpha * alpha / kappa;
        assert!(((st.cp - st.cv) - rhs).abs() <= 1e-9 * st.cp, "{p} {t}");
    }
    for (p, t) in HIGH {
        let st = region5(p, t).expect("state");
        let [alpha, kappa, _] = region5_thermal_coefficients(p, t).expect("coefficients");
        let rhs = 1000.0 * t * st.v * alpha * alpha / kappa;
        assert!(((st.cp - st.cv) - rhs).abs() <= 1e-9 * st.cp, "{p} {t}");
    }
}

/// A repeatable stream in [0, 1) for the round trips; no secrecy is needed.
fn stream(seed: u64) -> impl FnMut() -> f64 {
    let mut x = seed;
    move || {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(x >> 40).expect("24 bits")) / f64::from(1_u32 << 24)
    }
}

/// Asserts that a round trip gives back its start within 1e-9 relative.
fn close(what: &str, got: f64, want: f64) {
    let ok = ((got - want) / want).abs() < 1e-9;
    assert!(ok, "{what}: {got} vs {want}");
}

#[test]
fn inverse_functions_round_trip_at_100_points() {
    let mut r = stream(20_261_207);
    let mut n = [0; 3];
    while n[0] < 100 {
        let (p, t) = (0.001 * 1e5_f64.powf(r()), 280.0 + 790.0 * r());
        if let Ok(st) = state_pt(p, t)
            && region_of(p, t).is_ok_and(|g| g as u8 != 5)
        {
            close("state_ph", state_ph(p, st.h).expect("ph").t, t);
            close("state_ps", state_ps(p, st.s).expect("ps").t, t);
            n[0] += 1;
        }
    }
    while n[1] < 100 {
        let (p, t) = (0.001 * 5e4_f64.powf(r()), 1073.15 + 1200.0 * r());
        let st = region5(p, t).expect("region5");
        close("region5_ph", region5_ph(p, st.h).expect("ph").t, t);
        close("region5_ps", region5_ps(p, st.s).expect("ps").t, t);
        n[1] += 1;
    }
    while n[2] < 100 {
        let t = 647.1 + 216.0 * r();
        let p = b23_pressure(t).expect("b23") * 1.0001 + 40.0 * r();
        if let Ok(st) = region3_pt(p, t) {
            close("region3_pt", region3(st.rho, t).expect("region3").p, p);
            n[2] += 1;
        }
    }
}

#[test]
fn each_error_variant_is_reachable_from_a_public_call() {
    assert!(matches!(
        region1(f64::NAN, 300.0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        region1(101.0_f64, 300.0),
        Err(Error::OutOfRange { name: "p", .. })
    ));
    assert!(matches!(
        region5_thermal_coefficients(f64::from_bits(1), 1500.0),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn f6_pressure_slope_near_the_critical_point_meets_the_data_bound() {
    let eps = f64::EPSILON;
    let mut bad = Vec::new();
    let rows: Vec<_> = fresh()
        .into_iter()
        .filter(|r| r.0 == "saturation_pressure_slope" && r.1[0] > 595.0)
        .collect();
    assert!(rows.len() >= 2, "too few slope rows above 595 K");
    for (key, args, o, scale, k64, _) in &rows {
        let y = call::<f64>(key, "", args).expect("inside the range");
        if (y - o).abs() > k64 * eps * scale {
            bad.push(format!("{key}{args:?}: oracle {o:e}, got {y:e}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

// SVERIF-4 recheck 1: property checks for statements that SVERIF-2 left SKIPPED.

/// Relative bound of the junction check at 623.15 K: regions 1, 2 and 3 are separate fits.
const JUNCTION_REL: f64 = 1e-3;

#[test]
fn d4_6_surface_tension_falls_and_is_zero_at_the_critical_point() {
    let mut last = f64::INFINITY;
    for i in 0..=40 {
        let t = 273.15_f64 + f64::from(i) * (647.0 - 273.15) / 40.0;
        let s = surface_tension(t).expect("in range");
        assert!(s > 0.0 && s < last, "{t} K: {s}");
        last = s;
    }
    assert_eq!(surface_tension(647.096_f64).expect("critical").to_bits(), 0);
}

#[test]
fn d4_9_vaporization_enthalpy_falls_and_is_positive() {
    let mut last = f64::INFINITY;
    for i in 0..=35 {
        let t = 273.15_f64 + f64::from(i) * 10.0;
        let h = vaporization_enthalpy(t).expect("in range");
        assert!(h > 0.0 && h < last, "{t} K: {h}");
        last = h;
    }
}

#[test]
fn d4_10_saturated_states_share_p_and_t_and_order_the_densities() {
    let mut last: Option<(State<f64>, State<f64>)> = None;
    for i in 0..=35 {
        let t = 273.15_f64 + f64::from(i) * 10.0;
        let (l, g) = (
            saturated_liquid(t).expect("l"),
            saturated_vapor(t).expect("g"),
        );
        assert!(
            l.p.to_bits() == g.p.to_bits() && l.t.to_bits() == g.t.to_bits(),
            "{t} K"
        );
        assert!(l.rho > g.rho, "{t} K");
        if let Some((pl, pg)) = last {
            assert!(l.h > pl.h && g.rho > pg.rho, "{t} K");
        }
        last = Some((l, g));
    }
    let mut prev = (f64::INFINITY, 0.0);
    for i in 0..=23 {
        let t = 623.15 + f64::from(i);
        let l = saturated_liquid_region3(t).expect("l3");
        let g = saturated_vapor_region3(t).expect("g3");
        assert!(l.rho > 322.0 && 322.0 > g.rho, "{t} K");
        assert!(l.rho < prev.0 && g.rho > prev.1, "{t} K");
        prev = (l.rho, g.rho);
    }
}

#[test]
fn d4_11_region3_saturation_meets_the_low_side_at_623_15_k() {
    let t = 623.15_f64;
    let pairs = [
        (
            saturated_liquid(t).expect("l"),
            saturated_liquid_region3(t).expect("l3"),
        ),
        (
            saturated_vapor(t).expect("g"),
            saturated_vapor_region3(t).expect("g3"),
        ),
    ];
    for (a, b) in pairs {
        for (what, x, y) in [("rho", a.rho, b.rho), ("h", a.h, b.h), ("s", a.s, b.s)] {
            assert!(((x - y) / x).abs() < JUNCTION_REL, "{what}: {x} vs {y}");
        }
    }
}

#[test]
fn d3_23_and_d4_16_wet_properties_mix_the_saturated_states() {
    for p in [0.01_f64, 0.1, 1.0, 10.0] {
        let t = saturation_temperature(p).expect("ts");
        let (l, g) = (
            saturated_liquid(t).expect("l"),
            saturated_vapor(t).expect("g"),
        );
        let [l4, g4] = [[l.v, l.u, l.h, l.s], [g.v, g.u, g.h, g.s]];
        for x in [0.0, 0.5, 1.0] {
            let m = wet_properties_px(p, x).expect("wet");
            for i in 0..4 {
                let want = (1.0 - x) * l4[i] + x * g4[i];
                assert!((m[i] - want).abs() <= 1e-9 * want.abs(), "{p} {x} {i}");
            }
        }
        for x in [-0.1, 1.1] {
            assert!(matches!(
                wet_properties_px(p, x),
                Err(Error::OutOfRange { name: "x", .. })
            ));
        }
    }
}

#[test]
fn d3_16_ideal_gas_limit_at_1e_6_mpa() {
    for t in [300.0_f64, 600.0, 1000.0] {
        let st = region2(1e-6, t).expect("region2");
        assert!(
            ((1000.0 * st.p * st.v) / (0.461_526 * t) - 1.0).abs() < 1e-6,
            "{t}"
        );
    }
    for t in [1100.0_f64, 2000.0] {
        let st = region5(1e-6, t).expect("region5");
        assert!(
            ((1000.0 * st.p * st.v) / (0.461_526 * t) - 1.0).abs() < 1e-6,
            "{t}"
        );
    }
}

#[test]
fn d4_13_thermal_coefficients_are_positive_and_ideal_at_low_p() {
    for t in [400.0_f64, 700.0, 1000.0] {
        let [a, k, _] = thermal_coefficients_pt(1e-4, t).expect("coefficients");
        assert!(a > 0.0 && k > 0.0, "{t}");
        assert!(
            (a * t - 1.0).abs() < 1e-3 && (k * 1e-4 - 1.0).abs() < 1e-3,
            "{t}"
        );
    }
}

/// D7.8: a value 1 percent away from the oracle (the fixture is not changed; the result is
/// moved instead, which is the same difference) makes the replay fail.
#[test]
#[should_panic(expected = "failed rows")]
fn d7_8_a_one_percent_change_fails_the_replay() {
    common::replay::<f64, _, _>("saturation_pressure", |a| {
        saturation_pressure(a[0]).map(|v| v * 1.01)
    });
}

// SVERIF-FIX-R2-4: the hard cases, the edge rules and the open property statements.

/// The class of `region_of` as its region number (1, 2, 3, 5), or 0 for an error.
/// (`Region as u8` is the variant index 0 to 3, not the region number.)
fn class<T: Float>(p: f64, t: f64) -> u8 {
    let all = [Region::One, Region::Two, Region::Three, Region::Five];
    region_of(T::from_f64(p), T::from_f64(t)).map_or(0, |r| {
        let i = all.iter().position(|&a| a == r).expect("a known region");
        [1, 2, 3, 5][i]
    })
}

#[test]
fn d3_9_region_of_switches_branch_1e_4_from_each_boundary() {
    let up = |x: f64| x * (1.0 + 1e-4);
    let down = |x: f64| x * (1.0 - 1e-4);
    for t in [300.0_f64, 450.0, 600.0] {
        let ps = saturation_pressure(t).expect("ps");
        assert_eq!((class::<f64>(up(ps), t), class::<f64>(down(ps), t)), (1, 2));
    }
    for t in [650.0_f64, 700.0, 800.0] {
        let pb = b23_pressure(t).expect("b23");
        assert_eq!((class::<f64>(up(pb), t), class::<f64>(down(pb), t)), (3, 2));
    }
    let cases: [(f64, f64, u8); 14] = [
        (20.0, 623.15 - 1e-4, 1),
        (20.0, 623.15 + 1e-4, 3),
        (10.0, 623.15 + 1e-4, 2),
        (100.0, 863.15 - 1e-4, 3),
        (100.0, 863.15 + 1e-4, 2),
        (40.0, 1073.15 - 1e-4, 2),
        (40.0, 1073.15 + 1e-4, 5),
        (60.0, 1073.15 - 1e-4, 2),
        (60.0, 1073.15 + 1e-4, 0),
        (50.0, 2273.15 - 1e-4, 5),
        (50.0, 2273.15 + 1e-4, 0),
        (50.0 + 1e-4, 1500.0, 0),
        (1.0, 273.15 - 1e-4, 0),
        (100.0 + 1e-4, 400.0, 0),
    ];
    for (p, t, want) in cases {
        assert_eq!(class::<f64>(p, t), want, "{p} {t}");
    }
}

#[test]
fn d3_12_region_of_at_the_corners_and_exact_boundaries() {
    let pb = b23_pressure(863.15_f64).expect("b23");
    assert!(pb > 100.0 && pb < 100.0 + 1e-3, "{pb}");
    // (p, t, class in f64); 0 is an error. Each case is also run in f32.
    let cases: [(f64, f64, u8); 12] = [
        (100.0, 273.15, 1),
        (1e-4, 273.15, 2),
        (100.0, 623.15, 1),
        (1e-4, 623.15, 2),
        // B23 meets 100 MPa at 863.15 K; in f64 b23_pressure(863.15) is just above 100: region 2.
        (100.0, 863.15, 2),
        (100.0, 863.15 - 0.1, 3),
        (100.0, 1073.15, 5),
        (50.0, 1073.15, 5),
        (50.0, 2273.15, 5),
        (1e-4, 2273.15, 5),
        (100.0, 2273.15, 0),
        (100.0, 1500.0, 0),
    ];
    for (p, t, want) in cases {
        assert_eq!(class::<f64>(p, t), want, "f64 {p} {t}");
        // f32 gives the f64 class at the exact values or at its rounded inputs (623.15 and
        // 1073.15 round up in f32, so they cross the boundary there), nothing else.
        let (p32, t32): (f32, f32) = (Float::from_f64(p), Float::from_f64(t));
        let rounded = class::<f64>(f64::from(p32), f64::from(t32));
        let f = class::<f32>(p, t);
        assert!(f == want || f == rounded, "f32 {p} {t}: {f}");
    }
    // The two exact boundaries that change class in f32 through the rounded input.
    assert_eq!(class::<f32>(100.0, 623.15), 3);
    assert_eq!(class::<f32>(100.0, 1073.15), 0);
}

#[test]
fn d3_13_region2_at_100_mpa_above_863_15_k_in_f32() {
    // 20 points from 863.15 K up to 1062.65 K (f32 1073.15 rounds above the f64 range end).
    for i in 0..20 {
        let t32 = Float::from_f64(863.15 + 210.0 * f64::from(i) / 20.0);
        let a = region2(100.0_f32, t32).expect("f32");
        let b = region2(100.0_f64, f64::from(t32)).expect("f64");
        for f in ["v", "u", "h", "s", "cp", "cv", "w"] {
            let (x, y) = (a.field(f), b.field(f));
            assert!(x.is_finite(), "{t32} {f}");
            let once: f32 = Float::from_f64(y);
            assert_eq!(x.to_bits(), f64::from(once).to_bits(), "{t32} {f}");
        }
    }
}

#[test]
fn d3_14_region3_at_the_critical_density_1_k_above_tc() {
    let rho = 322.0_f64;
    let at = |t: f64| region3(rho, t).expect("region3");
    let (a, b, c) = (at(647.096), at(648.096), at(649.096));
    for f in ["p", "u", "h", "s", "cp", "cv", "w"] {
        assert!(b.field(f).is_finite() && b.field(f) > 0.0, "{f}");
    }
    assert!(a.p < b.p && b.p < c.p);
    // In f32 the result is the f64 result at the same (rounded) inputs, rounded once.
    let t32 = 648.096_f32;
    let b32 = region3(322.0_f32, t32).expect("f32");
    let b64 = region3(322.0_f64, f64::from(t32)).expect("f64 at the f32 input");
    for f in ["p", "u", "h", "s", "cp", "cv", "w"] {
        let (x, y) = (b32.field(f), b64.field(f));
        assert!(
            x.is_finite() && ((x - y) / y).abs() < 1e-6,
            "f32 {f}: {x} {y}"
        );
    }
}

#[test]
fn d3_15_region1_at_273_15_k_uses_an_absolute_error_scale() {
    let rt = 0.461_526 * 273.15;
    for p in [0.001_f64, 0.1, 1.0, 10.0, 100.0] {
        let b = region1(p, 273.15).expect("f64");
        let p32: f32 = Float::from_f64(p);
        let a = region1(p32, 273.15_f32).expect("f32");
        // f32 273.15 is 6e-6 K below the f64 bound; the f32 bound is rounded, so it is accepted.
        // u and s are near 0: a relative bound would fail; the scale R T and R does not.
        for (f, scale) in [("u", rt), ("h", rt), ("s", 0.461_526)] {
            let err = (a.field(f) - b.field(f)).abs();
            assert!(err <= 4.0 * f64::from(f32::EPSILON) * scale, "{p} {f}");
        }
        if p <= 1.0 {
            assert!(b.u.abs() < 1e-3 * rt && b.s.abs() < 1e-3 * 0.461_526, "{p}");
        }
    }
}

#[test]
fn d3_17_transport_at_rho_0_is_the_dilute_gas_value() {
    let mut last = (0.0, 0.0);
    for i in 0..=90 {
        let t = 273.15 + 10.0 * f64::from(i);
        let mu = viscosity(0.0_f64, t).expect("viscosity");
        let k = thermal_conductivity_background(0.0_f64, t).expect("conductivity");
        assert!(mu.is_finite() && mu > last.0, "{t}");
        assert!(k.is_finite() && k > last.1, "{t}");
        last = (mu, k);
    }
}

#[test]
fn d3_18_f32_never_gives_infinity_where_f64_is_finite() {
    let fields = ["v", "rho", "u", "h", "s", "cp", "cv", "w"];
    for name in ["region1", "region2", "region5", "state_pt"] {
        for e in -45..=2 {
            for t in [273.15_f64, 623.15, 1073.15, 2273.15] {
                let a: [f32; 2] = [Float::from_f64(10.0_f64.powi(e)), Float::from_f64(t)];
                for f in fields {
                    match call::<f32>(name, f, &a) {
                        Ok(v) => assert!(v.is_finite(), "{name}{a:?} {f} = {v}"),
                        Err(Error::NoValue { .. } | Error::OutOfRange { .. }) => {}
                        Err(err) => assert!(a[0] == 0.0, "{name}{a:?} {f}: {err:?}"),
                    }
                }
            }
        }
    }
    // A specific volume above f32::MAX: finite in f64, NoValue in f32.
    let tiny = f32::from_bits(1);
    let v64 = region2(f64::from(tiny), 1073.15).expect("f64").v;
    assert!(v64.is_finite() && v64 > f64::from(f32::MAX));
    assert!(matches!(
        region2(tiny, 1073.15_f32),
        Err(Error::NoValue { .. })
    ));
}

/// The temperature of an inverse function, or its error.
type Inverse = fn(f64, f64) -> Result<f64, Error>;

/// Checks that `f(p, y)` accepts `y` and rejects `y` moved outward by 1e-9 relative.
fn end_case(f: Inverse, p: f64, y: f64, lower: bool, what: &str) {
    let d = 1e-9 * y.abs().max(1.0);
    let out = if lower { y - d } else { y + d };
    let t = f(p, y).unwrap_or_else(|e| panic!("{what} {p} {y}: {e:?}"));
    assert!(t.is_finite(), "{what} {p} {y}");
    let r = f(p, out);
    assert!(
        matches!(r, Err(Error::OutOfRange { .. })),
        "{what} {p} {out}: {r:?}"
    );
}

#[test]
fn d3_21_inverse_functions_accept_the_ends_and_reject_beyond() {
    let ph: Inverse = |p, h| state_ph(p, h).map(|s| s.t);
    let ps: Inverse = |p, s| state_ps(p, s).map(|s| s.t);
    let r5h: Inverse = |p, h| region5_ph(p, h).map(|s| s.t);
    let r5s: Inverse = |p, s| region5_ps(p, s).map(|s| s.t);
    for p in [1.0_f64, 10.0, 50.0] {
        let lo = region1(p, 273.15).expect("r1");
        let hi = region2(p, 1073.15).expect("r2");
        end_case(ph, p, lo.h, true, "state_ph lo");
        end_case(ph, p, hi.h, false, "state_ph hi");
        end_case(ps, p, lo.s, true, "state_ps lo");
        end_case(ps, p, hi.s, false, "state_ps hi");
        let lo = region5(p, 1073.15).expect("r5");
        let hi = region5(p, 2273.15).expect("r5");
        end_case(r5h, p, lo.h, true, "region5_ph lo");
        end_case(r5h, p, hi.h, false, "region5_ph hi");
        end_case(r5s, p, lo.s, true, "region5_ps lo");
        end_case(r5s, p, hi.s, false, "region5_ps hi");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for r in [ph(1.0, bad), ps(1.0, bad), r5h(1.0, bad), r5s(1.0, bad)] {
            assert!(matches!(r, Err(Error::InvalidInput { .. })), "{r:?}");
        }
    }
}

#[test]
fn d3_22_state_ph_rejects_two_phase_and_quality_has_its_ends() {
    for p in [0.01_f64, 1.0, 10.0] {
        let (l, g) = wet_ends(p);
        let r = state_ph(p, f64::midpoint(l.h, g.h));
        assert!(
            matches!(r, Err(Error::OutOfRange { name: "h", .. })),
            "{r:?}"
        );
        let r = state_ps(p, f64::midpoint(l.s, g.s));
        assert!(
            matches!(r, Err(Error::OutOfRange { name: "s", .. })),
            "{r:?}"
        );
        assert!(quality_ph(p, l.h).expect("x0").abs() < 1e-12, "{p}");
        assert!((quality_ph(p, g.h).expect("x1") - 1.0).abs() < 1e-12, "{p}");
        assert!(quality_ps(p, l.s).expect("x0").abs() < 1e-12, "{p}");
        assert!((quality_ps(p, g.s).expect("x1") - 1.0).abs() < 1e-12, "{p}");
        for r in [
            quality_ph(p, l.h - 1.0),
            quality_ph(p, g.h + 1.0),
            quality_ps(p, l.s - 0.01),
            quality_ps(p, g.s + 0.01),
        ] {
            assert!(matches!(r, Err(Error::OutOfRange { .. })), "{p}: {r:?}");
        }
    }
    // Above the saturation pressure at 623.15 K, between region 1 and region 2: region 3.
    let p = 20.0_f64;
    let h1 = region1(p, 623.15).expect("r1").h;
    let h2 = region2(p, b23_temperature(p).expect("b23")).expect("r2").h;
    let r = state_ph(p, f64::midpoint(h1, h2));
    assert!(
        matches!(r, Err(Error::OutOfRange { name: "h", .. })),
        "{r:?}"
    );
}

/// The saturated liquid and vapor at `p` as the ends x = 0 and x = 1 of `wet_properties_px`.
fn wet_ends(p: f64) -> (State<f64>, State<f64>) {
    let end = |x: f64| {
        let [v, u, h, s] = wet_properties_px(p, x).expect("wet end");
        let mut st = saturated_liquid(saturation_temperature(p).expect("ts")).expect("l");
        (st.v, st.u, st.h, st.s) = (v, u, h, s);
        st
    };
    (end(0.0), end(1.0))
}

#[test]
fn f8_quality_is_1_at_saturated_vapor_of_the_saturation_temperature() {
    for p in [0.01_f64, 0.1, 1.0, 10.0] {
        let t = saturation_temperature(p).expect("ts");
        let (l, g) = (
            saturated_liquid(t).expect("l"),
            saturated_vapor(t).expect("g"),
        );
        let x = [
            quality_ph(p, l.h),
            quality_ph(p, g.h),
            quality_ps(p, l.s),
            quality_ps(p, g.s),
        ];
        let want = [0.0, 1.0, 0.0, 1.0];
        for (r, w) in x.into_iter().zip(want) {
            assert!(r.is_ok_and(|x| (x - w).abs() < 1e-9), "{p} {w}: {r:?}");
        }
    }
}

/// Checks that `g` rises strictly over the points `xs`.
fn rising(what: &str, xs: impl Iterator<Item = f64>, g: impl Fn(f64) -> f64) {
    let mut last = f64::NEG_INFINITY;
    for x in xs {
        let y = g(x);
        assert!(y > last, "{what} at {x}: {y} <= {last}");
        last = y;
    }
}

/// 51 points from `a` to `b`.
fn grid(a: f64, b: f64) -> impl Iterator<Item = f64> {
    (0..=50).map(move |i| a + (b - a) * f64::from(i) / 50.0)
}

#[test]
fn d4_4_h_rises_with_t_and_p_rises_with_rho() {
    for p in [10.0_f64, 50.0, 100.0] {
        rising("region1 h", grid(273.15, 623.15), |t| {
            region1(p, t).expect("r1").h
        });
    }
    for p in [0.001_f64, 0.1, 1.0] {
        rising("region2 h", grid(400.0, 1073.15), |t| {
            region2(p, t).expect("r2").h
        });
    }
    for p in [0.1_f64, 10.0, 50.0] {
        rising("region5 h", grid(1073.15, 2273.15), |t| {
            region5(p, t).expect("r5").h
        });
    }
    for t in [700.0_f64, 750.0, 850.0] {
        rising("region3 p", grid(150.0, 700.0), |r| {
            region3(r, t).expect("r3").p
        });
    }
}

#[test]
fn d4_15_quality_is_linear_in_h_and_the_mixture_is_linear() {
    for p in [0.01_f64, 1.0, 10.0] {
        let (l, g) = wet_ends(p);
        for i in 0..=8 {
            let x = f64::from(i) / 8.0;
            let h = (1.0 - x) * l.h + x * g.h;
            assert!((quality_ph(p, h).expect("x") - x).abs() < 1e-9, "{p} {x}");
            let s = (1.0 - x) * l.s + x * g.s;
            assert!((quality_ps(p, s).expect("x") - x).abs() < 1e-9, "{p} {x}");
            let [v, _, hm, sm] = wet_properties_px(p, x).expect("wet");
            let want = [(1.0 - x) * l.v + x * g.v, h, s];
            for (got, w) in [v, hm, sm].into_iter().zip(want) {
                assert!((got - w).abs() <= 1e-9 * w.abs(), "{p} {x}");
            }
        }
    }
}

#[test]
fn d4_17_transport_is_positive_and_rises_with_t_in_the_gas() {
    for i in 0..=20 {
        let rho = 50.0 * f64::from(i);
        for j in 0..=45 {
            let t = 273.15 + 20.0 * f64::from(j);
            let mu = viscosity(rho, t).expect("viscosity");
            let k = thermal_conductivity_background(rho, t).expect("conductivity");
            assert!(mu.is_finite() && mu > 0.0, "{rho} {t}");
            assert!(k.is_finite() && k > 0.0, "{rho} {t}");
        }
    }
    for rho in [0.1_f64, 1.0, 10.0] {
        rising("viscosity", grid(700.0, 1173.15), |t| {
            viscosity(rho, t).expect("mu")
        });
        rising("conductivity", grid(700.0, 1173.15), |t| {
            thermal_conductivity_background(rho, t).expect("k")
        });
    }
}

#[test]
fn d4_18_region_of_agrees_in_f32_and_f64() {
    let mut n = 0;
    for i in 0..=60 {
        let p: f32 = Float::from_f64(1e-4 * 1e6_f64.powf(f64::from(i) / 60.0));
        for j in 0..=200 {
            let t: f32 = Float::from_f64(273.15 + 2000.0 * f64::from(j) / 200.0);
            let (a, b) = (region_of(p, t), region_of(f64::from(p), f64::from(t)));
            // The only allowed difference: the rounded bounds 273.15, 1073.15, 2273.15, 50, 100.
            let at_bound = [273.15, 1073.15, 2273.15]
                .iter()
                .any(|&e| (f64::from(t) - e).abs() < 1e-3)
                || [50.0, 100.0]
                    .iter()
                    .any(|&e| (f64::from(p) - e).abs() < 1e-5);
            if !at_bound {
                assert_eq!(a, b, "{p} {t}");
                n += 1;
            }
        }
    }
    assert!(n > 10_000, "{n}");
}

#[test]
fn d4_20_limits_at_low_p_and_273_15_k() {
    for p in [0.001_f64, 0.01, 0.1] {
        let v = region1(p, 273.15).expect("r1").v;
        assert!((v - 0.001).abs() < 1e-6, "{p}: {v}");
    }
    for t in [300.0_f64, 600.0, 1000.0] {
        let h: Vec<f64> = [1e-4, 1e-6, 1e-8]
            .iter()
            .map(|&p| region2(p, t).expect("r2").h)
            .collect();
        // The departure from the ideal gas falls with p: 100 times less p, at most 1/50 of it.
        let (d0, d1) = (h[0] - h[2], h[1] - h[2]);
        assert!((d0 / h[2]).abs() < 1e-4, "{t} {h:?}");
        assert!(d1.abs() <= 0.02 * d0.abs(), "{t} {h:?}");
    }
}

const EXTRA_FUNCTIONS: [&str; 15] = [
    "region3_pt",
    "saturated_liquid_region3",
    "saturated_vapor_region3",
    "saturation_pressure_slope",
    "saturation_temperature_slope",
    "vaporization_enthalpy",
    "region5_thermal_coefficients",
    "region5_ph",
    "region5_ps",
    "state_ph",
    "state_ps",
    "thermal_coefficients_pt",
    "quality_ph",
    "quality_ps",
    "wet_properties_px",
];

fn repo_text(name: &str) -> String {
    fs::read_to_string(format!("{}/{name}", env!("CARGO_MANIFEST_DIR"))).expect(name)
}

// The text of a `## ` section of a Markdown file, without its heading line.
fn section(text: &str, heading: &str) -> String {
    let start = text
        .find(&format!("\n## {heading}\n"))
        .unwrap_or_else(|| panic!("section {heading}"));
    let body = &text[start + heading.len() + 5..];
    body.find("\n## ")
        .map_or(body, |end| &body[..end])
        .to_owned()
}

#[test]
fn f9_plan_puts_melting_sublimation_and_gibbs_helpers_out_of_scope() {
    let plan = repo_text("PLAN.md");
    for heading in [
        "Scope cuts (decisions the owner can change)",
        "Later, not in 0.1",
    ] {
        let part = section(&plan, heading).replace('\n', " ");
        for name in ["melting", "sublimation", "Gibbs-derivative helper"] {
            assert!(part.contains(name), "{heading} lacks {name}");
        }
    }
}

#[test]
fn f10_plan_has_no_stale_later_line_and_a_row_for_the_extra_functions() {
    let plan = repo_text("PLAN.md");
    for line in plan.lines() {
        let lower = line.to_lowercase();
        assert!(
            !(lower.contains("623.15") && lower.contains("later")),
            "stale line: {line}"
        );
    }
    let later = section(&plan, "Later, not in 0.1");
    for stale in ["above 623.15", "WebAssembly", "Go and Python", "bindings"] {
        assert!(!later.contains(stale), "Later still names {stale}");
    }
    let rows = section(&plan, "Rows");
    let row = rows
        .lines()
        .find(|line| line.starts_with("| EXTRA-FUNCTIONS |"))
        .expect("row for the extra functions");
    for name in EXTRA_FUNCTIONS {
        assert!(row.contains(&format!("`{name}`")), "row lacks {name}");
    }
}

#[test]
fn f12_wasm_doc_states_the_unit_of_each_input_and_output() {
    let wasm = repo_text("docs/wasm.md");
    let units = section(&wasm, "Units");
    for argument in [
        "| `p` | pressure in MPa |",
        "| `t` | temperature in K |",
        "| `rho` | density in kg/m^3 |",
        "| `h` | specific enthalpy in kJ/kg |",
        "| `s` | specific entropy in kJ/(kg K) |",
        "| `x` | vapor quality",
    ] {
        assert!(units.contains(argument), "wasm.md lacks {argument}");
    }
    // Each function of the function-number table has a result unit row.
    let numbers = section(&wasm, "Module ABI");
    let mut count = 0;
    for line in numbers.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let [_, number, name, _, result, _] = cells.as_slice() else {
            continue;
        };
        if number.parse::<u32>().is_err() {
            continue;
        }
        count += 1;
        assert!(
            result.starts_with("state") || units.contains(name),
            "no unit for {name}"
        );
    }
    assert_eq!(count, 30);
    for unit in [
        "MPa",
        "kJ/kg",
        "kJ/(kg K)",
        "m^3/kg",
        "m/s",
        "N/m",
        "Pa s",
        "W/(m K)",
    ] {
        assert!(units.contains(unit), "wasm.md lacks {unit}");
    }
}

#[test]
fn f12_plan_and_readme_name_the_extra_functions_and_what_is_not_measured() {
    let plan = repo_text("PLAN.md");
    let readme = repo_text("README.md");
    let plan_not = section(&plan, "Not measured");
    let readme_not = &readme[readme
        .find("Not measured by the report:")
        .expect("README list")..];
    for name in EXTRA_FUNCTIONS {
        let quoted = format!("`{name}`");
        assert!(
            section(
                &plan,
                "Extra functions (beyond the 15 functions of the table above)"
            )
            .contains(&quoted),
            "PLAN {name}"
        );
        assert!(plan_not.contains(&quoted), "PLAN Not measured {name}");
        assert!(
            readme.lines().any(|line| {
                line.starts_with("- `")
                    && line
                        .split_once(": returns ")
                        .is_some_and(|(names, _)| names.contains(&quoted))
            }),
            "README list {name}"
        );
        assert!(readme_not.contains(&quoted), "README not measured {name}");
    }
}

#[test]
fn f12_validation_report_names_the_extra_functions_as_not_measured() {
    let report = repo_text("docs/validation-report.json");
    let line = report
        .lines()
        .find(|line| line.starts_with("\"not_measured\": ["))
        .expect("not_measured list");
    for name in EXTRA_FUNCTIONS {
        assert!(line.contains(&format!("\"{name}\"")), "report lacks {name}");
        assert!(
            !report.contains(&format!("\"key\":\"{name}\"")),
            "{name} has a key"
        );
    }
    assert!(report.contains("\"not_measured_reason\": \""));
}

// Given the promised sample counts, every base function must have at least 20 fresh inputs.
#[test]
fn d2_base_functions_have_twenty_fresh_points() {
    for key in [
        "region1.v",
        "region2.v",
        "region3.p",
        "region5.v",
        "state_pt.v",
        "saturated_liquid.v",
        "saturated_vapor.v",
        "saturation_pressure",
        "saturation_temperature",
        "b23_pressure",
        "b23_temperature",
        "surface_tension",
        "viscosity",
        "thermal_conductivity_background",
    ] {
        assert!(
            fresh_of(key).len() >= 20,
            "{key}: fewer than 20 fresh points"
        );
    }
}

// Given coefficient rows, each of the three outputs needs its own independent oracle.
#[test]
fn d2_19_fresh_points_cover_every_coefficient() {
    for name in ["thermal_coefficients_pt", "region5_thermal_coefficients"] {
        for field in ["alpha", "kappa", "mu"] {
            let key = format!("{name}.{field}");
            assert!(
                fresh_of(&key).len() >= 10,
                "{key}: fewer than 10 fresh points"
            );
        }
    }
}

// Given the rechecked findings, when the report is read, its grade matches the open rows.
#[test]
fn open_findings_have_dispositions_and_evidence() {
    let root = env!("CARGO_MANIFEST_DIR");
    let report = fs::read_to_string(format!("{root}/docs/sverif/report.md")).unwrap();
    let followups = fs::read_to_string(format!("{root}/docs/sverif/followups.md")).unwrap();
    assert_eq!(followups.trim(), "No follow-up rows: grade A.");
    let findings: Vec<_> = report
        .lines()
        .filter(|line| line.starts_with("| F") && line.contains(" | closed |"))
        .collect();
    assert_eq!(findings.len(), 16, "one disposition per finding");
    for number in 1..=16 {
        let prefix = format!("| F{number} | closed |");
        assert_eq!(
            findings
                .iter()
                .filter(|line| line.starts_with(&prefix))
                .count(),
            1
        );
    }
    for evidence in [
        "release_verification_tables",
        "D2.2",
        "D2.4",
        "D2.6",
        "D2.8",
        "exported_state_panic_detail",
        "exported_scalar_panic_detail",
        "TestFreshPointsBitEqual",
        "TestTransportBitsAtEdges",
        "d2_base_functions_have_twenty_fresh_points",
        "d2_19_fresh_points_cover_every_coefficient",
    ] {
        assert!(report.contains(evidence), "missing evidence: {evidence}");
    }
    let grade = report.lines().last().unwrap();
    assert_eq!(
        grade,
        "SVERIF: A 2027-01-01 450dec530db8cb799701aaf2e08d4340173610dd"
    );
}

// Given the release tables, when all twelve states are evaluated, then every property
// agrees within half of its last printed digit, without an oracle-error allowance.
#[test]
fn release_verification_tables() {
    let text = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/release_tables.tsv"
    ))
    .expect("generate release tables from the registered IF97 PDF");
    let mut counts = [0; 4];
    for line in text.lines().filter(|line| !line.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 6, "{line}");
        let index = ["region1", "region2", "region3", "region5"]
            .iter()
            .position(|&name| name == f[0])
            .expect("a release region");
        let number = |i: usize| f[i].parse::<f64>().expect("release number");
        let actual = call(f[0], f[3], &[number(1), number(2)]).expect("release state");
        let (printed, half_digit) = (number(4), number(5));
        assert!(half_digit > 0.0 && half_digit.is_finite(), "{line}");
        assert!((actual - printed).abs() <= half_digit, "{line}: {actual}");
        // A one percent error must be detected by this printed-digit bound.
        assert!((actual * 1.01 - printed).abs() > half_digit, "{line}");
        counts[index] += 1;
    }
    assert_eq!(
        counts, [18; 4],
        "three states with six properties per region"
    );
}
