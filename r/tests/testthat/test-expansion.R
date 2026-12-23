# Given the reference files of tests/data, when each added function runs, then it agrees with
# them at the tolerance of the Rust test; one invalid input gives the error of this language.
root <- normalizePath(file.path(testthat::test_path(), "..", "..", ".."), mustWork = FALSE)
data_rows <- function(name) {
  path <- file.path(root, "tests", "data", name)
  skip_if_not(file.exists(path), "reference data not in this tree")
  lines <- readLines(path)
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")][-1]
  strsplit(lines, "\t", fixed = TRUE)
}

test_that("thermal_conductivity_rho_t agrees with the generator rows", {
  n <- 0L
  for (f in data_rows("conductivity_critical.tsv")) {
    if (f[1] != "thermal_conductivity_rho_t" || f[4] != "-") next
    got <- thermal_conductivity_rho_t(as.numeric(f[2]), as.numeric(f[3]))
    expect_lte(abs(got - as.numeric(f[5])), as.numeric(f[6]) * abs(as.numeric(f[5])))
    n <- n + 1L
  }
  expect_gt(n, 0L)
})

test_that("region2_metastable agrees with the generator rows", {
  n <- 0L
  for (f in data_rows("region2_metastable.tsv")) {
    if (f[4] != "-") next
    field <- strsplit(f[1], ".", fixed = TRUE)[[1]][2]
    got <- region2_metastable(as.numeric(f[2]), as.numeric(f[3]))[[field]]
    expect_lte(abs(got - as.numeric(f[5])),
               as.numeric(f[7]) * .Machine$double.eps * as.numeric(f[6]))
    n <- n + 1L
  }
  expect_gt(n, 0L)
})

test_that("dielectric_constant agrees with Table 4 of the release", {
  path <- file.path(root, "tests", "dielectric.rs")
  skip_if_not(file.exists(path), "Rust test not in this tree")
  text <- paste(readLines(path), collapse = "\n")
  block <- strsplit(strsplit(text, "const TABLE4", fixed = TRUE)[[1]][2], "];", fixed = TRUE)[[1]][1]
  m <- regmatches(block, gregexpr("\\(\\s*[0-9._]+,\\s*[0-9._]+,\\s*[0-9._]+\\s*\\)", block))[[1]]
  expect_length(m, 10L)
  for (row in m) {
    v <- as.numeric(gsub("_", "", strsplit(gsub("[() ]", "", row), ",")[[1]]))
    expect_lte(abs(dielectric_constant(v[1], v[2] * 18.015268) - v[3]), 3e-5)
  }
})

test_that("refractive_index is 1 in a vacuum and the f32 form is close", {
  expect_lt(abs(refractive_index(300, 0, 0.589) - 1), 1e-15)
  expect_equal(refractive_index_f32(300, 997, 0.589), refractive_index(300, 997, 0.589),
               tolerance = 1e-6)
  n <- refractive_index(state_pt(1, 293.15)[["t"]], state_pt(1, 293.15)[["rho"]], 0.589)
  expect_lt(abs(n - 1.3330), 1e-3)
})

test_that("an invalid input gives a ricemathsteam_error that names the argument", {
  err <- tryCatch(refractive_index(300, 1000, 0.1), ricemathsteam_error = function(e) e)
  expect_s3_class(err, "ricemathsteam_error")
  expect_equal(err$kind, "out_of_range")
  expect_equal(err$field, "wavelength")
  expect_error(thermal_conductivity_rho_t(-1, 300), class = "ricemathsteam_error")
  expect_error(dielectric_constant(100, 1000), class = "ricemathsteam_error")
  expect_error(region2_metastable(1, NaN), class = "ricemathsteam_error")
})
