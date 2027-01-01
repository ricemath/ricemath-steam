//! The assigned number-form lists and their generated examples are complete.
use std::path::Path;
use std::process::Command;

#[test]
fn lists_have_no_unresolved_cells_and_match_generated_code() {
    // Given completed lists, when the generator checks them, then no form or example is unresolved.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() || !root.join("docs/number-forms").is_dir() {
        println!("number-form list check skipped in the unpacked crate");
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "tools/gen_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .expect("run number-form check");
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn inverse_examples_return_valid_results() {
    // Given literal inverse examples, when called, then they produce states rather than matching errors.
    use ricemath_steam::{region5, select, state_pairs};
    assert!(region5::region5_ph_ratio(1_i32, 5000_i64).is_ok());
    assert!(region5::region5_ps_ratio(1_u32, 9_u64).is_ok());
    assert!(select::state_ph_ratio(3_i32, 100_i64).is_ok());
    assert!(select::state_ps_ratio(3_u32, (1, 2)).is_ok());
    assert!(select::quality_ph_ratio((1, 10), 1500_i64).is_ok());
    assert!(select::quality_ps_ratio((1, 10), 4_i64).is_ok());
    assert!(state_pairs::pressures_ts_ratio(700_i32, 7_i64).is_ok());
    assert!(state_pairs::state_ts_ratio(700_i32, 7_i64).is_ok());
    assert!(state_pairs::state_tv_ratio(700_i32, (3, 10)).is_ok());
    assert!(state_pairs::state_trho_ratio(700_i32, 3_u64).is_ok());
    assert!(state_pairs::state_pv_ratio(1_i32, (3, 10)).is_ok());
    assert!(state_pairs::state_hs_ratio(3000_i32, 7_i64).is_ok());
}

#[test]
fn root_forms_accept_each_integer_width_and_exact_ratios() {
    // Given supported integer widths and a ratio, when called, then all agree with the plain function.
    use ricemath_steam::{b23_pressure, b23_pressure_ratio, saturation_pressure_ratio};
    let plain = b23_pressure(700.0_f64).unwrap().to_bits();
    for result in [
        b23_pressure_ratio(700_i32),
        b23_pressure_ratio(700_u32),
        b23_pressure_ratio(700_i64),
        b23_pressure_ratio(700_u64),
        b23_pressure_ratio((1400, 2)),
    ] {
        assert_eq!(result.unwrap().to_bits(), plain);
    }
    assert!(saturation_pressure_ratio((1, 0)).is_err());
    assert!(saturation_pressure_ratio(9_007_199_254_740_993_u64).is_err());
}
