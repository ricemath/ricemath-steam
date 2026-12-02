//! Stateless C interface of `ricemath-steam`.
//!
//! Each function returns a status code and writes its output only on status 0. There is no error
//! record, no thread-local and no allocation. Returned strings are static.

#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;

use ricemath_steam::{Error, State};

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Status: success.
pub const RM_STEAM_OK: i32 = 0;
/// Status kind: an argument is not valid (`Error::InvalidInput`).
pub const RM_STEAM_INVALID_INPUT: i32 = 1;
/// Status kind: an argument is outside the range (`Error::OutOfRange`).
pub const RM_STEAM_OUT_OF_RANGE: i32 = 2;
/// Status kind: no value (`Error::NoValue`).
pub const RM_STEAM_NO_VALUE: i32 = 3;
/// Status kind: the output pointer is null.
pub const RM_STEAM_NULL_POINTER: i32 = 4;
/// Status kind: the core function panicked.
pub const RM_STEAM_PANIC: i32 = 5;
/// Status kind: an error variant that this version does not know.
pub const RM_STEAM_UNKNOWN_ERROR: i32 = 6;

/// A state of water or steam (plain C struct).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmSteamState<T> {
    /// Pressure, `MPa`.
    pub p: T,
    /// Temperature, K.
    pub t: T,
    /// Density, kg/m^3.
    pub rho: T,
    /// Specific volume, m^3/kg.
    pub v: T,
    /// Specific internal energy, kJ/kg.
    pub u: T,
    /// Specific enthalpy, kJ/kg.
    pub h: T,
    /// Specific entropy, kJ/(kg K).
    pub s: T,
    /// Specific isobaric heat capacity, kJ/(kg K).
    pub cp: T,
    /// Specific isochoric heat capacity, kJ/(kg K).
    pub cv: T,
    /// Speed of sound, m/s.
    pub w: T,
}

/// The status code of an error: `kind + 256 * (k + 1)`, `k` the 0-based position of the named
/// argument in `inputs`, or `kind` alone when the error names no argument.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_STEAM_INVALID_INPUT, Some(*name)),
        Error::OutOfRange { name, .. } => (RM_STEAM_OUT_OF_RANGE, Some(*name)),
        Error::NoValue { .. } => (RM_STEAM_NO_VALUE, None),
        _ => (RM_STEAM_UNKNOWN_ERROR, None),
    };
    match name.and_then(|n| inputs.iter().position(|i| *i == n)) {
        Some(k) => kind + 256 * (i32::try_from(k).unwrap_or(0) + 1),
        None => kind,
    }
}

/// Copies a core state into the C struct, field by field.
#[must_use]
pub fn state_of<T: ricemath_steam::Float>(s: &State<T>) -> RmSteamState<T> {
    RmSteamState {
        p: s.p,
        t: s.t,
        rho: s.rho,
        v: s.v,
        u: s.u,
        h: s.h,
        s: s.s,
        cp: s.cp,
        cv: s.cv,
        w: s.w,
    }
}

/// Runs a core call and writes its state to `out` on success.
///
/// # Safety
/// `out` is null or valid for a write of one `RmSteamState<T>`.
unsafe fn run<T: ricemath_steam::Float>(
    inputs: &[&str],
    out: *mut RmSteamState<T>,
    call: impl FnOnce() -> Result<State<T>, Error>,
) -> i32 {
    if out.is_null() {
        return RM_STEAM_NULL_POINTER + 256 * (i32::try_from(inputs.len()).unwrap_or(0) + 1);
    }
    #[cfg(feature = "std")]
    let result = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(call)) {
        Ok(r) => r,
        Err(_) => return RM_STEAM_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let result = call();
    match result {
        Ok(s) => {
            let v = state_of(&s);
            // SAFETY: `out` is not null and the caller guarantees it is valid for one write.
            unsafe { out.write(v) };
            RM_STEAM_OK
        }
        Err(e) => error_code(&e, inputs),
    }
}

