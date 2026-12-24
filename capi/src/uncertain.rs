//! Optional uncertainty part of the C interface (header `ricemath_steam_uncertain.h`).
//! The plain header does not declare anything from this module.

use core::ffi::{CStr, c_char};

/// Status kind: a standard deviation is negative or NaN.
pub const RM_STEAM_INVALID_STD_DEV: i32 = 7;
/// Status kind: the call has no uncertain form.
pub const RM_STEAM_UNCERTAIN_UNSUPPORTED: i32 = 8;
/// Note kind: an input is near a validity limit.
pub const RM_STEAM_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the result is unavailable (value and `std_dev` are NaN).
pub const RM_STEAM_NOTE_UNAVAILABLE: i32 = 2;

/// Frozen layout of `rm_measured`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmMeasured {
    /// Value.
    pub value: f64,
    /// Standard deviation.
    pub std_dev: f64,
}

/// Frozen layout of `rm_measured_out`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmMeasuredOut {
    /// Value.
    pub value: f64,
    /// Standard deviation.
    pub std_dev: f64,
    /// Note: 0 or kind + 256 * (input position + 1).
    pub note: i32,
}

/// Frozen layout of `rm_measured_f32`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmMeasuredF32 {
    /// Value.
    pub value: f32,
    /// Standard deviation.
    pub std_dev: f32,
}

/// Frozen layout of `rm_measured_out_f32`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RmMeasuredOutF32 {
    /// Value.
    pub value: f32,
    /// Standard deviation.
    pub std_dev: f32,
    /// Note: 0 or kind + 256 * (input position + 1).
    pub note: i32,
}

fn note_cstr(note: i32) -> &'static CStr {
    if note == 0 {
        return c"no note";
    }
    let kind = note & 255;
    let position = note >> 8;
    if position == 0 {
        return match kind {
            1 => c"near_limit: no named input",
            2 => c"unavailable: no named input",
            _ => c"unknown note",
        };
    }
    match (kind, position) {
        (1, 1) => c"near_limit: input position 0",
        (1, 2) => c"near_limit: input position 1",
        (1, 3) => c"near_limit: input position 2",
        (1, 4) => c"near_limit: input position 3",
        (1, 5) => c"near_limit: input position 4",
        (1, 6) => c"near_limit: input position 5",
        (1, 7) => c"near_limit: input position 6",
        (1, 8) => c"near_limit: input position 7",
        (1, _) => c"near_limit: input position beyond 7",
        (2, 1) => c"unavailable: input position 0",
        (2, 2) => c"unavailable: input position 1",
        (2, 3) => c"unavailable: input position 2",
        (2, 4) => c"unavailable: input position 3",
        (2, 5) => c"unavailable: input position 4",
        (2, 6) => c"unavailable: input position 5",
        (2, 7) => c"unavailable: input position 6",
        (2, 8) => c"unavailable: input position 7",
        (2, _) => c"unavailable: input position beyond 7",
        _ => c"unknown note",
    }
}

/// A static text for a note: 0 is "no note"; else kind and zero-based input position.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_note_text(note: i32) -> *const c_char {
    note_cstr(note).as_ptr()
}
