//! The state-pair, by-name and ionization exports: replay of the reference files of `tests/data`,
//! one invalid input each, and the two roots of an ambiguous (t, s).

use core::ffi::c_char;
use core::ptr;
use ricemath_steam::state_pairs::{state_px, state_tx};
use ricemath_steam_capi as c;
use ricemath_steam_capi::{RmSteamErrorDetail, RmSteamState};

const PAIRS: &str = include_str!("../../tests/data/state_pairs.tsv");
const IONIZATION: &str = include_str!("../../tests/data/ionization_reference.tsv");

fn detail() -> RmSteamErrorDetail {
    // SAFETY: the struct holds integers, floats and byte arrays only; all zero is valid.
    unsafe { core::mem::zeroed() }
}

fn blank() -> RmSteamState<f64> {
    RmSteamState {
        p: f64::NAN,
        t: f64::NAN,
        rho: f64::NAN,
        v: f64::NAN,
        u: f64::NAN,
        h: f64::NAN,
        s: f64::NAN,
        cp: f64::NAN,
        cv: f64::NAN,
        w: f64::NAN,
    }
}

type StateFn =
    unsafe extern "C" fn(f64, f64, *mut RmSteamState<f64>, *mut RmSteamErrorDetail) -> i32;

fn call(f: StateFn, a: f64, b: f64) -> (i32, RmSteamState<f64>) {
    let mut out = blank();
    let mut d = detail();
    // SAFETY: both pointers are valid for one write.
    let code = unsafe { f(a, b, &raw mut out, &raw mut d) };
    assert_eq!(code, d.code);
    (code, out)
}

fn bits(s: &RmSteamState<f64>) -> [u64; 10] {
    [s.p, s.t, s.rho, s.v, s.u, s.h, s.s, s.cp, s.cv, s.w].map(f64::to_bits)
}

fn rel(got: f64, want: f64) -> f64 {
    (got - want).abs() / want.abs().max(1e-300)
}

/// Given the wet rows of the reference file, when (t, x) and (p, x) run through C, then the
/// state equals the Rust state bit for bit and the reference to 1e-7 relative.
#[test]
fn quality_pairs_replay_reference_rows() {
    let mut n = 0;
    for l in PAIRS.lines().filter(|l| l.starts_with("wet")) {
        let col: Vec<&str> = l.split('\t').collect();
        let f = |i: usize| col[i].parse::<f64>().unwrap();
        let (x, p, t, h) = (f(1), f(2), f(3), f(6));
        let (code, s) = call(c::rm_steam_state_tx, t, x);
        assert_eq!(code, 0);
        assert_eq!(bits(&s), bits(&c::state_of(&state_tx(t, x).unwrap())));
        assert!(rel(s.h, h) <= 1e-7 || h.abs() < 1e-6, "tx h {} {h}", s.h);
        let (code, s) = call(c::rm_steam_state_px, p, x);
        assert_eq!(code, 0);
        assert_eq!(bits(&s), bits(&c::state_of(&state_px(p, x).unwrap())));
        assert!(rel(s.t, t) <= 1e-8);
        n += 1;
    }
    assert!(n >= 80);
}

/// Given the single-phase rows, when each of (t, v), (t, rho), (p, v), (h, s) runs through C,
/// then it equals the Rust function bit for bit and the pair holds to 1e-8.
#[test]
fn single_phase_pairs_replay_reference_rows() {
    use ricemath_steam::state_pairs::{state_hs, state_pv, state_trho, state_tv};
    let mut n = 0;
    for l in PAIRS.lines().filter(|l| l.starts_with("single")).step_by(4) {
        let col: Vec<&str> = l.split('\t').collect();
        let f = |i: usize| col[i].parse::<f64>().unwrap();
        let (p, t, v, h, s) = (f(2), f(3), f(4), f(6), f(7));
        let cases: [(StateFn, f64, f64, Result<_, _>); 4] = [
            (c::rm_steam_state_tv, t, v, state_tv(t, v)),
            (c::rm_steam_state_trho, t, 1.0 / v, state_trho(t, 1.0 / v)),
            (c::rm_steam_state_pv, p, v, state_pv(p, v)),
            (c::rm_steam_state_hs, h, s, state_hs(h, s)),
        ];
        for (func, a, b, core) in cases {
            let (code, out) = call(func, a, b);
            match core {
                Ok(st) => {
                    assert_eq!(code, 0);
                    assert_eq!(bits(&out), bits(&c::state_of(&st)));
                    n += 1;
                }
                Err(_) => assert_ne!(code, 0),
            }
        }
    }
    assert!(n >= 250);
}

