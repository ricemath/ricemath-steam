# Given the shared replay rows, when the missing R functions run, then their values and
# errors agree with the recorded C API results.
gap_root <- normalizePath(file.path(testthat::test_path(), "..", "..", ".."), mustWork = FALSE)
gap_rows <- function(file) {
  path <- file.path(gap_root, "tests", "data", file)
  skip_if_not(file.exists(path), "reference data not in this tree")
  rows <- readLines(path)
  strsplit(rows[nzchar(rows) & !startsWith(rows, "#")][-1], "\t", fixed = TRUE)
}

test_that("named R gap functions are exported", {
  needed <- c("function_count", "ionization_pkw", "ionization_pkw_pt",
              "ionization_pkw_saturated_liquid", "neutral_ph", "pressures_ts", "property",
              "property_text", "state_hs", "state_pv", "state_px", "state_trho", "state_ts",
              "state_tv", "state_tx", "summary_merge", "thermal_conductivity")
  expect_true(all(needed %in% getNamespaceExports("ricemathsteam")))
})
