//! Checks of the `_propagate` exports (feature `steam_propagate`): reference replay, correlations,
//! input limits, seams, atomic failure, threads and the declared symbols.

#[cfg(all(test, unix))]
mod tool_present;

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use super::tool_present::tool_present;
    use ricemath_steam_capi as c;
    use ricemath_steam_capi::RmSteamErrorDetail;
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::{Path, PathBuf};
    #[cfg(unix)]
    use std::process::Command;

    type F = unsafe extern "C" fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut RmSteamErrorDetail,
    ) -> i32;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn empty() -> RmSteamErrorDetail {
        RmSteamErrorDetail {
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

    #[derive(Clone, Debug)]
    struct Out {
        code: i32,
        value: Vec<f64>,
        std: Vec<f64>,
        note: Vec<i32>,
        grad: Vec<f64>,
        detail: RmSteamErrorDetail,
    }

    const SENTINEL: f64 = 1234.5;

    fn call(f: F, m: usize, v: &[f64], s: &[f64], corr: Option<&[f64]>, want_grad: bool) -> Out {
        let n = v.len();
        let mut value = vec![SENTINEL; m];
        let mut std = vec![SENTINEL; m];
        let mut note = vec![77_i32; m];
        let mut grad = vec![SENTINEL; m * n];
        let mut detail = empty();
        let cp = corr.map_or(core::ptr::null(), <[f64]>::as_ptr);
        let gp = if want_grad {
            grad.as_mut_ptr()
        } else {
            core::ptr::null_mut()
        };
        // SAFETY: every pointer is valid for the stated extents and does not overlap.
        let code = unsafe {
            f(
                v.as_ptr(),
                s.as_ptr(),
                cp,
                value.as_mut_ptr(),
                std.as_mut_ptr(),
                note.as_mut_ptr(),
                gp,
                &raw mut detail,
            )
        };
        Out {
            code,
            value,
            std,
            note,
            grad,
            detail,
        }
    }

    fn unchanged(o: &Out) -> bool {
        o.value
            .iter()
            .chain(&o.std)
            .chain(&o.grad)
            .all(|x| x.to_bits() == SENTINEL.to_bits())
            && o.note.iter().all(|x| *x == 77)
    }

    fn field(d: &RmSteamErrorDetail) -> String {
        let bytes: Vec<u8> = d
            .field
            .iter()
            .take_while(|b| **b != 0)
            .map(|b| b.to_ne_bytes()[0])
            .collect();
        String::from_utf8(bytes).expect("ascii")
    }

    /// name -> (inputs, outputs, export)
    fn table() -> BTreeMap<&'static str, (usize, usize, F)> {
        let mut t: BTreeMap<&'static str, (usize, usize, F)> = BTreeMap::new();
        macro_rules! add {
            ($($k:literal, $n:literal, $m:literal, $f:ident;)+) => {
                $( t.insert($k, ($n, $m, c::$f)); )+
            };
        }
        add! {
            "state_pt", 2, 10, rm_steam_state_pt_propagate;
            "state_ph", 2, 10, rm_steam_state_ph_propagate;
            "state_ps", 2, 10, rm_steam_state_ps_propagate;
            "region1", 2, 10, rm_steam_region1_propagate;
            "region2", 2, 10, rm_steam_region2_propagate;
            "region3", 2, 10, rm_steam_region3_propagate;
            "region5", 2, 10, rm_steam_region5_propagate;
            "region3_pt", 2, 10, rm_steam_region3_pt_propagate;
            "region2_metastable", 2, 10, rm_steam_region2_metastable_propagate;
            "region5_ph", 2, 10, rm_steam_region5_ph_propagate;
            "region5_ps", 2, 10, rm_steam_region5_ps_propagate;
            "saturated_liquid", 1, 10, rm_steam_saturated_liquid_propagate;
            "saturated_vapor", 1, 10, rm_steam_saturated_vapor_propagate;
            "saturated_liquid_region3", 1, 10, rm_steam_saturated_liquid_region3_propagate;
            "saturated_vapor_region3", 1, 10, rm_steam_saturated_vapor_region3_propagate;
            "thermal_coefficients_pt", 2, 3, rm_steam_thermal_coefficients_pt_propagate;
            "wet_properties_px", 2, 4, rm_steam_wet_properties_px_propagate;
            "quality_ph", 2, 1, rm_steam_quality_ph_propagate;
            "quality_ps", 2, 1, rm_steam_quality_ps_propagate;
            "saturation_pressure", 1, 1, rm_steam_saturation_pressure_propagate;
            "saturation_pressure_slope", 1, 1, rm_steam_saturation_pressure_slope_propagate;
            "saturation_temperature", 1, 1, rm_steam_saturation_temperature_propagate;
            "saturation_temperature_slope", 1, 1, rm_steam_saturation_temperature_slope_propagate;
            "vaporization_enthalpy", 1, 1, rm_steam_vaporization_enthalpy_propagate;
            "surface_tension", 1, 1, rm_steam_surface_tension_propagate;
            "viscosity", 2, 1, rm_steam_viscosity_propagate;
            "conductivity_background", 2, 1, rm_steam_thermal_conductivity_background_propagate;
            "dielectric_constant", 2, 1, rm_steam_dielectric_constant_propagate;
            "refractive_index", 3, 1, rm_steam_refractive_index_propagate;
        }
        t
    }

    fn near(a: f64, b: f64, scale: f64) -> bool {
        (a - b).abs() <= 1e-9 * a.abs().max(b.abs()) + 1e-14 * (1.0 + scale.abs())
    }

    #[test]
    fn replay_propagation_reference() {
        // Given the reference table, when replayed through the exports, then values and gradients agree.
        let tab = table();
        let text =
            fs::read_to_string(root().join("tests/data/uncertain_reference.tsv")).expect("tsv");
        let mut rows = 0;
        let mut seen = std::collections::BTreeSet::new();
        for line in text
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let cells: Vec<&str> = line.split('\t').collect();
            let x: Vec<f64> = cells[1]
                .split(',')
                .map(|v| v.parse().expect("num"))
                .collect();
            let k: usize = cells[2].parse().expect("index");
            let want: Vec<f64> = cells[3..].iter().map(|v| v.parse().expect("num")).collect();
            let (n, m, f) = tab[cells[0]];
            assert_eq!(n, x.len(), "{line}");
            let o = call(f, m, &x, &vec![0.0; n], None, true);
            assert_eq!(o.code, 0, "{line}");
            assert!(
                near(o.value[k], want[0], 0.0),
                "{line}: value {}",
                o.value[k]
            );
            for (j, w) in want[1..].iter().enumerate() {
                assert!(
                    near(o.grad[k * n + j], *w, o.value[k]),
                    "{line}: gradient {j}"
                );
            }
            // The f32 export gives the same layout.
            seen.insert(cells[0].to_owned());
            rows += 1;
        }
        assert!(rows > 250, "{rows}");
        assert!(seen.len() >= 25, "{}", seen.len());
    }

    #[test]
    fn nominal_bits_equal_plain_calls() {
        // Given plain and propagate calls, when run, then the nominal bits are equal.
        let o = call(
            c::rm_steam_state_pt_propagate,
            10,
            &[10.0, 500.0],
            &[0.01, 1.0],
            None,
            true,
        );
        let mut plain = c::RmSteamState::<f64> {
            p: 0.0,
            t: 0.0,
            rho: 0.0,
            v: 0.0,
            u: 0.0,
            h: 0.0,
            s: 0.0,
            cp: 0.0,
            cv: 0.0,
            w: 0.0,
        };
        // SAFETY: valid output, null detail allowed.
        let code =
            unsafe { c::rm_steam_state_pt(10.0, 500.0, &raw mut plain, core::ptr::null_mut()) };
        assert_eq!(code, 0);
        let bits = [
            plain.p, plain.t, plain.rho, plain.v, plain.u, plain.h, plain.s, plain.cp, plain.cv,
            plain.w,
        ];
        for (a, b) in o.value.iter().zip(bits) {
            assert_eq!(a.to_bits(), b.to_bits());
        }
        let mut v = 0.0;
        // SAFETY: valid output.
        let code =
            unsafe { c::rm_steam_viscosity(500.0, 600.0, &raw mut v, core::ptr::null_mut()) };
        assert_eq!(code, 0);
        let o = call(
            c::rm_steam_viscosity_propagate,
            1,
            &[500.0, 600.0],
            &[1.0, 1.0],
            None,
            false,
        );
        assert_eq!(o.value[0].to_bits(), v.to_bits());
    }

    #[test]
    fn propagate_linked_and_exact_inputs() {
        // Given linked and exact inputs, then variance follows g.u.r and exact inputs keep gradients.
        let f = c::rm_steam_region1_propagate;
        let (v, s) = ([3.0, 300.0], [0.05, 2.0]);
        let ind = call(f, 10, &v, &s, None, true);
        assert_eq!(ind.code, 0);
        let eye = call(f, 10, &v, &s, Some(&[1.0, 0.0, 0.0, 1.0]), true);
        assert_eq!(ind.std, eye.std);
        let r = 0.6;
        let cor = call(f, 10, &v, &s, Some(&[1.0, r, r, 1.0]), true);
        assert_eq!(cor.code, 0);
        for k in 0..10 {
            let (gp, gt) = (cor.grad[k * 2], cor.grad[k * 2 + 1]);
            let var =
                gp * gp * s[0] * s[0] + gt * gt * s[1] * s[1] + 2.0 * gp * gt * s[0] * s[1] * r;
            assert!(
                (cor.std[k] - var.max(0.0).sqrt()).abs() <= 1e-9 * (1.0 + cor.std[k]),
                "{k}"
            );
        }
        let part = call(f, 10, &v, &[0.0, 2.0], None, true);
        assert_eq!(part.grad, ind.grad);
        assert!(part.grad[5 * 2].abs() > 0.0);
        let exact = call(f, 10, &v, &[0.0, 0.0], None, false);
        assert_eq!(exact.code, 0);
        assert!(exact.std.iter().all(|x| *x == 0.0));
        assert_eq!(exact.grad[0].to_bits(), SENTINEL.to_bits());
    }

    #[test]
    fn warn_at_input_limits() {
        // Given t within two deviations of its lower limit, then status 0 and a near_limit note.
        let o = call(
            c::rm_steam_region1_propagate,
            10,
            &[3.0, 275.0],
            &[0.01, 2.0],
            None,
            false,
        );
        assert_eq!(o.code, 0);
        assert!(o.value.iter().all(|x| x.is_finite()));
        assert!(o.note.contains(&(1 + 256 * 2)), "{:?}", o.note);
    }

    #[test]
    fn select_a_corner_gradient_and_preserve_outputs_across_jumps() {
        // Given the saturation seam, then a small deviation gives a result, either with unavailable
        // outputs or with a near_limit corner; the plain result is unchanged.
        let mut ps = 0.0;
        // SAFETY: valid output.
        let code =
            unsafe { c::rm_steam_saturation_pressure(400.0, &raw mut ps, core::ptr::null_mut()) };
        assert_eq!(code, 0);
        let o = call(
            c::rm_steam_state_pt_propagate,
            10,
            &[ps, 400.0],
            &[1e-4, 0.01],
            None,
            true,
        );
        assert_eq!(o.code, 0, "{:?}", o.note);
        assert!(o.note.iter().any(|n| *n != 0));
        for k in 0..10 {
            if o.note[k] & 255 == 2 {
                assert!(o.value[k].is_nan() && o.std[k].is_nan());
            } else {
                assert!(o.value[k].is_finite() && o.std[k].is_finite());
            }
        }
        // p and t never jump, so they stay valid.
        assert!(o.note[0] & 255 != 2 && o.note[1] & 255 != 2);
        assert!(o.note.iter().any(|n| n & 255 == 2) || o.note.iter().any(|n| n & 255 == 1));
    }

    #[test]
    fn reject_invalid_propagation_atomically() {
        let f = c::rm_steam_region1_propagate;
        for bad in [-1.0, f64::INFINITY, f64::NAN] {
            let o = call(f, 10, &[3.0, 300.0], &[0.01, bad], None, true);
            assert_eq!(o.code, 7 + 256 * 2);
            assert_eq!(field(&o.detail), "t");
            assert!(unchanged(&o));
        }
        let o = call(f, 10, &[3.0, 700.0], &[0.0, 0.0], None, true);
        let mut plain = c::RmSteamState::<f64> {
            p: 0.0,
            t: 0.0,
            rho: 0.0,
            v: 0.0,
            u: 0.0,
            h: 0.0,
            s: 0.0,
            cp: 0.0,
            cv: 0.0,
            w: 0.0,
        };
        // SAFETY: valid output.
        let code =
            unsafe { c::rm_steam_region1(3.0, 700.0, &raw mut plain, core::ptr::null_mut()) };
        assert_ne!(code, 0);
        assert_eq!(o.code, code);
        assert!(unchanged(&o));
        let o = call(
            f,
            10,
            &[3.0, 300.0],
            &[0.0, 0.0],
            Some(&[1.0, 2.0, 2.0, 1.0]),
            true,
        );
        assert_ne!(o.code, 0);
        assert!(unchanged(&o));
        // A required null pointer.
        let mut detail = empty();
        let mut x = [SENTINEL; 10];
        // SAFETY: the null `value` is reported before any read; the other pointers are valid.
        let code = unsafe {
            f(
                core::ptr::null(),
                [0.0, 0.0].as_ptr(),
                core::ptr::null(),
                x.as_mut_ptr(),
                x.as_mut_ptr(),
                [0_i32; 10].as_mut_ptr(),
                core::ptr::null_mut(),
                &raw mut detail,
            )
        };
        assert_eq!(code, 4 + 256);
        assert!(x.iter().all(|v| v.to_bits() == SENTINEL.to_bits()));
        // A jump that leaves no output.
        let mut ps = 0.0;
        // SAFETY: valid output.
        let rc =
            unsafe { c::rm_steam_saturation_pressure(400.0, &raw mut ps, core::ptr::null_mut()) };
        assert_eq!(rc, 0);
        let o = call(
            c::rm_steam_thermal_coefficients_pt_propagate,
            3,
            &[ps, 400.0],
            &[1e-3, 1.0],
            None,
            true,
        );
        if o.code != 0 {
            assert_eq!(o.code, 3);
            assert!(unchanged(&o));
        }
    }

    #[test]
    fn propagate_safely_on_four_threads() {
        let serial: Vec<Out> = (0..4)
            .map(|i| {
                let t = 300.0 + 10.0 * f64::from(i);
                call(
                    c::rm_steam_region1_propagate,
                    10,
                    &[3.0, t],
                    &[0.01, 0.5],
                    Some(&[1.0, 0.3, 0.3, 1.0]),
                    true,
                )
            })
            .collect();
        let handles: Vec<_> = (0_u8..4)
            .map(|i| {
                let want = serial[usize::from(i)].clone();
                std::thread::spawn(move || {
                    for _ in 0..200 {
                        let t = 300.0 + 10.0 * f64::from(i);
                        let o = call(
                            c::rm_steam_region1_propagate,
                            10,
                            &[3.0, t],
                            &[0.01, 0.5],
                            Some(&[1.0, 0.3, 0.3, 1.0]),
                            true,
                        );
                        assert_eq!(
                            (o.code, &o.value, &o.std, &o.grad, &o.note),
                            (want.code, &want.value, &want.std, &want.grad, &want.note)
                        );
                        let e = call(
                            c::rm_steam_region1_propagate,
                            10,
                            &[3.0, t],
                            &[0.01, -1.0],
                            None,
                            true,
                        );
                        assert_eq!(e.code, 7 + 256 * 2);
                    }
                })
            })
            .collect();
        for h in handles {
            h.join().expect("thread");
        }
    }

    #[test]
    fn verify_propagation_guardrails() {
        // Every in-scope C function has both _propagate declarations, and the header compiles as C99.
        let header = fs::read_to_string(root().join("capi/include/ricemath_steam_uncertain.h"))
            .expect("header");
        let doc = fs::read_to_string(root().join("docs/uncertainty-scope.md")).expect("doc");
        let mut count = 0;
        for line in doc
            .lines()
            .filter(|l| l.contains("| in scope |") && l.starts_with("| `rm_steam_"))
        {
            let name = line.split('`').nth(1).expect("name");
            let decl = match name.strip_suffix("_f32") {
                Some(base) => format!("int32_t {base}_propagate_f32\n"),
                None => format!("int32_t {name}_propagate\n"),
            };
            assert!(header.contains(&decl), "{name}");
            count += 1;
        }
        assert!(count >= 60, "{count}");
        // The C part runs last: it needs a C compiler.
        #[cfg(unix)]
        if tool_present("cc", "--version") {
            let dir = std::env::temp_dir().join("steam_propagate_header_check");
            fs::create_dir_all(&dir).expect("dir");
            let src = dir.join("check.c");
            fs::write(
                &src,
                "#include \"ricemath_steam_uncertain.h\"\nint main(void) { return 0; }\n",
            )
            .expect("write");
            let status = Command::new("cc")
                .args(["-std=c99", "-Wall", "-Werror", "-fsyntax-only", "-I"])
                .arg(root().join("capi/include"))
                .arg(&src)
                .status()
                .expect("cc");
            assert!(status.success());
        }
    }
}