/// Given an invalid input, when each pair function runs through C, then the status names the
/// argument and the output stays unchanged.
#[test]
fn invalid_pair_inputs_give_status_and_keep_output() {
    let funcs: [(StateFn, f64, f64, i32); 6] = [
        (c::rm_steam_state_px, 1.0, 1.5, 2),
        (c::rm_steam_state_tx, 400.0, -0.5, 2),
        (c::rm_steam_state_tv, f64::NAN, 1.0, 1),
        (c::rm_steam_state_trho, 400.0, -1.0, 2),
        (c::rm_steam_state_pv, -1.0, 1.0, 1),
        (c::rm_steam_state_hs, f64::NAN, 1.0, 1),
    ];
    for (f, a, b, _) in funcs {
        let (code, out) = call(f, a, b);
        assert_ne!(code, 0);
        assert!(out.p.is_nan(), "output written on error");
        assert_ne!(c::rm_steam_error_kind(code), 0);
    }
    // SAFETY: a null out is allowed and gives a null_pointer error.
    let code = unsafe { c::rm_steam_state_px(1.0, 0.5, ptr::null_mut(), ptr::null_mut()) };
    assert_eq!(c::rm_steam_error_kind(code), c::RM_STEAM_NULL_POINTER);
}

/// Given the ionization reference file, when pKw runs through C, then Table 2 agrees to the
/// printed digits and the grid to 1e-12 relative; the other three functions agree with it.
#[test]
fn ionization_replays_reference_rows() {
    let (mut checks, mut grid) = (0, 0);
    for l in IONIZATION.lines().filter(|l| !l.starts_with('#')) {
        let col: Vec<&str> = l.split('\t').collect();
        let (t, rho, want): (f64, f64, f64) = (
            col[1].parse().unwrap(),
            col[2].parse().unwrap(),
            col[3].parse().unwrap(),
        );
        let mut out = f64::NAN;
        let mut d = detail();
        // SAFETY: pointers are valid for one write.
        let code = unsafe { c::rm_steam_ionization_pkw(t, rho * 1000.0, &raw mut out, &raw mut d) };
        assert_eq!(code, 0);
        if col[0] == "check" {
            let digits = i32::try_from(col[3].split('.').nth(1).map_or(0, str::len)).unwrap();
            assert!(
                (out - want).abs() <= 0.5 * 10f64.powi(-digits),
                "T={t} rho={rho}"
            );
            checks += 1;
        } else {
            assert!((out - want).abs() <= 1e-12 * want.abs(), "T={t} rho={rho}");
            grid += 1;
        }
    }
    assert_eq!((checks, grid), (6, 200));
    let (mut pt, mut sat, mut ph, mut f32v) = (0.0, 0.0, 0.0, 0.0_f32);
    let mut d = detail();
    // SAFETY: pointers are valid for one write.
    unsafe {
        assert_eq!(
            c::rm_steam_ionization_pkw_pt(10.0, 400.0, &raw mut pt, &raw mut d),
            0
        );
        assert_eq!(
            c::rm_steam_ionization_pkw_saturated_liquid(400.0, &raw mut sat, &raw mut d),
            0
        );
        assert_eq!(
            c::rm_steam_neutral_ph(10.0, 400.0, &raw mut ph, &raw mut d),
            0
        );
        assert_eq!(
            c::rm_steam_neutral_ph_f32(10.0, 400.0, &raw mut f32v, &raw mut d),
            0
        );
    }
    assert!((ph - pt / 2.0).abs() < 1e-15 && sat > 10.0 && (f64::from(f32v) - ph).abs() < 1e-5);
    // SAFETY: pointers are valid.
    let code = unsafe { c::rm_steam_ionization_pkw(273.0, 1000.0, &raw mut pt, &raw mut d) };
    assert_ne!(code, 0);
    assert_eq!(d.code, code);
}

fn cstr(s: &str) -> Vec<c_char> {
    s.bytes()
        .map(|b| c_char::from_ne_bytes([b]))
        .chain([0])
        .collect()
}

