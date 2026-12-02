//! Concurrent C calls reproduce serial output bits and caller-owned error details.

#[cfg(test)]
mod tests {
    use ricemath_steam_capi::{self as c, RmSteamErrorDetail, RmSteamState};

    const EMPTY: RmSteamErrorDetail = RmSteamErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };

    #[derive(Debug, PartialEq)]
    struct Snapshot {
        code: i32,
        bits: Vec<u64>,
        detail: RmSteamErrorDetail,
    }

    fn capture<V>(
        mut out: V,
        bits: impl FnOnce(V) -> Vec<u64>,
        call: impl FnOnce(&mut V, &mut RmSteamErrorDetail) -> i32,
    ) -> Snapshot {
        let mut detail = RmSteamErrorDetail {
            code: -1,
            set: 7,
            expected: 7,
            found: 7,
            index: 7,
            expected_value: 7.0,
            found_value: 7.0,
            field: [7; 32],
            reason: [7; 128],
        };
        let code = call(&mut out, &mut detail);
        assert_eq!(detail.code, code);
        if code == 0 {
            assert_eq!(detail, EMPTY);
        } else {
            assert_ne!(detail, EMPTY);
            assert_ne!(detail.field, EMPTY.field);
            assert_ne!(detail.reason, EMPTY.reason);
        }
        assert_eq!(detail.expected_value.to_bits(), 0.0_f64.to_bits());
        assert_eq!(detail.found_value.to_bits(), 0.0_f64.to_bits());
        Snapshot {
            code,
            bits: bits(out),
            detail,
        }
    }

    fn rows(text: &str) -> Vec<(&str, &str, &str, &str)> {
        let mut lines = text.lines().filter(|line| !line.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
        let column = |name| columns.iter().position(|c| *c == name).unwrap();
        let (key, a1, a2, error) = (
            column("function"),
            column("a1"),
            column("a2"),
            column("error"),
        );
        lines
            .filter_map(|line| {
                let cells: Vec<_> = line.split('\t').collect();
                assert_eq!(cells.len(), columns.len());
                let function = cells[key].split('.').next().unwrap();
                matches!(
                    function,
                    "region1" | "state_pt" | "saturation_temperature" | "viscosity" | "region_of"
                )
                .then_some((function, cells[a1], cells[a2], cells[error]))
            })
            .collect()
    }

    macro_rules! suite {
        ($module:ident, $precision:ident, $file:literal, $r1:ident, $pt:ident, $sat:ident, $mu:ident, $region:ident) => {
            mod $module {
                use super::*;
                type T = $precision;

                fn state_bits(s: RmSteamState<T>) -> Vec<u64> {
                    [s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w]
                        .into_iter()
                        .map(|v| u64::from(v.to_bits()))
                        .collect()
                }

                fn call(row: (&str, &str, &str, &str)) -> Snapshot {
                    let (function, a1, a2, _) = row;
                    let a: T = a1.parse().unwrap();
                    let b: T = if a2 == "-" { 0.0 } else { a2.parse().unwrap() };
                    match function {
                        "region1" | "state_pt" => {
                            let marker = RmSteamState {
                                p: -123.5,
                                t: -123.5,
                                rho: -123.5,
                                v: -123.5,
                                u: -123.5,
                                h: -123.5,
                                s: -123.5,
                                cp: -123.5,
                                cv: -123.5,
                                w: -123.5,
                            };
                            let f = if function == "region1" {
                                c::$r1
                            } else {
                                c::$pt
                            };
                            capture(marker, state_bits, |out, detail| {
                                // SAFETY: output and detail are separate live objects owned by this call.
                                unsafe { f(a, b, out, detail) }
                            })
                        }
                        "saturation_temperature" => capture(
                            -123.5,
                            |v: T| vec![u64::from(v.to_bits())],
                            |out, detail| {
                                // SAFETY: output and detail are separate live objects owned by this call.
                                unsafe { c::$sat(a, out, detail) }
                            },
                        ),
                        "viscosity" => capture(
                            -123.5,
                            |v: T| vec![u64::from(v.to_bits())],
                            |out, detail| {
                                // SAFETY: output and detail are separate live objects owned by this call.
                                unsafe { c::$mu(a, b, out, detail) }
                            },
                        ),
                        "region_of" => capture(
                            -123,
                            |v: i32| vec![u64::from(u32::from_ne_bytes(v.to_ne_bytes()))],
                            |out, detail| {
                                // SAFETY: output and detail are separate live objects owned by this call.
                                unsafe { c::$region(a, b, out, detail) }
                            },
                        ),
                        _ => panic!("unexpected function {function}"),
                    }
                }

                // Given fixture and error rows, when four threads repeat them, then serial bits and details agree.
                #[test]
                fn concurrent_matches_serial() {
                    let rows = rows(include_str!(concat!("../../tests/fixtures/", $file)));
                    let baseline: Vec<_> = rows.iter().copied().map(call).collect();
                    assert!(
                        rows.iter()
                            .any(|r| r.0 == "state_pt" && r.3 == "OutOfRange:p")
                    );
                    assert!(
                        rows.iter()
                            .any(|r| r.0 == "viscosity" && r.3 == "InvalidInput:rho")
                    );
                    for (row, result) in rows.iter().zip(&baseline) {
                        assert_eq!(result.code == 0, row.3 == "-", "{row:?}");
                    }
                    std::thread::scope(|scope| {
                        for worker in 0..4 {
                            let (rows, baseline) = (&rows, &baseline);
                            scope.spawn(move || {
                                for round in 0..3 {
                                    for offset in 0..rows.len() {
                                        let index = (offset + worker * rows.len() / 4) % rows.len();
                                        let row = rows[index];
                                        assert_eq!(
                                            call(row),
                                            baseline[index],
                                            "{} worker {worker} round {round} row {index}: {row:?}",
                                            $file
                                        );
                                    }
                                }
                            });
                        }
                    });
                    println!(
                        "{}: {} serial rows, {} concurrent calls, 4 threads, 3 rounds",
                        $file,
                        rows.len(),
                        rows.len() * 12
                    );
                }
            }
        };
    }

    suite!(
        double,
        f64,
        "values.tsv",
        rm_steam_region1,
        rm_steam_state_pt,
        rm_steam_saturation_temperature,
        rm_steam_viscosity,
        rm_steam_region_of
    );
    suite!(
        single,
        f32,
        "values_f32.tsv",
        rm_steam_region1_f32,
        rm_steam_state_pt_f32,
        rm_steam_saturation_temperature_f32,
        rm_steam_viscosity_f32,
        rm_steam_region_of_f32
    );
}
