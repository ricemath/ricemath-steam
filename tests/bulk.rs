//! Acceptance tests of `ricemath_steam::bulk` (row STEAM-BULK-1-ARRAY-CALLS-RS-C-PYTHON-1).

use ricemath_steam::bulk::{
    CallError, FUNCTIONS, STATUS_CODES, call_batch, call_batch_f32, find, status_code,
};
use ricemath_steam::{Error, Float, State};
mod tool_present;
use tool_present::tool_present;

type Row<T> = Result<Vec<T>, Error>;

fn state<T: Float>(r: Result<State<T>, Error>) -> Row<T> {
    r.map(|s| vec![s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w])
}
fn one<T: Float>(r: Result<T, Error>) -> Row<T> {
    r.map(|v| vec![v])
}
fn arr<T: Float, const N: usize>(r: Result<[T; N], Error>) -> Row<T> {
    r.map(|v| v.to_vec())
}

/// The plain call of a table function, written out by name (not through the table).
fn plain<T: Float>(name: &str, x: [T; 3]) -> Row<T> {
    match name {
        "b23_pressure" => one(ricemath_steam::b23_pressure(x[0])),
        "b23_temperature" => one(ricemath_steam::b23_temperature(x[0])),
        "saturation_pressure" => one(ricemath_steam::saturation_pressure(x[0])),
        "saturation_temperature" => one(ricemath_steam::saturation_temperature(x[0])),
        "saturation_pressure_slope" => {
            one(ricemath_steam::region4::saturation_pressure_slope(x[0]))
        }
        "saturation_temperature_slope" => {
            one(ricemath_steam::region4::saturation_temperature_slope(x[0]))
        }
        "vaporization_enthalpy" => one(ricemath_steam::region4::vaporization_enthalpy(x[0])),
        "surface_tension" => one(ricemath_steam::surface_tension(x[0])),
        "viscosity" => one(ricemath_steam::viscosity(x[0], x[1])),
        "thermal_conductivity_background" => {
            one(ricemath_steam::thermal_conductivity_background(x[0], x[1]))
        }
        "thermal_conductivity" => one(ricemath_steam::thermal_conductivity(x[0], x[1])),
        "thermal_conductivity_rho_t" => one(ricemath_steam::thermal_conductivity_rho_t(x[0], x[1])),
        "dielectric_constant" => one(ricemath_steam::dielectric_constant(x[0], x[1])),
        "refractive_index" => one(ricemath_steam::refractive_index(x[0], x[1], x[2])),
        "ionization_pkw" => one(ricemath_steam::ionization::ionization_pkw(x[0], x[1])),
        "ionization_pkw_pt" => one(ricemath_steam::ionization::ionization_pkw_pt(x[0], x[1])),
        "ionization_pkw_saturated_liquid" => one(
            ricemath_steam::ionization::ionization_pkw_saturated_liquid(x[0]),
        ),
        "neutral_ph" => one(ricemath_steam::ionization::neutral_ph(x[0], x[1])),
        "region5_thermal_coefficients" => arr(
            ricemath_steam::region5::region5_thermal_coefficients(x[0], x[1]),
        ),
        "thermal_coefficients_pt" => {
            arr(ricemath_steam::select::thermal_coefficients_pt(x[0], x[1]))
        }
        "quality_ph" => one(ricemath_steam::select::quality_ph(x[0], x[1])),
        "quality_ps" => one(ricemath_steam::select::quality_ps(x[0], x[1])),
        "wet_properties_px" => arr(ricemath_steam::select::wet_properties_px(x[0], x[1])),
        "region1" => state(ricemath_steam::region1(x[0], x[1])),
        "region2" => state(ricemath_steam::region2(x[0], x[1])),
        "region2_metastable" => state(ricemath_steam::region2_metastable(x[0], x[1])),
        "region3" => state(ricemath_steam::region3(x[0], x[1])),
        "region3_pt" => state(ricemath_steam::region3::region3_pt(x[0], x[1])),
        "region5" => state(ricemath_steam::region5(x[0], x[1])),
        "region5_ph" => state(ricemath_steam::region5::region5_ph(x[0], x[1])),
        "region5_ps" => state(ricemath_steam::region5::region5_ps(x[0], x[1])),
        "saturated_liquid_region3" => {
            state(ricemath_steam::region3::saturated_liquid_region3(x[0]))
        }
        "saturated_vapor_region3" => state(ricemath_steam::region3::saturated_vapor_region3(x[0])),
        "state_pt" => state(ricemath_steam::state_pt(x[0], x[1])),
        "saturated_liquid" => state(ricemath_steam::saturated_liquid(x[0])),
        "saturated_vapor" => state(ricemath_steam::saturated_vapor(x[0])),
        "state_ph" => state(ricemath_steam::select::state_ph(x[0], x[1])),
        "state_ps" => state(ricemath_steam::select::state_ps(x[0], x[1])),
        "state_px" => state(ricemath_steam::state_pairs::state_px(x[0], x[1])),
        "state_tx" => state(ricemath_steam::state_pairs::state_tx(x[0], x[1])),
        "state_ts" => state(ricemath_steam::state_pairs::state_ts(x[0], x[1])),
        "state_tv" => state(ricemath_steam::state_pairs::state_tv(x[0], x[1])),
        "state_trho" => state(ricemath_steam::state_pairs::state_trho(x[0], x[1])),
        "state_pv" => state(ricemath_steam::state_pairs::state_pv(x[0], x[1])),
        "state_hs" => state(ricemath_steam::state_pairs::state_hs(x[0], x[1])),
        other => panic!("no plain call for {other}"),
    }
}

