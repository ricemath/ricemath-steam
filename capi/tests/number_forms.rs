//! Number-form coverage and invalid exact inputs at the C boundary.
use ricemath_steam_capi::*;
use std::ptr;

#[test]
fn rounded_forms_refuse_lossy_integers_and_zero_denominators() {
    let mut out = -1.0;
    // SAFETY: each output is valid and detail is null.
    unsafe {
        assert_eq!(
            rm_steam_saturation_pressure_i64(9_007_199_254_740_993, &mut out, ptr::null_mut()),
            257
        );
        assert_eq!(
            rm_steam_saturation_pressure_ratio(
                RmRatio { num: 1, den: 0 },
                &mut out,
                ptr::null_mut()
            ),
            257
        );
        assert_eq!(
            rm_steam_saturation_pressure_ratio(
                RmRatio {
                    num: 9_007_199_254_740_993,
                    den: 1
                },
                &mut out,
                ptr::null_mut()
            ),
            257
        );
        assert_eq!(out, -1.0);
        assert_eq!(
            rm_steam_saturation_pressure_f32(f32::INFINITY, &mut 0.0, ptr::null_mut()),
            257
        );
    }
}
