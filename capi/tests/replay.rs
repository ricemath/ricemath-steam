//! Replay fixture inputs through the core and its C ABI, comparing exact representations.

#[cfg(test)]
mod tests {

    use core::ptr;
    use ricemath_steam::Error;
    use ricemath_steam_capi::{self as c, RmSteamErrorDetail, RmSteamState};
    use std::collections::BTreeMap;
    use std::time::Instant;

    trait Output: Copy {
        fn marker() -> Self;
        fn bits(self, field: &str) -> Vec<u64>;
    }

    macro_rules! scalar_output {
    ($($t:ty),+) => {$ (
        impl Output for $t {
            fn marker() -> Self { -123.5 }
            fn bits(self, field: &str) -> Vec<u64> {
                assert!(field.is_empty(), "unexpected scalar field {field}");
                vec![u64::from(self.to_bits())]
            }
        }
    )+};
}
    scalar_output!(f64, f32);

    impl Output for i32 {
        fn marker() -> Self {
            -123
        }
        fn bits(self, field: &str) -> Vec<u64> {
            assert!(field.is_empty(), "unexpected region field {field}");
            vec![u64::from(u32::from_ne_bytes(self.to_ne_bytes()))]
        }
    }

    impl<T: Output> Output for RmSteamState<T> {
        fn marker() -> Self {
            let m = T::marker();
            Self {
                p: m,
                t: m,
                rho: m,
                v: m,
                u: m,
                h: m,
                s: m,
                cp: m,
                cv: m,
                w: m,
            }
        }

        fn bits(self, field: &str) -> Vec<u64> {
            let fields = [
                ("p", self.p),
                ("t", self.t),
                ("rho", self.rho),
                ("v", self.v),
                ("u", self.u),
                ("h", self.h),
                ("s", self.s),
                ("cp", self.cp),
                ("cv", self.cv),
                ("w", self.w),
            ];
            let mut bits = Vec::new();
            if !field.is_empty() {
                let (_, value) = fields
                    .iter()
                    .find(|(name, _)| *name == field)
                    .unwrap_or_else(|| panic!("unknown state field {field}"));
                bits.extend(value.bits(""));
            }
            for (_, value) in fields {
                bits.extend(value.bits(""));
            }
            bits
        }
    }