/// Reference rows: a grid of values per input name; some rows are outside the ranges.
fn column(name: &str) -> Vec<f64> {
    match name {
        "p" => vec![0.1, 1.0, 3.0, 25.0, 0.0005, 80.0, 10.0, 0.5],
        "t" => vec![300.0, 450.0, 500.0, 650.0, 1200.0, 373.15, 620.0, 280.0],
        "rho" => vec![1.0, 998.0, 0.5, 322.0, 600.0, 10.0, 0.0, 1100.0],
        "v" => vec![0.001, 0.5, 1.0, 0.01, 0.1, 3.0, 0.002, 0.0003],
        "u" | "h" => vec![100.0, 500.0, 1500.0, 2600.0, 2800.0, 3400.0, 300.0, 4000.0],
        "s" => vec![0.5, 1.5, 3.0, 6.0, 7.0, 8.5, 5.0, 2.0],
        "x" => vec![0.0, 0.3, 0.5, 1.0, 0.9, 0.1, 0.7, 0.2],
        "wavelength" => vec![0.589, 0.5, 0.7, 0.4, 0.6, 0.55, 0.65, 0.45],
        other => panic!("no column for {other}"),
    }
}

fn bits_eq<T: Float>(a: T, b: T) -> bool {
    (a.to_f64().is_nan() && b.to_f64().is_nan()) || a.to_f64().to_bits() == b.to_f64().to_bits()
}

#[test]
fn every_function_has_the_bits_of_the_plain_call_in_f64() {
    // Given every function of the table, when it runs through call_batch, then bits are equal.
    let mut total = 0;
    let mut bare = Vec::new();
    for f in FUNCTIONS {
        let cols: Vec<Vec<f64>> = f.inputs.iter().map(|n| column(n)).collect();
        let n = cols[0].len();
        let ins: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut outs = vec![vec![0.0_f64; n]; f.outputs.len()];
        let mut status = vec![-1; n];
        let mut views: Vec<&mut [f64]> = outs.iter_mut().map(Vec::as_mut_slice).collect();
        call_batch(f.id, &ins, &mut views, &mut status).unwrap();
        let mut good = 0;
        for r in 0..n {
            let mut x = [f64::NAN; 3];
            for k in 0..cols.len() {
                x[k] = cols[k][r];
            }
            match plain(f.name, x) {
                Ok(v) => {
                    good += 1;
                    assert_eq!(status[r], 0, "{} row {r}", f.name);
                    assert_eq!(v.len(), f.outputs.len(), "{}", f.name);
                    for k in 0..v.len() {
                        assert!(bits_eq(v[k], outs[k][r]), "{} row {r} out {k}", f.name);
                    }
                }
                Err(e) => {
                    assert_eq!(status[r], status_code(&e), "{} row {r}", f.name);
                    assert_ne!(status[r], 0);
                    assert!(outs.iter().all(|o| o[r].is_nan()), "{} row {r}", f.name);
                }
            }
        }
        total += good;
        if good == 0 {
            bare.push(f.name);
        }
    }
    assert!(
        total > 100 && bare.len() < 8,
        "{total} good rows; none for {bare:?}"
    );
}

