//! Number-form coverage and invalid exact inputs at the C boundary.
use core::ptr;
use ricemath_steam_capi::*;

#[test]
fn rounded_forms_refuse_lossy_integers_and_zero_denominators() {
    let mut out = -1.0;
    // SAFETY: output is valid and detail is null.
    let code = unsafe {
        rm_steam_saturation_pressure_i64(9_007_199_254_740_993, &raw mut out, ptr::null_mut())
    };
    assert_eq!(code, 257);
    // SAFETY: output is valid and detail is null.
    let code = unsafe {
        rm_steam_saturation_pressure_ratio(
            RmRatio { num: 1, den: 0 },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 257);
    // SAFETY: output is valid and detail is null.
    let code = unsafe {
        rm_steam_saturation_pressure_ratio(
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1,
            },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 257);
    assert_eq!(out, -1.0);
    let above = <f32 as ricemath_steam::Float>::from_f64(f64::MAX);
    assert!(above.is_infinite());
    // SAFETY: output is valid and detail is null.
    let code = unsafe { rm_steam_saturation_pressure_f32(above, &mut 0.0, ptr::null_mut()) };
    assert_eq!(code, 257);
}

#[test]
fn every_index_form_is_exported_or_explained_on_the_page() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let Ok(index) = std::fs::read_to_string(root.join("docs/number-forms.tsv")) else {
        return; // The standalone C package does not include the repository's index.
    };
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_steam.h")).unwrap();
    let page = std::fs::read_to_string(root.join("docs/c-api.md")).unwrap();
    for row in index.lines().skip(1) {
        let cells: Vec<_> = row.split('\t').collect();
        for (column, suffix) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if cells[column] == "-" {
                continue;
            }
            let name = format!("rm_steam_{}_{suffix}(", cells[1]);
            assert!(
                header.contains(&name) || page.contains(&format!("`{}`: ", cells[1])),
                "missing form {name}"
            );
        }
    }
}

#[test]
fn conversion_errors_write_complete_details_and_null_out_takes_priority() {
    let mut out = -1.0;
    let mut detail = core::mem::MaybeUninit::<RmSteamErrorDetail>::uninit();
    // SAFETY: output/detail pointers are aligned, valid, and disjoint.
    let code = unsafe {
        rm_steam_viscosity_ratio(
            RmRatio { num: 0, den: 1 },
            RmRatio { num: 1, den: 0 },
            &raw mut out,
            detail.as_mut_ptr(),
        )
    };
    assert_eq!(code, 513);
    // SAFETY: the call wrote complete error details.
    let detail = unsafe { detail.assume_init() };
    assert_eq!(detail.code, code);
    assert_eq!(detail.set, 0);
    assert_eq!(u8::try_from(detail.field[0]).unwrap(), b't');
    assert_eq!(out, -1.0);
    // SAFETY: null pointers are allowed and produce the documented error.
    let code = unsafe {
        rm_steam_viscosity_i64(9_007_199_254_740_993, 300, ptr::null_mut(), ptr::null_mut())
    };
    assert_eq!(code, 772);
    // SAFETY: output is valid and detail is null.
    let code = unsafe {
        rm_steam_saturation_pressure_ratio(
            RmRatio { num: -600, den: -2 },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
}

#[test]
fn ratio_abi_and_signed_extremes_are_well_defined() {
    assert_eq!(
        core::mem::size_of::<RmRatio>(),
        2 * core::mem::size_of::<i64>()
    );
    assert_eq!(
        core::mem::align_of::<RmRatio>(),
        core::mem::align_of::<i64>()
    );
    let mut out = -1.0;
    // SAFETY: output is valid and detail is null.
    let code = unsafe {
        rm_steam_saturation_pressure_ratio(
            RmRatio {
                num: i64::MIN,
                den: -1,
            },
            &raw mut out,
            ptr::null_mut(),
        )
    };
    // 2^63 is representable by f64; this is a temperature-range error, not a conversion error.
    assert_eq!(code, 258);
    assert_eq!(out, -1.0);
}
