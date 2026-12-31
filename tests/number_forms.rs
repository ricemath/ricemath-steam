//! The exact input numbers through the public types, and the tool that writes the `_f32` and `_ratio` forms.

#[path = "tool_present/mod.rs"]
mod tool_present;

use ricemath_steam::{ExactNumber, Fraction};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn an_integer_that_f64_cannot_hold_is_refused() {
    let limit = 9_007_199_254_740_992_i64; // 2^53
    assert_eq!(limit.to_f64(), Some(9_007_199_254_740_992.0));
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

fn tool(root: &Path, args: &[&str]) -> (bool, String) {
    let path = root.join("tools/gen_number_forms.py");
    let run = Command::new("python3")
        .arg("-I")
        .arg(path)
        .args(args)
        .output()
        .unwrap();
    let text = [run.stdout, run.stderr].concat();
    (run.status.success(), String::from_utf8(text).unwrap())
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir() || !tool_present::tool_present("python3", "--version") {
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    let _ = fs::remove_dir_all(&root);
    for folder in ["src", "tools"] {
        fs::create_dir_all(root.join(folder)).unwrap();
    }
    let script = "tools/gen_number_forms.py";
    fs::copy(here.join(script), root.join(script)).unwrap();
    let source = root.join("src/a.rs");
    let one =
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n";
    fs::write(&source, one).unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );

    let text = fs::read_to_string(&source).unwrap();
    fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
    fs::remove_dir_all(&root).unwrap();
}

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