#[test]
fn every_function_has_the_bits_of_the_plain_call_in_f32() {
    // Given every function, when it runs through call_batch_f32, then bits equal the f32 call.
    for f in FUNCTIONS {
        let cols: Vec<Vec<f32>> = f
            .inputs
            .iter()
            .map(|n| {
                column(n)
                    .into_iter()
                    .map(<f32 as Float>::from_f64)
                    .collect()
            })
            .collect();
        let n = cols[0].len();
        let ins: Vec<&[f32]> = cols.iter().map(Vec::as_slice).collect();
        let mut outs = vec![vec![0.0_f32; n]; f.outputs.len()];
        let mut status = vec![-1; n];
        let mut views: Vec<&mut [f32]> = outs.iter_mut().map(Vec::as_mut_slice).collect();
        call_batch_f32(f.id, &ins, &mut views, &mut status).unwrap();
        for r in 0..n {
            let mut x = [f32::NAN; 3];
            for k in 0..cols.len() {
                x[k] = cols[k][r];
            }
            match plain(f.name, x) {
                Ok(v) => {
                    assert_eq!(status[r], 0, "{} row {r}", f.name);
                    for k in 0..v.len() {
                        assert!(bits_eq(v[k], outs[k][r]), "{} row {r} out {k}", f.name);
                    }
                }
                Err(e) => assert_eq!(status[r], status_code(&e), "{} row {r}", f.name),
            }
        }
    }
}

#[test]
fn ids_are_the_indexes_and_names_are_unique() {
    for (i, f) in FUNCTIONS.iter().enumerate() {
        assert_eq!(usize::from(f.id), i);
        assert_eq!(find(f.name).unwrap().id, f.id);
        assert!(!f.inputs.is_empty() && f.inputs.len() <= 3);
        assert!(!f.outputs.is_empty() && f.outputs.len() <= 10);
    }
}

#[test]
fn a_bad_row_gives_nan_and_a_code_and_the_others_keep_their_bits() {
    // Given a column with one bad row, then that row is NaN with status != 0.
    let id = find("saturation_pressure").unwrap().id;
    let t = [300.0, f64::NAN, 400.0, 1.0e9, 500.0];
    let mut p = [0.0; 5];
    let mut s = [9; 5];
    call_batch(id, &[&t], &mut [&mut p], &mut s).unwrap();
    assert_eq!(s, [0, 1, 0, 2, 0]);
    assert!(p[1].is_nan() && p[3].is_nan());
    for i in [0, 2, 4] {
        let plain = ricemath_steam::saturation_pressure(t[i]).unwrap();
        assert_eq!(p[i].to_bits(), plain.to_bits());
    }
}

#[test]
fn an_input_of_length_one_is_used_for_every_row() {
    // Given one input of length 1 and one of length n, then the single value is used.
    let id = find("viscosity").unwrap().id;
    let rho = [998.0];
    let t = [300.0, 350.0, 400.0];
    let mut mu = [0.0; 3];
    let mut s = [9; 3];
    call_batch(id, &[&rho, &t], &mut [&mut mu], &mut s).unwrap();
    for i in 0..3 {
        let plain = ricemath_steam::viscosity(998.0_f64, t[i]).unwrap();
        assert_eq!(mu[i].to_bits(), plain.to_bits());
    }
}

#[test]
fn a_call_error_writes_nothing() {
    // Given an unknown id or other lengths, then an error returns and no value or status is written.
    let t = [300.0, 400.0];
    let mut p = [7.0; 2];
    let mut s = [7; 2];
    assert_eq!(
        call_batch(9999, &[&t], &mut [&mut p], &mut s),
        Err(CallError::UnknownFunction(9999))
    );
    let id = find("saturation_pressure").unwrap().id;
    let t3 = [300.0, 400.0, 500.0];
    assert!(matches!(
        call_batch(id, &[&t3], &mut [&mut p], &mut s),
        Err(CallError::LengthMismatch { .. })
    ));
    let mut short = [7.0; 1];
    assert!(matches!(
        call_batch(id, &[&t], &mut [&mut short], &mut s),
        Err(CallError::LengthMismatch { .. })
    ));
    assert!(matches!(
        call_batch(id, &[&t, &t], &mut [&mut p], &mut s),
        Err(CallError::InputCount { .. })
    ));
    assert!(matches!(
        call_batch(id, &[&t], &mut [&mut p, &mut short], &mut s),
        Err(CallError::OutputCount { .. })
    ));
    assert_eq!((p, s), ([7.0; 2], [7; 2]));
    assert_eq!(short, [7.0]);
}