macro_rules! state2 {
    ($doc:literal, $f64n:ident, $f32n:ident, $core:path, $a:ident, $b:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or valid for a write of one state.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64n($a: f64, $b: f64, out: *mut RmSteamState<f64>) -> i32 {
            // SAFETY: the caller upholds the contract of `out`.
            unsafe { run(&[stringify!($a), stringify!($b)], out, || $core($a, $b)) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or valid for a write of one state.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32n($a: f32, $b: f32, out: *mut RmSteamState<f32>) -> i32 {
            // SAFETY: the caller upholds the contract of `out`.
            unsafe { run(&[stringify!($a), stringify!($b)], out, || $core($a, $b)) }
        }
    };
}

macro_rules! state1 {
    ($doc:literal, $f64n:ident, $f32n:ident, $core:path, $a:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or valid for a write of one state.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f64n($a: f64, out: *mut RmSteamState<f64>) -> i32 {
            // SAFETY: the caller upholds the contract of `out`.
            unsafe { run(&[stringify!($a)], out, || $core($a)) }
        }
        #[doc = $doc]
        ///
        /// # Safety
        /// `out` is null or valid for a write of one state.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f32n($a: f32, out: *mut RmSteamState<f32>) -> i32 {
            // SAFETY: the caller upholds the contract of `out`.
            unsafe { run(&[stringify!($a)], out, || $core($a)) }
        }
    };
}

state2!(
    "Region 1 state at pressure `p` (MPa) and temperature `t` (K).",
    rm_steam_region1,
    rm_steam_region1_f32,
    ricemath_steam::region1::region1,
    p,
    t
);
state2!(
    "Region 2 state at pressure `p` (MPa) and temperature `t` (K).",
    rm_steam_region2,
    rm_steam_region2_f32,
    ricemath_steam::region2::region2,
    p,
    t
);
state2!(
    "Region 3 state at density `rho` (kg/m^3) and temperature `t` (K).",
    rm_steam_region3,
    rm_steam_region3_f32,
    ricemath_steam::region3::region3,
    rho,
    t
);
state2!(
    "Region 5 state at pressure `p` (MPa) and temperature `t` (K).",
    rm_steam_region5,
    rm_steam_region5_f32,
    ricemath_steam::region5::region5,
    p,
    t
);
state2!(
    "State at pressure `p` (MPa) and temperature `t` (K), region chosen by the library.",
    rm_steam_state_pt,
    rm_steam_state_pt_f32,
    ricemath_steam::select::state_pt,
    p,
    t
);
state1!(
    "Saturated liquid state at temperature `t` (K).",
    rm_steam_saturated_liquid,
    rm_steam_saturated_liquid_f32,
    ricemath_steam::select::saturated_liquid,
    t
);
state1!(
    "Saturated vapor state at temperature `t` (K).",
    rm_steam_saturated_vapor,
    rm_steam_saturated_vapor_f32,
    ricemath_steam::select::saturated_vapor,
    t
);

/// The kind of a status code (`code & 255`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_error_kind(code: i32) -> i32 {
    code & 255
}

/// The static name of the kind of a status code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"out_of_range",
        3 => c"no_value",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

const VERSION_LEN: usize = ricemath_steam::VERSION.len() + 1;
static VERSION_BYTES: [u8; VERSION_LEN] = {
    let src = ricemath_steam::VERSION.as_bytes();
    let mut a = [0u8; VERSION_LEN];
    let mut i = 0;
    while i < src.len() {
        a[i] = src[i];
        i += 1;
    }
    a
};

