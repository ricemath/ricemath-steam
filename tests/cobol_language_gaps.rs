//! Given the requested COBOL functions, their documented CALLs or ABI reasons must exist.
use std::{fs, path::Path, process::Command};

const FUNCTIONS: &str = "call_batch call_batch_stats function_count function_id function_shape ionization_pkw ionization_pkw_pt ionization_pkw_saturated_liquid neutral_ph pressures_ts property property_text region1 region1_propagate region1_u region2 region2_propagate region2_u region5 region5_propagate region5_u saturation_pressure saturation_pressure_propagate saturation_pressure_u saturation_temperature saturation_temperature_propagate saturation_temperature_u state_hs state_pv state_px state_trho state_ts state_tv state_tx stats_merge summary_merge thermal_conductivity thermal_conductivity_propagate thermal_conductivity_u version";

#[test]
fn requested_cobol_calls_are_documented_or_have_an_abi_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("cobol").is_dir() || !root.join("tools").is_dir() {
        println!("COBOL repository files absent; skipping documentation check");
        return;
    }
    let page = fs::read_to_string(root.join("cobol/README.md")).expect("COBOL page");
    let coverage =
        fs::read_to_string(root.join("docs/language-coverage.md")).expect("language coverage");
    let gaps = fs::read_to_string(root.join("tools/language_gaps/cobol.txt"))
        .expect("remaining COBOL gaps");
    for name in FUNCTIONS.split_whitespace() {
        if name.ends_with("_u") {
            assert!(coverage.contains(&format!("| cobol | {name} |")), "{name}");
        } else {
            assert!(
                page.contains(&format!("CALL STATIC \"rm_steam_{name}\"")),
                "{name}"
            );
        }
        assert!(
            !gaps.lines().any(|line| line == name),
            "{name} still absent"
        );
    }
    let check = Command::new("python3")
        .args(["-I", "tools/check_language_functions.py"])
        .current_dir(root)
        .output()
        .expect("language checker");
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
}