    fn detail(code: i32) -> RmSteamErrorDetail {
        RmSteamErrorDetail {
            code,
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

    fn dirty_detail() -> RmSteamErrorDetail {
        RmSteamErrorDetail {
            code: -1,
            set: u32::MAX,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [7; 32],
            reason: [7; 128],
        }
    }

    fn same_detail(a: &RmSteamErrorDetail, b: &RmSteamErrorDetail) -> bool {
        a == b
            && a.expected_value.to_bits() == b.expected_value.to_bits()
            && a.found_value.to_bits() == b.found_value.to_bits()
    }

    // Each call receives a fresh output marker and a completely dirty detail struct.
    fn compare<V: Output>(
        expected: Result<V, Error>,
        inputs: &[&str],
        field: &str,
        mut call: impl FnMut(&mut V, *mut RmSteamErrorDetail) -> i32,
    ) -> (bool, bool, i32) {
        let mut out = V::marker();
        let mut actual_detail = dirty_detail();
        let code = call(&mut out, &raw mut actual_detail);
        let (expected_code, expected_out, expected_detail, error) = match expected {
            Ok(value) => (0, value, detail(0), false),
            Err(e) => (
                c::error_code(&e, inputs),
                V::marker(),
                c::fault_of(&e, inputs).detail(),
                true,
            ),
        };
        let mut equal = code == expected_code
            && out.bits(field) == expected_out.bits(field)
            && same_detail(&actual_detail, &expected_detail);
        {
            let mut fresh = V::marker();
            let null_code = call(&mut fresh, ptr::null_mut());
            equal &= null_code == expected_code && fresh.bits(field) == expected_out.bits(field);
        }
        (equal, error, code)
    }

    macro_rules! c_name {
        (f64, $double:ident, $single:ident) => {
            c::$double
        };
        (f32, $double:ident, $single:ident) => {
            c::$single
        };
    }

    // Each entry binds the core path, both C exports, conversion, and argument names once.
    macro_rules! dispatch {
    ($precision:ident, $function:expr, $field:expr, $args:expr; $(
        $name:literal => $core:path, $double:ident, $single:ident, $convert:expr, ($($arg:ident),+)
    );+ $(;)?) => {{
        match $function {
            $($name => {
                let mut args = $args.into_iter();
                $(let $arg = args.next().unwrap();)+
                assert!(args.next().is_none(), "extra arguments for {}", $name);
                compare($core($($arg),+).map($convert), &[$(stringify!($arg),)+ "out"], $field,
                    |out, detail| {
                        // SAFETY: output and detail are separate, aligned, live objects; detail may be null.
                        unsafe { c_name!($precision, $double, $single)($($arg,)+ out, detail) }
                    })
            },)+
            _ => panic!("unknown fixture function {}", $function),
        }
    }};
}

    macro_rules! replay {
    ($precision:ident, $function:expr, $field:expr, $args:expr) => {
        dispatch!($precision, $function, $field, $args;
            "region1" => ricemath_steam::region1::region1, rm_steam_region1, rm_steam_region1_f32, |value| c::state_of(&value), (p, t);
            "region2" => ricemath_steam::region2::region2, rm_steam_region2, rm_steam_region2_f32, |value| c::state_of(&value), (p, t);
            "region3" => ricemath_steam::region3::region3, rm_steam_region3, rm_steam_region3_f32, |value| c::state_of(&value), (rho, t);
            "region5" => ricemath_steam::region5::region5, rm_steam_region5, rm_steam_region5_f32, |value| c::state_of(&value), (p, t);
            "state_pt" => ricemath_steam::select::state_pt, rm_steam_state_pt, rm_steam_state_pt_f32, |value| c::state_of(&value), (p, t);
            "saturated_liquid" => ricemath_steam::select::saturated_liquid, rm_steam_saturated_liquid, rm_steam_saturated_liquid_f32, |value| c::state_of(&value), (t);
            "saturated_vapor" => ricemath_steam::select::saturated_vapor, rm_steam_saturated_vapor, rm_steam_saturated_vapor_f32, |value| c::state_of(&value), (t);
            "saturation_pressure" => ricemath_steam::region4::saturation_pressure, rm_steam_saturation_pressure, rm_steam_saturation_pressure_f32, core::convert::identity, (t);
            "saturation_temperature" => ricemath_steam::region4::saturation_temperature, rm_steam_saturation_temperature, rm_steam_saturation_temperature_f32, core::convert::identity, (p);
            "b23_pressure" => ricemath_steam::b23::b23_pressure, rm_steam_b23_pressure, rm_steam_b23_pressure_f32, core::convert::identity, (t);
            "b23_temperature" => ricemath_steam::b23::b23_temperature, rm_steam_b23_temperature, rm_steam_b23_temperature_f32, core::convert::identity, (p);
            "surface_tension" => ricemath_steam::surface::surface_tension, rm_steam_surface_tension, rm_steam_surface_tension_f32, core::convert::identity, (t);
            "viscosity" => ricemath_steam::viscosity::viscosity, rm_steam_viscosity, rm_steam_viscosity_f32, core::convert::identity, (rho, t);
            "thermal_conductivity_background" => ricemath_steam::conductivity::thermal_conductivity_background, rm_steam_thermal_conductivity_background, rm_steam_thermal_conductivity_background_f32, core::convert::identity, (rho, t);
            "region_of" => ricemath_steam::select::region_of, rm_steam_region_of, rm_steam_region_of_f32, c::region_code, (p, t);
        )
    };
}

    fn rows(text: &str) -> impl Iterator<Item = (&str, &str, &str)> {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines
            .next()
            .unwrap_or_else(|| panic!("missing fixture header"))
            .split('\t')
            .collect();
        let column = |name| {
            columns
                .iter()
                .position(|c| *c == name)
                .unwrap_or_else(|| panic!("missing column {name}"))
        };
        let (key, a1, a2) = (column("function"), column("a1"), column("a2"));
        lines.map(move |line| {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), columns.len(), "malformed fixture row {line}");
            let cell = |index| {
                *cells
                    .get(index)
                    .unwrap_or_else(|| panic!("missing cell {index}"))
            };
            (cell(key), cell(a1), cell(a2))
        })
    }

    macro_rules! replay_test {
        ($name:ident, $precision:ident, $file:literal, $errors:literal) => {
            #[test]
            fn $name() {
                let start = Instant::now();
                let mut counts = BTreeMap::new();
                let (mut total, mut errors, mut differences) = (0, 0, Vec::new());
                for (key, a1, a2) in rows(include_str!(concat!("../../tests/fixtures/", $file))) {
                    let (function, field) = key.split_once('.').unwrap_or((key, ""));
                    let args: Vec<$precision> = [a1, a2]
                        .into_iter()
                        .filter(|a| *a != "-")
                        .map(|a| a.parse::<$precision>().unwrap())
                        .collect();
                    let (equal, error, _) = replay!($precision, function, field, args);
                    total += 1;
                    errors += usize::from(error);
                    *counts.entry(function).or_insert(0usize) += 1;
                    if !equal {
                        differences.push(format!("{} {key} a1={a1} a2={a2}", $file));
                    }
                }
                println!(
                    "{}: {total} rows, {errors} errors, {} functions, {:.3} seconds",
                    $file,
                    counts.len(),
                    start.elapsed().as_secs_f64()
                );
                assert_eq!(total, 5960, "{} row count", $file);
                assert_eq!(errors, $errors, "{} error count", $file);
                assert_eq!(counts.len(), 15, "{} function coverage: {counts:?}", $file);
                assert!(counts.values().all(|count| *count > 0));
                assert!(
                    differences.is_empty(),
                    "{} differing rows; first 20:\n{}",
                    differences.len(),
                    differences
                        .iter()
                        .take(20)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("\n")
                );
                assert!(start.elapsed().as_secs() < 60, "replay exceeded one minute");
            }
        };
    }

