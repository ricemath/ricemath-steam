//! Replays `tests/data/uncertain_reference.tsv`, the 50-digit mpmath derivatives of
//! `tools/oracle/uncertain_reference.py`, against the `_propagate` functions at the relative
//! tolerance 1e-9.

use ricemath_steam::select::PropField;
use ricemath_steam::uncertain::{Propagated, UncertainError};
use ricemath_steam::{
    conductivity, dielectric, refractive, region1, region2, region2_metastable, region3, region4,
    region5, select, surface, viscosity,
};

/// A value and its gradient, or `None` when the output is unavailable.
type Row = Option<(f64, Vec<f64>)>;

fn pack<const N: usize>(r: Result<Propagated<f64, N>, UncertainError>) -> Vec<Row> {
    let r = r.unwrap();
    vec![Some((r.output.value, r.gradient.to_vec()))]
}

fn pack_all<const N: usize, const K: usize>(
    r: Result<[PropField<f64, N>; K], UncertainError>,
) -> Vec<Row> {
    r.unwrap()
        .into_iter()
        .map(|f| f.ok().map(|o| (o.output.value, o.gradient.to_vec())))
        .collect()
}

fn propagate(name: &str, x: &[f64]) -> Vec<Row> {
    let z2 = [0.0, 0.0];
    let two = [x[0], *x.get(1).unwrap_or(&0.0)];
    match name {
        "state_pt" => pack_all(select::state_pt_propagate(&two, &z2, None)),
        "state_ph" => pack_all(select::state_ph_propagate(&two, &z2, None)),
        "state_ps" => pack_all(select::state_ps_propagate(&two, &z2, None)),
        "region5_ph" => pack_all(region5::region5_ph_propagate(&two, &z2, None)),
        "region5_ps" => pack_all(region5::region5_ps_propagate(&two, &z2, None)),
        "thermal_coefficients_pt" => {
            pack_all(select::thermal_coefficients_pt_propagate(&two, &z2, None))
        }
        "saturated_liquid" => pack_all(select::saturated_liquid_propagate(&[x[0]], &[0.0])),
        "saturated_vapor" => pack_all(select::saturated_vapor_propagate(&[x[0]], &[0.0])),
        "quality_ph" => pack(select::quality_ph_propagate(&two, &z2, None)),
        "quality_ps" => pack(select::quality_ps_propagate(&two, &z2, None)),
        "wet_properties_px" => pack_all(select::wet_properties_px_propagate(&two, &z2, None)),
        "surface_tension" => pack(surface::surface_tension_propagate(&[x[0]], &[0.0], None)),
        "viscosity" => pack(viscosity::viscosity_propagate(&two, &z2, None)),
        "region1" => pack_all(region1::region1_propagate(&two, &z2, None)),
        "region2" => pack_all(region2::region2_propagate(&two, &z2, None)),
        "region2_metastable" => pack_all(region2_metastable::region2_metastable_propagate(
            &two, &z2, None,
        )),
        "saturation_pressure" => pack(region4::saturation_pressure_propagate(
            &[x[0]],
            &[0.0],
            None,
        )),
        "saturation_pressure_slope" => pack(region4::saturation_pressure_slope_propagate(
            &[x[0]],
            &[0.0],
            None,
        )),
        "saturation_temperature" => pack(region4::saturation_temperature_propagate(
            &[x[0]],
            &[0.0],
            None,
        )),
        "saturation_temperature_slope" => pack(region4::saturation_temperature_slope_propagate(
            &[x[0]],
            &[0.0],
            None,
        )),
        "vaporization_enthalpy" => pack(region4::vaporization_enthalpy_propagate(
            &[x[0]],
            &[0.0],
            None,
        )),
        "dielectric_constant" => pack(dielectric::dielectric_constant_propagate(&two, &z2, None)),
        "refractive_index" => pack(refractive::refractive_index_propagate(
            &[x[0], x[1], x[2]],
            &[0.0; 3],
            None,
        )),
        "region3" => pack_all(region3::region3_propagate(&two, &z2, None)),
        "region3_pt" => pack_all(region3::region3_pt_propagate(&two, &z2, None)),
        "saturated_liquid_region3" => pack_all(region3::saturated_liquid_region3_propagate(
            &[x[0]],
            &[0.0],
        )),
        "saturated_vapor_region3" => pack_all(region3::saturated_vapor_region3_propagate(
            &[x[0]],
            &[0.0],
        )),
        "region5" => pack_all(region5::region5_propagate(&two, &z2, None)),
        "conductivity_background" => pack(conductivity::thermal_conductivity_background_propagate(
            &two, &z2, None,
        )),
        _ => panic!("unknown function {name}"),
    }
}

/// Relative 1e-9; a derivative that is exactly 0 in the reference may carry rounding noise of the
/// cancellation `g_p + g_T T_p`, so a floor of 1e-14 of the scale of the row applies.
fn near(a: f64, b: f64, scale: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()) + 1e-14 * (1.0 + scale.abs())
}

#[test]
fn reference_derivatives_agree_with_mpmath() {
    let text = include_str!("data/uncertain_reference.tsv");
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let cells: Vec<&str> = line.split('\t').collect();
        let x: Vec<f64> = cells[1].split(',').map(|v| v.parse().unwrap()).collect();
        let k: usize = cells[2].parse().unwrap();
        let want: Vec<f64> = cells[3..].iter().map(|v| v.parse().unwrap()).collect();
        let got = propagate(cells[0], &x);
        let (value, gradient) = got[k]
            .as_ref()
            .unwrap_or_else(|| panic!("{line}: unavailable"));
        assert!(near(*value, want[0], 0.0), "{line}: value {value}");
        for (g, w) in gradient.iter().zip(&want[1..]) {
            assert!(near(*g, *w, *value), "{line}: gradient {g}, want {w}");
        }
        rows += 1;
    }
    assert!(rows > 250, "{rows} rows");
}