#[test]
fn each_kind_of_row_error_has_its_documented_code() {
    // Given each kind of error, then the status is its code from STATUS_CODES.
    let invalid = ricemath_steam::saturation_pressure(-1.0_f64).unwrap_err();
    let range = ricemath_steam::saturation_pressure(1.0e6_f64).unwrap_err();
    let none = Error::NoValue { reason: "x" };
    assert_eq!(status_code(&invalid), 1);
    assert_eq!(status_code(&range), 2);
    assert_eq!(status_code(&none), 3);
    let codes: Vec<i32> = STATUS_CODES.iter().map(|c| c.0).collect();
    assert_eq!(codes, [0, 1, 2, 3]);
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/bulk.rs")).unwrap();
    for (code, name, _) in STATUS_CODES {
        assert!(
            doc.contains(&format!("//! | {code} | `{name}` |")),
            "{name}"
        );
    }
}

#[test]
fn rustdoc_of_the_bulk_calls_has_references() {
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/bulk.rs")).unwrap();
    assert!(doc.matches("/// # References").count() >= 2);
    assert!(doc.contains("//! # References"));
}

fn run_check(root: &std::path::Path) -> (bool, String) {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/check_bulk.py");
    let out = std::process::Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// A scratch tree: a bulk table with `listed`, a source with `pub_fns`, one spec, a gap list.
fn scratch(
    case: &str,
    listed: &str,
    pub_fns: &str,
    spec_cited: bool,
    gaps: &str,
) -> std::path::PathBuf {
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("bulk")
        .join(case);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("spec")).unwrap();
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("src/bulk.rs"), listed).unwrap();
    std::fs::write(root.join("src/m.rs"), pub_fns).unwrap();
    let cit = if spec_cited {
        "citations:\n  - source: \"S\"\n"
    } else {
        ""
    };
    std::fs::write(
        root.join("spec/m.yaml"),
        format!("functions: [alpha]\n{cit}"),
    )
    .unwrap();
    std::fs::write(root.join("docs/missing-citations.txt"), gaps).unwrap();
    root
}

const ALPHA: &str = "pub fn alpha<T: Float>(t: T) -> Result<T, Error> {\n}\n";
const BETA: &str = "pub fn beta<T: Float>(p: T, t: T) -> Result<State<T>, Error> {\n}\n";

#[test]
fn the_gate_check_passes_on_the_repository() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (ok, text) = run_check(std::path::Path::new(env!("CARGO_MANIFEST_DIR")));
    assert!(ok, "{text}");
}

#[test]
fn the_gate_names_a_fitting_function_that_is_not_in_the_table() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a public function that fits and is not in the table, then the check names it.
    let src = format!("{ALPHA}{BETA}");
    let root = scratch("fit", "name: \"alpha\"\n", &src, true, "");
    let (ok, text) = run_check(&root);
    assert!(!ok);
    assert!(text.contains("beta: fits the bulk table"), "{text}");
    // A function with another argument type does not fit.
    let other = "pub fn gamma<T: Float>(m: Measured<T>) -> Result<T, Error> {\n}\n";
    let root = scratch(
        "nofit",
        "name: \"alpha\"\n",
        &format!("{ALPHA}{other}"),
        true,
        "",
    );
    assert!(run_check(&root).0);
}

#[test]
fn the_gate_names_a_table_function_without_citation_or_listed_gap() {
    if !tool_present("python3", "--version") {
        return;
    }
    // Given a table function with no citation and not on the list, then the check names it.
    let root = scratch("cite", "name: \"alpha\"\n", ALPHA, false, "");
    let (ok, text) = run_check(&root);
    assert!(!ok);
    assert!(
        text.contains("alpha: in the bulk table, no citation"),
        "{text}"
    );
    // Listed as a gap, it passes.
    let root = scratch("gap", "name: \"alpha\"\n", ALPHA, false, "# gaps\nalpha\n");
    assert!(run_check(&root).0);
    // A cited function on the list is a stale entry.
    let root = scratch("stale", "name: \"alpha\"\n", ALPHA, true, "alpha\n");
    assert!(!run_check(&root).0);
}
