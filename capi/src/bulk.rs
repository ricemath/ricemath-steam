//! The bulk exports: one call for a whole column of rows, and the name-to-id function.
//!
//! Each row uses the plain function of the same name; the sources of that function are the sources
//! of the row (see the `# References` of `ricemath_steam::bulk` and of the plain function).

use core::ffi::{CStr, c_char};

use ricemath_steam::bulk::{CallError, FUNCTIONS, call_batch, find};

/// Result of `rm_steam_call_batch`: the call is done; read `row_status` for each row.
pub const RM_STEAM_BULK_OK: i32 = 0;
/// Result of `rm_steam_call_batch`: the function id is unknown. Nothing is written.
pub const RM_STEAM_BULK_UNKNOWN_FUNCTION: i32 = -1;
/// Result of `rm_steam_call_batch` and `rm_steam_function_id`: a pointer is null (the name is null
/// or not valid text). Nothing is written.
pub const RM_STEAM_BULK_NULL_POINTER: i32 = -2;
/// Result of `rm_steam_call_batch`: an input length is not `rows` and not 1. Nothing is written.
pub const RM_STEAM_BULK_LENGTH_MISMATCH: i32 = -3;
/// Result of `rm_steam_function_id`: the name is not in the table.
pub const RM_STEAM_BULK_UNKNOWN_NAME: i32 = -4;

const MAX_IN: usize = 3;
const MAX_OUT: usize = 10;

/// Returns the id of the function with this name, or `RM_STEAM_BULK_UNKNOWN_NAME` (-4).
///
/// A null pointer gives `RM_STEAM_BULK_NULL_POINTER` (-2).
///
/// # Safety
/// `name` is null or points to a NUL-terminated string that is valid for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_function_id(name: *const c_char) -> i32 {
    if name.is_null() {
        return RM_STEAM_BULK_NULL_POINTER;
    }
    // SAFETY: `name` is not null and is a NUL-terminated string by the contract.
    let text = unsafe { CStr::from_ptr(name) };
    match text.to_str().ok().and_then(find) {
        Some(f) => i32::from(f.id),
        None => RM_STEAM_BULK_UNKNOWN_NAME,
    }
}

/// The number of functions in the table. The ids are `0` to this number minus 1.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_function_count() -> i32 {
    i32::try_from(FUNCTIONS.len()).unwrap_or(i32::MAX)
}

/// # Safety
/// `p` is valid for `len` reads at index `k`, as the caller of the export promises.
unsafe fn input_at<'a>(p: *const *const f64, lens: *const usize, k: usize) -> Option<&'a [f64]> {
    // SAFETY: `lens` has one entry for each input of the function.
    let len = unsafe { *lens.wrapping_add(k) };
    // SAFETY: `p` has one pointer for each input of the function.
    let data = unsafe { *p.wrapping_add(k) };
    if len == 0 {
        return Some(&[]);
    }
    if data.is_null() {
        return None;
    }
    // SAFETY: `data` is not null and holds `len` doubles by the contract.
    Some(unsafe { core::slice::from_raw_parts(data, len) })
}

/// # Safety
/// `p` has one pointer for output `k`, valid for `rows` writes.
unsafe fn output_at<'a>(p: *const *mut f64, k: usize, rows: usize) -> Option<&'a mut [f64]> {
    // SAFETY: `p` has one pointer for each output of the function.
    let data = unsafe { *p.wrapping_add(k) };
    if rows == 0 {
        return Some(&mut []);
    }
    if data.is_null() {
        return None;
    }
    // SAFETY: `data` is not null and holds `rows` doubles by the contract.
    Some(unsafe { core::slice::from_raw_parts_mut(data, rows) })
}

