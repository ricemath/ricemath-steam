//! Checks of the measured `_u` and `_f32_u` exports (feature `steam_measured_calls`): signatures,
//! agreement with the propagation exports, warnings, atomic failure, threads and the header.

#[cfg(test)]
mod tests {
    use ricemath_steam::Float;
    use ricemath_steam_capi as c;
    use ricemath_steam_capi::{
        RmMeasured as M, RmMeasuredF32 as M32, RmMeasuredOut as O, RmMeasuredOutF32 as O32,
        RmSteamErrorDetail as D,
    };
    use std::fs;
    use std::path::{Path, PathBuf};

    type F = unsafe extern "C" fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut D,
    ) -> i32;

    struct Case {
        name: &'static str,
        m: usize,
        x: &'static [(f64, f64)],
        p64: F,
        p32: F,
        u64: fn(&[M], *mut O, *mut D) -> i32,
        u32: fn(&[M32], *mut O32, *mut D) -> i32,
    }

    macro_rules! case {
        ($name:literal, $m:literal, $x:expr, $p:ident, $p32:ident, $u:ident, $u32:ident,
         [$($i:literal),+]) => {
            Case {
                name: $name,
                m: $m,
                x: &$x,
                p64: c::$p,
                p32: c::$p32,
                u64: |x, o, d| {
                    // SAFETY: the test passes a valid result array and detail.
                    unsafe { c::$u($(x[$i]),+, o.cast(), d) }
                },
                u32: |x, o, d| {
                    // SAFETY: the test passes a valid result array and detail.
                    unsafe { c::$u32($(x[$i]),+, o.cast(), d) }
                },
            }
        };
    }

    fn cases() -> Vec<Case> {
        let mut all = cases_1();
        all.extend(cases_2());
        all.extend(cases_3());
        all.extend(cases_4());
        all.extend(cases_5());
        all
    }

    fn cases_1() -> Vec<Case> {
        vec![
            case!(
                "region1",
                10,
                [(3.0, 0.01), (300.0, 0.5)],
                rm_steam_region1_propagate,
                rm_steam_region1_propagate_f32,
                rm_steam_region1_u,
                rm_steam_region1_f32_u,
                [0, 1]
            ),
            case!(
                "region2",
                10,
                [(1.0, 0.01), (500.0, 0.5)],
                rm_steam_region2_propagate,
                rm_steam_region2_propagate_f32,
                rm_steam_region2_u,
                rm_steam_region2_f32_u,
                [0, 1]
            ),
            case!(
                "region3",
                10,
                [(500.0, 1.0), (650.0, 0.5)],
                rm_steam_region3_propagate,
                rm_steam_region3_propagate_f32,
                rm_steam_region3_u,
                rm_steam_region3_f32_u,
                [0, 1]
            ),
            case!(
                "region5",
                10,
                [(1.0, 0.01), (1500.0, 1.0)],
                rm_steam_region5_propagate,
                rm_steam_region5_propagate_f32,
                rm_steam_region5_u,
                rm_steam_region5_f32_u,
                [0, 1]
            ),
            case!(
                "state_pt",
                10,
                [(10.0, 0.01), (500.0, 0.5)],
                rm_steam_state_pt_propagate,
                rm_steam_state_pt_propagate_f32,
                rm_steam_state_pt_u,
                rm_steam_state_pt_f32_u,
                [0, 1]
            ),
            case!(
                "saturated_liquid",
                10,
                [(400.0, 0.1)],
                rm_steam_saturated_liquid_propagate,
                rm_steam_saturated_liquid_propagate_f32,
                rm_steam_saturated_liquid_u,
                rm_steam_saturated_liquid_f32_u,
                [0]
            ),
            case!(
                "saturated_vapor",
                10,
                [(400.0, 0.1)],
                rm_steam_saturated_vapor_propagate,
                rm_steam_saturated_vapor_propagate_f32,
                rm_steam_saturated_vapor_u,
                rm_steam_saturated_vapor_f32_u,
                [0]
            ),
        ]
    }

    fn cases_2() -> Vec<Case> {
        vec![
            case!(
                "saturation_pressure",
                1,
                [(400.0, 0.1)],
                rm_steam_saturation_pressure_propagate,
                rm_steam_saturation_pressure_propagate_f32,
                rm_steam_saturation_pressure_u,
                rm_steam_saturation_pressure_f32_u,
                [0]
            ),
            case!(
                "saturation_temperature",
                1,
                [(1.0, 0.01)],
                rm_steam_saturation_temperature_propagate,
                rm_steam_saturation_temperature_propagate_f32,
                rm_steam_saturation_temperature_u,
                rm_steam_saturation_temperature_f32_u,
                [0]
            ),
            case!(
                "b23_pressure",
                1,
                [(640.0, 0.1)],
                rm_steam_b23_pressure_propagate,
                rm_steam_b23_pressure_propagate_f32,
                rm_steam_b23_pressure_u,
                rm_steam_b23_pressure_f32_u,
                [0]
            ),
            case!(
                "b23_temperature",
                1,
                [(20.0, 0.01)],
                rm_steam_b23_temperature_propagate,
                rm_steam_b23_temperature_propagate_f32,
                rm_steam_b23_temperature_u,
                rm_steam_b23_temperature_f32_u,
                [0]
            ),
            case!(
                "surface_tension",
                1,
                [(400.0, 0.1)],
                rm_steam_surface_tension_propagate,
                rm_steam_surface_tension_propagate_f32,
                rm_steam_surface_tension_u,
                rm_steam_surface_tension_f32_u,
                [0]
            ),
            case!(
                "viscosity",
                1,
                [(800.0, 1.0), (400.0, 0.5)],
                rm_steam_viscosity_propagate,
                rm_steam_viscosity_propagate_f32,
                rm_steam_viscosity_u,
                rm_steam_viscosity_f32_u,
                [0, 1]
            ),
            case!(
                "conductivity_background",
                1,
                [(500.0, 1.0), (700.0, 0.5)],
                rm_steam_thermal_conductivity_background_propagate,
                rm_steam_thermal_conductivity_background_propagate_f32,
                rm_steam_thermal_conductivity_background_u,
                rm_steam_thermal_conductivity_background_f32_u,
                [0, 1]
            ),
        ]
    }

    fn cases_3() -> Vec<Case> {
        vec![
            case!(
                "conductivity",
                1,
                [(10.0, 0.01), (500.0, 0.5)],
                rm_steam_thermal_conductivity_propagate,
                rm_steam_thermal_conductivity_propagate_f32,
                rm_steam_thermal_conductivity_u,
                rm_steam_thermal_conductivity_f32_u,
                [0, 1]
            ),
            case!(
                "conductivity_rho_t",
                1,
                [(500.0, 1.0), (700.0, 0.5)],
                rm_steam_thermal_conductivity_rho_t_propagate,
                rm_steam_thermal_conductivity_rho_t_propagate_f32,
                rm_steam_thermal_conductivity_rho_t_u,
                rm_steam_thermal_conductivity_rho_t_f32_u,
                [0, 1]
            ),
            case!(
                "region2_metastable",
                10,
                [(1.0, 0.001), (440.0, 0.1)],
                rm_steam_region2_metastable_propagate,
                rm_steam_region2_metastable_propagate_f32,
                rm_steam_region2_metastable_u,
                rm_steam_region2_metastable_f32_u,
                [0, 1]
            ),
            case!(
                "dielectric_constant",
                1,
                [(300.0, 0.1), (1000.0, 1.0)],
                rm_steam_dielectric_constant_propagate,
                rm_steam_dielectric_constant_propagate_f32,
                rm_steam_dielectric_constant_u,
                rm_steam_dielectric_constant_f32_u,
                [0, 1]
            ),
            case!(
                "refractive_index",
                1,
                [(300.0, 0.1), (1000.0, 1.0), (0.589, 0.001)],
                rm_steam_refractive_index_propagate,
                rm_steam_refractive_index_propagate_f32,
                rm_steam_refractive_index_u,
                rm_steam_refractive_index_f32_u,
                [0, 1, 2]
            ),
            case!(
                "saturation_pressure_slope",
                1,
                [(400.0, 0.1)],
                rm_steam_saturation_pressure_slope_propagate,
                rm_steam_saturation_pressure_slope_propagate_f32,
                rm_steam_saturation_pressure_slope_u,
                rm_steam_saturation_pressure_slope_f32_u,
                [0]
            ),
            case!(
                "saturation_temperature_slope",
                1,
                [(1.0, 0.01)],
                rm_steam_saturation_temperature_slope_propagate,
                rm_steam_saturation_temperature_slope_propagate_f32,
                rm_steam_saturation_temperature_slope_u,
                rm_steam_saturation_temperature_slope_f32_u,
                [0]
            ),
        ]
    }

    fn cases_4() -> Vec<Case> {
        vec![
            case!(
                "vaporization_enthalpy",
                1,
                [(400.0, 0.1)],
                rm_steam_vaporization_enthalpy_propagate,
                rm_steam_vaporization_enthalpy_propagate_f32,
                rm_steam_vaporization_enthalpy_u,
                rm_steam_vaporization_enthalpy_f32_u,
                [0]
            ),
            case!(
                "region3_pt",
                10,
                [(25.0, 0.01), (650.0, 0.5)],
                rm_steam_region3_pt_propagate,
                rm_steam_region3_pt_propagate_f32,
                rm_steam_region3_pt_u,
                rm_steam_region3_pt_f32_u,
                [0, 1]
            ),
            case!(
                "saturated_liquid_region3",
                10,
                [(640.0, 0.1)],
                rm_steam_saturated_liquid_region3_propagate,
                rm_steam_saturated_liquid_region3_propagate_f32,
                rm_steam_saturated_liquid_region3_u,
                rm_steam_saturated_liquid_region3_f32_u,
                [0]
            ),
            case!(
                "saturated_vapor_region3",
                10,
                [(640.0, 0.1)],
                rm_steam_saturated_vapor_region3_propagate,
                rm_steam_saturated_vapor_region3_propagate_f32,
                rm_steam_saturated_vapor_region3_u,
                rm_steam_saturated_vapor_region3_f32_u,
                [0]
            ),
            case!(
                "region5_thermal_coefficients",
                3,
                [(1.0, 0.01), (1500.0, 1.0)],
                rm_steam_region5_thermal_coefficients_propagate,
                rm_steam_region5_thermal_coefficients_propagate_f32,
                rm_steam_region5_thermal_coefficients_u,
                rm_steam_region5_thermal_coefficients_f32_u,
                [0, 1]
            ),
            case!(
                "region5_ph",
                10,
                [(1.0, 0.01), (5300.0, 1.0)],
                rm_steam_region5_ph_propagate,
                rm_steam_region5_ph_propagate_f32,
                rm_steam_region5_ph_u,
                rm_steam_region5_ph_f32_u,
                [0, 1]
            ),
            case!(
                "region5_ps",
                10,
                [(1.0, 0.01), (9.0, 0.01)],
                rm_steam_region5_ps_propagate,
                rm_steam_region5_ps_propagate_f32,
                rm_steam_region5_ps_u,
                rm_steam_region5_ps_f32_u,
                [0, 1]
            ),
        ]
    }

    fn cases_5() -> Vec<Case> {
        vec![
            case!(
                "state_ph",
                10,
                [(3.0, 0.01), (500.0, 1.0)],
                rm_steam_state_ph_propagate,
                rm_steam_state_ph_propagate_f32,
                rm_steam_state_ph_u,
                rm_steam_state_ph_f32_u,
                [0, 1]
            ),
            case!(
                "state_ps",
                10,
                [(3.0, 0.01), (1.5, 0.01)],
                rm_steam_state_ps_propagate,
                rm_steam_state_ps_propagate_f32,
                rm_steam_state_ps_u,
                rm_steam_state_ps_f32_u,
                [0, 1]
            ),
            case!(
                "thermal_coefficients_pt",
                3,
                [(10.0, 0.01), (500.0, 0.5)],
                rm_steam_thermal_coefficients_pt_propagate,
                rm_steam_thermal_coefficients_pt_propagate_f32,
                rm_steam_thermal_coefficients_pt_u,
                rm_steam_thermal_coefficients_pt_f32_u,
                [0, 1]
            ),
            case!(
                "quality_ph",
                1,
                [(1.0, 0.01), (1500.0, 1.0)],
                rm_steam_quality_ph_propagate,
                rm_steam_quality_ph_propagate_f32,
                rm_steam_quality_ph_u,
                rm_steam_quality_ph_f32_u,
                [0, 1]
            ),
            case!(
                "quality_ps",
                1,
                [(1.0, 0.01), (4.0, 0.01)],
                rm_steam_quality_ps_propagate,
                rm_steam_quality_ps_propagate_f32,
                rm_steam_quality_ps_u,
                rm_steam_quality_ps_f32_u,
                [0, 1]
            ),
            case!(
                "wet_properties_px",
                4,
                [(1.0, 0.01), (0.5, 0.01)],
                rm_steam_wet_properties_px_propagate,
                rm_steam_wet_properties_px_propagate_f32,
                rm_steam_wet_properties_px_u,
                rm_steam_wet_properties_px_f32_u,
                [0, 1]
            ),
        ]
    }

    fn empty() -> D {
        D {
            code: 0,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        }
    }

    fn field(d: &D) -> String {
        let bytes: Vec<u8> = d
            .field
            .iter()
            .take_while(|b| **b != 0)
            .map(|b| b.to_ne_bytes()[0])
            .collect();
        String::from_utf8(bytes).expect("ascii")
    }

    fn sentinel() -> O {
        O {
            value: 1234.5,
            std_dev: 1234.5,
            note: 77,
        }
    }

    fn sentinel32() -> O32 {
        O32 {
            value: 1234.5,
            std_dev: 1234.5,
            note: 77,
        }
    }

    fn inputs64(x: &[(f64, f64)]) -> Vec<M> {
        x.iter()
            .map(|p| M {
                value: p.0,
                std_dev: p.1,
            })
            .collect()
    }

    fn inputs32(x: &[(f64, f64)]) -> Vec<M32> {
        x.iter()
            .map(|p| M32 {
                value: <f32 as Float>::from_f64(p.0),
                std_dev: <f32 as Float>::from_f64(p.1),
            })
            .collect()
    }

    /// Calls the propagation export with identity correlation.
    fn prop(f: F, m: usize, v: &[f64], s: &[f64]) -> (i32, Vec<f64>, Vec<f64>, Vec<i32>) {
        let mut value = vec![0.0; m];
        let mut std = vec![0.0; m];
        let mut note = vec![0; m];
        let mut d = empty();
        // SAFETY: the buffers have the extents of the export; the correlation and gradient are null.
        let code = unsafe {
            f(
                v.as_ptr(),
                s.as_ptr(),
                core::ptr::null(),
                value.as_mut_ptr(),
                std.as_mut_ptr(),
                note.as_mut_ptr(),
                core::ptr::null_mut(),
                &raw mut d,
            )
        };
        (code, value, std, note)
    }

    fn run64(k: &Case, x: &[M]) -> (i32, Vec<O>, D) {
        let mut out = vec![sentinel(); k.m];
        let mut d = empty();
        let code = (k.u64)(x, out.as_mut_ptr(), &raw mut d);
        (code, out, d)
    }

    fn run32(k: &Case, x: &[M32]) -> (i32, Vec<O32>, D) {
        let mut out = vec![sentinel32(); k.m];
        let mut d = empty();
        let code = (k.u32)(x, out.as_mut_ptr(), &raw mut d);
        (code, out, d)
    }

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn same64(a: &[O], b: &[O]) -> bool {
        a.iter().zip(b).all(|(x, y)| {
            x.value.to_bits() == y.value.to_bits()
                && x.std_dev.to_bits() == y.std_dev.to_bits()
                && x.note == y.note
        })
    }

    #[test]
    fn cover_all_scoped_measured_signatures() {
        // Given the scoped C functions, when the measured exports run, then both precisions give
        // the propagation value, standard deviation and note of the same inputs.
        let all = cases();
        assert_eq!(all.len(), 34);
        for k in &all {
            let v: Vec<f64> = k.x.iter().map(|p| p.0).collect();
            let s: Vec<f64> = k.x.iter().map(|p| p.1).collect();
            let (code, out, _) = run64(k, &inputs64(k.x));
            let (pc, pv, ps, pn) = prop(k.p64, k.m, &v, &s);
            assert_eq!((code, pc), (0, 0), "{}", k.name);
            for (j, o) in out.iter().enumerate() {
                assert_eq!(o.value.to_bits(), pv[j].to_bits(), "{} value {j}", k.name);
                assert_eq!(o.std_dev.to_bits(), ps[j].to_bits(), "{} std {j}", k.name);
                assert_eq!(o.note, pn[j], "{} note {j}", k.name);
            }
            let x32 = inputs32(k.x);
            let (code, out, _) = run32(k, &x32);
            let v32: Vec<f64> = x32.iter().map(|p| f64::from(p.value)).collect();
            let s32: Vec<f64> = x32.iter().map(|p| f64::from(p.std_dev)).collect();
            let (pc, pv, ps, pn) = prop(k.p32, k.m, &v32, &s32);
            assert_eq!((code, pc), (0, 0), "{} f32", k.name);
            for (j, o) in out.iter().enumerate() {
                assert_eq!(
                    f64::from(o.value).to_bits(),
                    pv[j].to_bits(),
                    "{} f32 value",
                    k.name
                );
                assert_eq!(
                    f64::from(o.std_dev).to_bits(),
                    ps[j].to_bits(),
                    "{} f32 std",
                    k.name
                );
                assert_eq!(o.note, pn[j], "{} f32 note", k.name);
            }
        }
    }

    #[test]
    fn replay_both_uncertainty_forms() {
        // Given the reference table, when measured calls use zero deviations, then nominal values
        // agree with the table and every standard deviation is zero.
        let all = cases();
        let text =
            fs::read_to_string(root().join("tests/data/uncertain_reference.tsv")).expect("tsv");
        let mut rows = 0;
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let cells: Vec<&str> = line.split('\t').collect();
            let Some(k) = all.iter().find(|k| k.name == cells[0]) else {
                continue;
            };
            let x: Vec<f64> = cells[1]
                .split(',')
                .map(|v| v.parse().expect("num"))
                .collect();
            let j: usize = cells[2].parse().expect("index");
            let want: f64 = cells[3].parse().expect("num");
            let ins: Vec<M> = x
                .iter()
                .map(|v| M {
                    value: *v,
                    std_dev: 0.0,
                })
                .collect();
            let (code, out, _) = run64(k, &ins);
            assert_eq!(code, 0, "{line}");
            assert!(
                (out[j].value - want).abs() <= 1e-9 * want.abs().max(out[j].value.abs()) + 1e-14,
                "{line}: {}",
                out[j].value
            );
            assert!(out.iter().all(|o| o.std_dev == 0.0), "{line}");
            rows += 1;
        }
        assert!(rows > 200, "{rows}");
    }

    #[test]
    fn return_measured_warnings_and_partial_results() {
        // Given a temperature within two deviations of the lower limit, then status 0 and a
        // near_limit note for that input, in both precisions.
        let all = cases();
        let k = all.iter().find(|k| k.name == "region1").expect("case");
        let x = [(3.0, 0.01), (275.0, 2.0)];
        let (code, out, _) = run64(k, &inputs64(&x));
        assert_eq!(code, 0);
        assert!(out.iter().any(|o| o.note == 1 + 256 * 2), "{out:?}");
        assert!(
            out.iter()
                .all(|o| o.value.is_finite() && o.std_dev.is_finite())
        );
        let (code, out, _) = run32(k, &inputs32(&x));
        assert_eq!(code, 0);
        assert!(out.iter().any(|o| o.note == 1 + 256 * 2));
        // A near-limit-free call has note 0 in every field.
        let (code, out, _) = run64(k, &inputs64(k.x));
        assert_eq!(code, 0);
        assert!(out.iter().all(|o| o.note == 0));
    }

    #[test]
    fn preserve_measured_outputs_on_failure() {
        // Given bad deviations, an invalid nominal input or a null result, then the status names
        // the reason and the result memory is unchanged.
        let all = cases();
        for k in &all {
            for (i, bad) in [(0, -1.0), (k.x.len() - 1, f64::INFINITY), (0, f64::NAN)] {
                let mut x = inputs64(k.x);
                x[i].std_dev = bad;
                let (code, out, d) = run64(k, &x);
                assert_eq!(
                    code,
                    7 + 256 * i32::try_from(i + 1).expect("small"),
                    "{}",
                    k.name
                );
                assert!(same64(&out, &vec![sentinel(); k.m]), "{}", k.name);
                assert!(!field(&d).is_empty(), "{}", k.name);
                let mut x = inputs32(k.x);
                x[i].std_dev = <f32 as Float>::from_f64(bad);
                let (code, out, _) = run32(k, &x);
                assert_eq!(
                    code,
                    7 + 256 * i32::try_from(i + 1).expect("small"),
                    "{} f32",
                    k.name
                );
                assert!(
                    out.iter()
                        .all(|o| o.value.to_bits() == 1234.5_f32.to_bits() && o.note == 77),
                    "{}",
                    k.name
                );
            }
            let mut x = inputs64(k.x);
            x[0].value = f64::NAN;
            let (code, out, _) = run64(k, &x);
            assert_ne!(code, 0, "{}", k.name);
            assert!(same64(&out, &vec![sentinel(); k.m]), "{}", k.name);
            let mut d = empty();
            let n = k.x.len();
            let x = inputs64(k.x);
            let code = (k.u64)(&x, core::ptr::null_mut(), &raw mut d);
            assert_eq!(
                code,
                4 + 256 * i32::try_from(n + 1).expect("small"),
                "{}",
                k.name
            );
            assert_eq!(field(&d), "out", "{}", k.name);
        }
        let k = all.iter().find(|k| k.name == "region1").expect("case");
        let mut x = inputs64(k.x);
        x[0].std_dev = -0.5;
        let (_, _, d) = run64(k, &x);
        assert_eq!(field(&d), "p");
    }

    #[test]
    fn exercise_both_forms_on_four_threads() {
        // Given four threads, when each replays its own cases, then results equal single-thread ones.
        let all = cases();
        let want: Vec<_> = all.iter().map(|k| run64(k, &inputs64(k.x)).1).collect();
        std::thread::scope(|sc| {
            for t in 0..4 {
                let (all, want) = (&all, &want);
                sc.spawn(move || {
                    for _ in 0..20 {
                        for (i, k) in all.iter().enumerate().filter(|(i, _)| i % 4 == t) {
                            let (code, out, _) = run64(k, &inputs64(k.x));
                            assert_eq!(code, 0);
                            assert!(same64(&out, &want[i]), "{}", k.name);
                            let mut bad = inputs64(k.x);
                            bad[0].std_dev = -1.0;
                            let (code, _, d) = run64(k, &bad);
                            assert_eq!(code, 7 + 256);
                            assert_ne!(field(&d), "");
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn verify_the_header_declares_every_measured_export() {
        // Given the optional header, then each propagation export has both measured calls.
        let header = fs::read_to_string(root().join("capi/include/ricemath_steam_uncertain.h"))
            .expect("header");
        let plain =
            fs::read_to_string(root().join("capi/include/ricemath_steam.h")).expect("plain");
        assert!(!plain.contains("_u("));
        let mut count = 0;
        for line in header.lines() {
            if let Some(rest) = line.strip_prefix("int32_t rm_steam_") {
                let name = rest.split(['(', ' ']).next().expect("name");
                if let Some(base) = name.strip_suffix("_propagate") {
                    assert!(
                        header.contains(&format!("int32_t rm_steam_{base}_u(")),
                        "{base}"
                    );
                    assert!(
                        header.contains(&format!("int32_t rm_steam_{base}_f32_u(")),
                        "{base}"
                    );
                    count += 1;
                }
            }
        }
        assert_eq!(count, 34);
    }
}
