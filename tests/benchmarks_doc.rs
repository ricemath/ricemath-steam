//! The benchmark document keeps its table format, and the README explains the feature `simd`.

const DOC: &str = include_str!("../docs/benchmarks.md");
const README: &str = include_str!("../README.md");

const FUNCTIONS: [&str; 4] = [
    "b23_pressure_batch",
    "b23_temperature_batch",
    "saturation_pressure_batch",
    "saturation_temperature_batch",
];

#[test]
fn document_has_three_measurements_for_each_function_and_the_command() {
    // Given docs/benchmarks.md, when it is read, then each function has rows for 64, 1000 and 100000 elements.
    assert!(DOC.contains("cargo bench --offline --locked --features simd --bench batch"));
    assert!(DOC.contains(
        "| function | elements | scalar loop ns | batch scalar kernel ns | batch simd kernel ns |"
    ));
    for name in FUNCTIONS {
        for size in ["64", "1000", "100000"] {
            let prefix = ["| ", name, " | ", size, " | "].concat();
            let row = DOC.lines().find(|l| l.starts_with(&prefix));
            let row = row.unwrap_or_else(|| panic!("no row for {name} {size}"));
            let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 5, "{row}");
            for cell in cells.iter().skip(2) {
                assert!(cell.parse::<f64>().is_ok_and(|v| v > 0.0), "{row}");
            }
        }
    }
}

#[test]
fn readme_shows_the_feature_and_says_results_do_not_change() {
    // Given README.md, when it is read, then it shows the feature and says the bits are the same.
    assert!(README.contains("--features simd"));
    assert!(README.contains("same bits"));
    assert!(README.contains("docs/benchmarks.md"));
}
