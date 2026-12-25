//! Coverage of the Ada select package: every public function of `src/select.rs` has an Ada
//! subprogram of the same name in `Generic_Select`, unless `NO_ADA` names it with a reason.

use std::fs;

/// Rust functions with no Ada form yet, each with its reason. Empty today.
const NO_ADA: [(&str, &str); 0] = [];

fn camel(name: &str) -> String {
    name.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("_")
}

#[test]
fn every_select_function_exists_in_ada_or_has_a_reason() {
    // Given src/select.rs, when each pub fn is looked up in the Ada spec, then it is there
    // or listed with a reason in NO_ADA.
    let root = env!("CARGO_MANIFEST_DIR");
    let rust = fs::read_to_string(format!("{root}/src/select.rs")).unwrap();
    let ada = fs::read_to_string(format!("{root}/ada/src/ricemath_steam-generic_select.ads"))
        .unwrap()
        .to_lowercase();
    let names: Vec<&str> = rust
        .lines()
        .filter_map(|l| l.strip_prefix("pub fn "))
        .filter_map(|l| l.split(['<', '(']).next())
        .collect();
    assert!(names.len() >= 10, "found {names:?}");
    let missing: Vec<String> = names
        .iter()
        .filter(|n| !NO_ADA.iter().any(|(x, why)| x == *n && !why.is_empty()))
        .map(|n| camel(n))
        .filter(|a| !ada.contains(&format!("function {} ", a.to_lowercase())))
        .collect();
    assert!(missing.is_empty(), "no Ada function for {missing:?}");
    for n in ["State_Ph", "State_Ps", "Thermal_Coefficients_Pt"] {
        assert!(ada.contains(&format!("function {} ", n.to_lowercase())));
    }
}