/// Runs the function `function` on `rows` rows.
///
/// `inputs` is an array of one pointer for each input of the function and `input_lens` an array of
/// their lengths; each length is `rows` or 1 (a length of 1 is used for every row). `outputs` is an
/// array of one pointer for each result, each with room for `rows` doubles. `row_status` has room
/// for `rows` codes (0 is good; 1, 2, 3 as in `ricemath_steam::bulk::STATUS_CODES`). A bad row has
/// NaN results and a non-zero status. Each row uses the plain function; its sources are in the
/// `# References` of that function.
///
/// Returns 0, or a negative value (`RM_STEAM_BULK_UNKNOWN_FUNCTION`, `RM_STEAM_BULK_NULL_POINTER`,
/// `RM_STEAM_BULK_LENGTH_MISMATCH`). An error of the call is found before a value is written.
///
/// # Safety
/// The arrays have the sizes above and every pointer in them is valid for the call. Output arrays
/// must not overlap each other or the inputs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_call_batch(
    function: i32,
    rows: usize,
    inputs: *const *const f64,
    input_lens: *const usize,
    outputs: *const *mut f64,
    row_status: *mut i32,
) -> i32 {
    let Some(f) = u16::try_from(function)
        .ok()
        .and_then(|id| FUNCTIONS.get(usize::from(id)))
    else {
        return RM_STEAM_BULK_UNKNOWN_FUNCTION;
    };
    let (n_in, n_out) = (f.inputs.len().min(MAX_IN), f.outputs.len().min(MAX_OUT));
    if inputs.is_null()
        || input_lens.is_null()
        || outputs.is_null()
        || (rows > 0 && row_status.is_null())
    {
        return RM_STEAM_BULK_NULL_POINTER;
    }
    let mut ins: [&[f64]; MAX_IN] = [&[]; MAX_IN];
    for (k, slot) in ins.iter_mut().enumerate().take(n_in) {
        // SAFETY: the arrays have one entry for each input by the contract.
        match unsafe { input_at(inputs, input_lens, k) } {
            Some(s) => *slot = s,
            None => return RM_STEAM_BULK_NULL_POINTER,
        }
    }
    let mut outs: [&mut [f64]; MAX_OUT] = core::array::from_fn(|_| &mut [][..]);
    for (k, slot) in outs.iter_mut().enumerate().take(n_out) {
        // SAFETY: the array has one entry for each output by the contract.
        match unsafe { output_at(outputs, k, rows) } {
            Some(s) => *slot = s,
            None => return RM_STEAM_BULK_NULL_POINTER,
        }
    }
    let status: &mut [i32] = if rows == 0 {
        &mut []
    } else {
        // SAFETY: `row_status` is not null and holds `rows` codes by the contract.
        unsafe { core::slice::from_raw_parts_mut(row_status, rows) }
    };
    let (Some(ins), Some(outs)) = (ins.get(..n_in), outs.get_mut(..n_out)) else {
        return RM_STEAM_BULK_NULL_POINTER;
    };
    match call_batch(f.id, ins, outs, status) {
        Ok(()) => RM_STEAM_BULK_OK,
        Err(CallError::UnknownFunction(_)) => RM_STEAM_BULK_UNKNOWN_FUNCTION,
        Err(_) => RM_STEAM_BULK_LENGTH_MISMATCH,
    }
}

/// Writes the number of inputs and the number of results of function `function`.
///
/// Returns 0, `RM_STEAM_BULK_UNKNOWN_FUNCTION` (nothing is written) or
/// `RM_STEAM_BULK_NULL_POINTER` (a pointer is null).
///
/// # Safety
/// `n_inputs` and `n_outputs` are null or valid for one write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_function_shape(
    function: i32,
    n_inputs: *mut usize,
    n_outputs: *mut usize,
) -> i32 {
    let Some(f) = u16::try_from(function)
        .ok()
        .and_then(|id| FUNCTIONS.get(usize::from(id)))
    else {
        return RM_STEAM_BULK_UNKNOWN_FUNCTION;
    };
    if n_inputs.is_null() || n_outputs.is_null() {
        return RM_STEAM_BULK_NULL_POINTER;
    }
    // SAFETY: `n_inputs` is not null and valid for one write by the contract.
    unsafe { *n_inputs = f.inputs.len() };
    // SAFETY: `n_outputs` is not null and valid for one write by the contract.
    unsafe { *n_outputs = f.outputs.len() };
    RM_STEAM_BULK_OK
}
