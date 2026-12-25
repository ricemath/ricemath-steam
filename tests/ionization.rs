//! IAPWS R11-24 (ionization constant of `H2O`): reference values from `tools/oracle/gen_ionization.py`.
use ricemath_steam::ionization::{
    ionization_pkw, ionization_pkw_pt, ionization_pkw_saturated_liquid, neutral_ph,
};

const REFERENCE: &str = include_str!("data/ionization_reference.tsv");

fn rows(kind: &str) -> Vec<(f64, f64, f64)> {
    REFERENCE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f[0] == kind).then(|| {
                (
                    f[1].parse().unwrap(),
                    f[2].parse().unwrap(),
                    f[3].parse().unwrap(),
                )
            })
        })
        .collect()
}

#[test]
fn table2_check_values_to_printed_digits() {
    let checks = rows("check");
    assert_eq!(checks.len(), 6);
    for (t, rho_gcm3, printed) in checks {
        let v: f64 = ionization_pkw(t, rho_gcm3 * 1000.0).unwrap();
        // The release prints 6 to 8 decimals; the last printed digit is the tolerance.
        let digits = format!("{printed}").split('.').nth(1).map_or(0, str::len);
        let digits = i32::try_from(digits).unwrap();
        let tol = 0.5 * 10f64.powi(-digits);
        assert!(
            (v - printed).abs() <= tol,
            "T={t} rho={rho_gcm3}: {v} vs {printed}"
        );
    }
}

#[test]
fn grid_points_agree_to_1e12_relative() {
    let grid = rows("grid");
    assert_eq!(grid.len(), 200);
    for (t, rho, expect) in grid {
        let v: f64 = ionization_pkw(t, rho * 1000.0).unwrap();
        assert!(
            (v - expect).abs() <= 1e-12 * expect.abs(),
            "T={t} rho={rho}: {v} vs {expect}"
        );
    }
}

#[test]
fn invalid_inputs_give_errors() {
    assert!(ionization_pkw(273.0_f64, 1000.0).is_err());
    assert!(ionization_pkw(1274.0_f64, 1000.0).is_err());
    assert!(ionization_pkw(f64::NAN, 1000.0).is_err());
    assert!(ionization_pkw(300.0_f64, -1.0).is_err());
    assert!(ionization_pkw(300.0_f64, 1691.0).is_err());
    assert!(ionization_pkw_pt(0.0_f64, 300.0).is_err());
    assert!(ionization_pkw_pt(1001.0_f64, 300.0).is_err());
    assert!(ionization_pkw_pt(1.0_f64, 1274.0).is_err());
    assert!(ionization_pkw_saturated_liquid(700.0_f64).is_err());
    assert!(neutral_ph(0.0_f64, 300.0).is_err());
}

#[test]
fn pt_and_saturated_liquid_agree_with_density_form() {
    let s = ricemath_steam::state_pt(1.0_f64, 350.0).unwrap();
    let a = ionization_pkw_pt(1.0_f64, 350.0).unwrap();
    let b = ionization_pkw(350.0_f64, s.rho).unwrap();
    assert_eq!(a.to_bits(), b.to_bits());
    let l = ricemath_steam::saturated_liquid(300.0_f64).unwrap();
    let c = ionization_pkw_saturated_liquid(300.0_f64).unwrap();
    assert_eq!(
        c.to_bits(),
        ionization_pkw(300.0_f64, l.rho).unwrap().to_bits()
    );
}

#[test]
fn neutral_ph_is_half_pkw() {
    let p = ionization_pkw_pt(10.0_f64, 400.0).unwrap();
    let h = neutral_ph(10.0_f64, 400.0).unwrap();
    assert!((h - p / 2.0).abs() < 1e-15);
}