/// The library version as a static string with a 0 byte at its end.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_version() -> *const c_char {
    VERSION_BYTES.as_ptr().cast()
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;
    use core::mem::{align_of, offset_of, size_of};

    fn same<T: ricemath_steam::Float + PartialEq>(
        a: &RmSteamState<T>,
        b: &State<T>,
        bits: fn(T) -> u64,
    ) {
        let e = state_of(b);
        let pairs = [
            (a.p, e.p),
            (a.t, e.t),
            (a.rho, e.rho),
            (a.v, e.v),
            (a.u, e.u),
            (a.h, e.h),
            (a.s, e.s),
            (a.cp, e.cp),
            (a.cv, e.cv),
            (a.w, e.w),
        ];
        for (x, y) in pairs {
            assert_eq!(bits(x), bits(y));
        }
    }

    macro_rules! suite {
        ($m:ident, $T:ty, $sfx:literal, $bits:expr, $r1:ident, $r2:ident, $r3:ident, $r5:ident, $pt:ident, $sl:ident, $sv:ident) => {
            mod $m {
                use super::*;
                type T = $T;
                const NAN: T = T::NAN;

                fn marker() -> RmSteamState<T> {
                    RmSteamState {
                        p: 7.0,
                        t: 7.0,
                        rho: 7.0,
                        v: 7.0,
                        u: 7.0,
                        h: 7.0,
                        s: 7.0,
                        cp: 7.0,
                        cv: 7.0,
                        w: 7.0,
                    }
                }

                fn two(
                    f: unsafe extern "C" fn(T, T, *mut RmSteamState<T>) -> i32,
                    c: fn(T, T) -> Result<State<T>, Error>,
                    a: T,
                    b: T,
                ) {
                    let mut o = marker();
                    // SAFETY: `o` is a valid output.
                    assert_eq!(unsafe { f(a, b, &raw mut o) }, 0);
                    same(&o, &c(a, b).unwrap(), $bits);
                }

                fn one(
                    f: unsafe extern "C" fn(T, *mut RmSteamState<T>) -> i32,
                    c: fn(T) -> Result<State<T>, Error>,
                    a: T,
                ) {
                    let mut o = marker();
                    // SAFETY: `o` is a valid output.
                    assert_eq!(unsafe { f(a, &raw mut o) }, 0);
                    same(&o, &c(a).unwrap(), $bits);
                }

                fn fails2(
                    f: unsafe extern "C" fn(T, T, *mut RmSteamState<T>) -> i32,
                    a: T,
                    b: T,
                    code: i32,
                ) {
                    let mut o = marker();
                    // SAFETY: `o` is a valid output.
                    assert_eq!(unsafe { f(a, b, &raw mut o) }, code);
                    assert_eq!(o, marker());
                }

                #[test]
                fn values() {
                    two($r1, ricemath_steam::region1::region1::<T>, 3.0, 300.0);
                    two($r1, ricemath_steam::region1::region1::<T>, 80.0, 500.0);
                    two($r2, ricemath_steam::region2::region2::<T>, 0.0035, 300.0);
                    two($r2, ricemath_steam::region2::region2::<T>, 30.0, 700.0);
                    two($r3, ricemath_steam::region3::region3::<T>, 500.0, 650.0);
                    two($r5, ricemath_steam::region5::region5::<T>, 30.0, 1500.0);
                    two($pt, ricemath_steam::select::state_pt::<T>, 3.0, 300.0);
                    two($pt, ricemath_steam::select::state_pt::<T>, 30.0, 1500.0);
                    for t in [300.0, 600.0] {
                        one($sl, ricemath_steam::select::saturated_liquid::<T>, t);
                        one($sv, ricemath_steam::select::saturated_vapor::<T>, t);
                    }
                }

                #[test]
                fn errors() {
                    fails2($r1, -1.0, 300.0, 1 + 256);
                    fails2($r1, 3.0, NAN, 1 + 256 * 2);
                    fails2($r1, 3.0, 700.0, 2 + 256 * 2);
                    fails2($r5, 60.0, 1500.0, 2 + 256);
                    fails2($pt, 50.0, 700.0, 2 + 256);
                    let mut o = marker();
                    // SAFETY: `o` is a valid output.
                    assert_eq!(unsafe { $sl(650.0, &raw mut o) }, 2 + 256);
                    assert_eq!(o, marker());
                }

                #[test]
                fn null_out() {
                    // SAFETY: a null output is allowed.
                    assert_eq!(
                        unsafe { $r1(3.0, 300.0, core::ptr::null_mut()) },
                        4 + 256 * 3
                    );
                    // SAFETY: a null output is allowed.
                    assert_eq!(unsafe { $sl(300.0, core::ptr::null_mut()) }, 4 + 256 * 2);
                }
            }
        };
    }

    suite!(
        f64s,
        f64,
        "",
        f64::to_bits,
        rm_steam_region1,
        rm_steam_region2,
        rm_steam_region3,
        rm_steam_region5,
        rm_steam_state_pt,
        rm_steam_saturated_liquid,
        rm_steam_saturated_vapor
    );
    suite!(
        f32s,
        f32,
        "_f32",
        |x: f32| u64::from(x.to_bits()),
        rm_steam_region1_f32,
        rm_steam_region2_f32,
        rm_steam_region3_f32,
        rm_steam_region5_f32,
        rm_steam_state_pt_f32,
        rm_steam_saturated_liquid_f32,
        rm_steam_saturated_vapor_f32
    );

    #[test]
    fn codes() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["p", "t"]), 3);
        assert_eq!(
            error_code(
                &Error::OutOfRange {
                    name: "q",
                    reason: "r"
                },
                &["p", "t"]
            ),
            2
        );
        assert_eq!(
            error_code(
                &Error::OutOfRange {
                    name: "t",
                    reason: "r"
                },
                &["p", "t"]
            ),
            2 + 512
        );
    }

    #[test]
    fn kinds() {
        let names = [
            "ok",
            "invalid_input",
            "out_of_range",
            "no_value",
            "null_pointer",
            "panic",
            "unknown_error",
        ];
        for (k, n) in names.iter().enumerate() {
            let c = i32::try_from(k).unwrap();
            assert_eq!(rm_steam_error_kind(c), c);
            // SAFETY: the pointer is a static C string.
            assert_eq!(
                unsafe { CStr::from_ptr(rm_steam_error_kind_name(c)) }
                    .to_str()
                    .unwrap(),
                *n
            );
        }
        // SAFETY: the pointer is a static C string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_steam_error_kind_name(2 + 512)) }
                .to_str()
                .unwrap(),
            "out_of_range"
        );
        // SAFETY: the pointer is a static C string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_steam_error_kind_name(99)) }
                .to_str()
                .unwrap(),
            "unknown"
        );
        // SAFETY: the pointer is a static C string.
        assert_eq!(
            unsafe { CStr::from_ptr(rm_steam_version()) }
                .to_str()
                .unwrap(),
            ricemath_steam::VERSION
        );
    }

    #[test]
    fn layout() {
        assert_eq!(
            (
                size_of::<RmSteamState<f64>>(),
                align_of::<RmSteamState<f64>>()
            ),
            (80, 8)
        );
        assert_eq!(
            (
                offset_of!(RmSteamState<f64>, p),
                offset_of!(RmSteamState<f64>, t),
                offset_of!(RmSteamState<f64>, rho)
            ),
            (0, 8, 16)
        );
        assert_eq!(
            (
                offset_of!(RmSteamState<f64>, v),
                offset_of!(RmSteamState<f64>, u),
                offset_of!(RmSteamState<f64>, h)
            ),
            (24, 32, 40)
        );
        assert_eq!(
            (
                offset_of!(RmSteamState<f64>, s),
                offset_of!(RmSteamState<f64>, cp),
                offset_of!(RmSteamState<f64>, cv)
            ),
            (48, 56, 64)
        );
        assert_eq!(offset_of!(RmSteamState<f64>, w), 72);
        assert_eq!(
            (
                size_of::<RmSteamState<f32>>(),
                align_of::<RmSteamState<f32>>()
            ),
            (40, 4)
        );
        assert_eq!(offset_of!(RmSteamState<f32>, w), 36);
    }
}