    // Given each bad argument, when C is called, then code, detail and output match the core.
    macro_rules! input_test {
        ($name:ident, $precision:ident) => {
            #[test]
            fn $name() {
                let start = Instant::now();
                let mut count = 0;
                // A missing finite range probe denotes an unbounded density argument.
                let cases: &[(&str, &[$precision], &[Option<$precision>])] = &[
                    ("region1", &[3.0, 300.0], &[Some(200.0), Some(2000.0)]),
                    ("region2", &[0.0035, 700.0], &[Some(200.0), Some(2000.0)]),
                    ("region3", &[500.0, 650.0], &[None, Some(900.0)]),
                    ("region5", &[0.5, 1500.0], &[Some(200.0), Some(3000.0)]),
                    ("state_pt", &[3.0, 300.0], &[Some(200.0), Some(3000.0)]),
                    ("region_of", &[3.0, 300.0], &[Some(200.0), Some(3000.0)]),
                    ("saturated_liquid", &[300.0], &[Some(700.0)]),
                    ("saturated_vapor", &[300.0], &[Some(700.0)]),
                    ("saturation_pressure", &[300.0], &[Some(700.0)]),
                    ("saturation_temperature", &[0.1], &[Some(30.0)]),
                    ("b23_pressure", &[700.0], &[Some(900.0)]),
                    ("b23_temperature", &[60.0], &[Some(200.0)]),
                    ("surface_tension", &[300.0], &[Some(700.0)]),
                    ("viscosity", &[998.0, 298.15], &[None, Some(2000.0)]),
                    ("thermal_conductivity_background", &[998.0, 298.15], &[None, Some(2000.0)]),
                ];
                for &(function, valid, ranges) in cases {
                    for (position, range) in ranges.iter().enumerate() {
                        let offset = 256 * (i32::try_from(position).unwrap() + 1);
                        let invalid = [$precision::NAN, $precision::INFINITY,
                            $precision::NEG_INFINITY, -1.0, 0.0];
                        for (value, kind) in invalid.into_iter().map(|v| (v, c::RM_STEAM_INVALID_INPUT))
                            .chain(range.iter().map(|&v| (v, c::RM_STEAM_OUT_OF_RANGE))) {
                            let dilute = position == 0 && value == 0.0 && matches!(function,
                                "viscosity" | "thermal_conductivity_background");
                            let mut args = valid.to_vec();
                            args[position] = value;
                            let (equal, error, code) = replay!($precision, function, "", args);
                            let expected = if dilute { 0 } else { kind + offset };
                            assert_eq!(code, expected, "{function} argument {position}: {value}");
                            assert_eq!(error, !dilute, "{function} argument {position}: {value}");
                            assert!(equal, "{function} argument {position}: {value}: core/output/detail mismatch");
                            count += 1;
                        }
                    }
                }
                let (equal, error, code) = replay!($precision, "state_pt", "", vec![25.0, 650.0]);
                assert!(equal && error, "state_pt region 3 core/output/detail mismatch");
                assert_eq!(code, c::RM_STEAM_OUT_OF_RANGE + 256);
                count += 1;
                assert_eq!(count, 136);
                println!("{}: {count} input cases, {} C calls, {:.6} seconds",
                    stringify!($precision), 2 * count, start.elapsed().as_secs_f64());
            }
        };
    }

    // Given Cargo.toml, when C reports its version, then it equals VERSION and the crate version.
    #[test]
    fn version_is_the_crate_version() {
        // SAFETY: rm_steam_version returns a pointer to a static NUL-terminated string.
        let text = unsafe { core::ffi::CStr::from_ptr(c::rm_steam_version()) };
        let version = text.to_str().unwrap();
        assert_eq!(version, ricemath_steam::VERSION);
        let cargo = include_str!("../../Cargo.toml");
        assert!(
            cargo.contains(&format!("\nversion = \"{version}\"\n")),
            "{version}"
        );
    }

    input_test!(input_checks_f64, f64);
    input_test!(input_checks_f32, f32);

    replay_test!(replay_f64, f64, "values.tsv", 756);
    replay_test!(replay_f32, f32, "values_f32.tsv", 799);
}