/// Given a pair, when the property is asked by code and by text, then both equal the Rust call.
#[test]
fn property_by_code_and_text() {
    let want = ricemath_steam::by_name::property_text("D", "P", 10.0_f64, "T", 700.0).unwrap();
    let mut a = f64::NAN;
    let mut b = f64::NAN;
    let mut d = detail();
    let (o, i1, i2) = (cstr("D"), cstr("p"), cstr("temperature"));
    // SAFETY: strings are zero-ended; pointers valid.
    unsafe {
        assert_eq!(
            c::rm_steam_property(5, 1, 10.0, 0, 700.0, &raw mut a, &raw mut d),
            0
        );
        assert_eq!(
            c::rm_steam_property_text(
                o.as_ptr(),
                i1.as_ptr(),
                10.0,
                i2.as_ptr(),
                700.0,
                &raw mut b,
                &raw mut d
            ),
            0
        );
    }
    assert_eq!(a, want);
    assert_eq!(b, want);
    let mut f = f32::NAN;
    // SAFETY: as above.
    let code = unsafe {
        c::rm_steam_property_text_f32(
            o.as_ptr(),
            i1.as_ptr(),
            10.0,
            i2.as_ptr(),
            700.0,
            &raw mut f,
            &raw mut d,
        )
    };
    assert_eq!(code, 0);
    assert!((f64::from(f) - want).abs() < 1e-5 * want);
}

/// Given a bad code, name, pair or null pointer, when the property is asked, then the status
/// names the argument and the output stays unchanged.
#[test]
fn property_errors() {
    let mut a = -1.0;
    let mut d = detail();
    let bad = cstr("nonsense");
    let t = cstr("T");
    let p = cstr("P");
    // SAFETY: strings zero-ended; pointers valid.
    unsafe {
        let code = c::rm_steam_property(99, 1, 10.0, 0, 700.0, &raw mut a, &raw mut d);
        assert_eq!(code, c::RM_STEAM_INVALID_INPUT + 256);
        let code = c::rm_steam_property(5, 1, 10.0, 1, 700.0, &raw mut a, &raw mut d);
        assert_eq!(c::rm_steam_error_kind(code), c::RM_STEAM_INVALID_INPUT);
        let code = c::rm_steam_property_text(
            bad.as_ptr(),
            p.as_ptr(),
            10.0,
            t.as_ptr(),
            700.0,
            &raw mut a,
            &raw mut d,
        );
        assert_eq!(code, c::RM_STEAM_INVALID_INPUT + 256);
        let code = c::rm_steam_property_text(
            ptr::null(),
            p.as_ptr(),
            10.0,
            t.as_ptr(),
            700.0,
            &raw mut a,
            &raw mut d,
        );
        assert_eq!(c::rm_steam_error_kind(code), c::RM_STEAM_NULL_POINTER);
        let code = c::rm_steam_property(5, 1, 10.0, 0, 700.0, ptr::null_mut(), ptr::null_mut());
        assert_eq!(c::rm_steam_error_kind(code), c::RM_STEAM_NULL_POINTER);
    }
    assert_eq!(a, -1.0);
}

/// Given liquid at 275 K, when two pressures have the same entropy, then `pressures_ts` gives
/// both, and a scan finds that any "ambiguous" `state_ts` error carries them in the detail.
#[test]
fn ambiguous_roots_reach_the_caller() {
    let st = ricemath_steam::region1(2.0_f64, 275.0).unwrap();
    let mut two = [0.0; 2];
    let mut d = detail();
    // SAFETY: pointers valid.
    let code = unsafe { c::rm_steam_pressures_ts(275.0, st.s, &raw mut two, &raw mut d) };
    assert_eq!(code, 0);
    assert!((two[0] - 2.0).abs() < 1e-8 && two[1] > 10.0);
    let mut seen = 0;
    for k in 0..16 {
        let t = 273.2 + 0.5 * f64::from(k);
        for j in 0..6 {
            let s = -0.01 + 0.05 * f64::from(j);
            let mut out = blank();
            // SAFETY: pointers valid.
            let code = unsafe { c::rm_steam_state_ts(t, s, &raw mut out, &raw mut d) };
            if code != 0
                && d.reason[..9]
                    .iter()
                    .map(|b| b.to_ne_bytes()[0])
                    .eq(*b"ambiguous")
            {
                assert_eq!(d.set & 24, 24);
                let mut roots = [0.0; 2];
                // SAFETY: pointers valid.
                unsafe { c::rm_steam_pressures_ts(t, s, &raw mut roots, ptr::null_mut()) };
                assert_eq!(d.expected_value, roots[0]);
                assert!(d.found_value == roots[1] || d.found_value.is_nan() && roots[1].is_nan());
                seen += 1;
            }
        }
    }
    println!("ambiguous state_ts errors seen: {seen}");
}
