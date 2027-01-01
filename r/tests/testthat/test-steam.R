# Given a valid input, when a function is called, then it gives the numbers of the C library.
test_that("state_pt gives a named state", {
  water <- state_pt(3.0, 300.0)
  expect_named(water, c("p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"))
  expect_equal(round(water[["rho"]], 3), 997.853)
  expect_equal(round(water[["h"]], 3), 115.331)
})

test_that("scalar, integer and vector results have the right shape", {
  expect_equal(round(saturation_temperature(1.0), 3), 453.036)
  expect_identical(region_of(3.0, 300.0), 1L)
  expect_length(wet_properties_px(1.0, 0.5), 4L)
  expect_length(thermal_coefficients_pt(3.0, 300.0), 3L)
  expect_match(steam_version(), "^[0-9]+[.][0-9]+")
})

test_that("a single precision function gives nearly the double precision result", {
  expect_equal(state_pt_f32(3.0, 300.0)[["rho"]], state_pt(3.0, 300.0)[["rho"]], tolerance = 1e-6)
})

# Given input the C library rejects, when a function is called, then the caller gets an
# R error and the process goes on.
test_that("a pressure that is too large raises an out_of_range error", {
  err <- tryCatch(state_pt(200.0, 300.0), ricemathsteam_error = function(e) e)
  expect_s3_class(err, "ricemathsteam_error")
  expect_equal(err$kind, "out_of_range")
  expect_equal(err$field, "p")
  expect_equal(err$position, 0L)
  expect_gt(err$status, 255L)
})

test_that("NaN raises an invalid_input error that names the argument", {
  err <- tryCatch(state_pt(3.0, NaN), ricemathsteam_error = function(e) e)
  expect_s3_class(err, "ricemathsteam_error")
  expect_equal(err$kind, "invalid_input")
  expect_equal(err$field, "t")
  expect_equal(err$position, 1L)
})

test_that("every function fails with an error, not a crash, on bad input", {
  for (name in getNamespaceExports("ricemathsteam")) {
    if (name %in% c("steam_version", "steam_bulk", "steam_bulk_calls", "steam_stats_merge")) next
    if (name == "function_count") {
      expect_type(function_count(), "integer")
      expect_gt(function_count(), 0L)
      next
    }
    fun <- get(name, envir = asNamespace("ricemathsteam"))
    n <- length(formals(fun))
    if (name %in% c("property", "property_text", "summary_merge")) {
      # Selectors and summaries validate identifiers/objects before the thermodynamic call.
      expect_error(do.call(fun, as.list(rep(NaN, n))))
    } else {
      expect_error(do.call(fun, as.list(rep(NaN, n))), class = "ricemathsteam_error")
    }
  }
})

test_that("a wrong argument type is an ordinary R error", {
  expect_error(state_pt("a", 300), "one number")
  expect_error(state_pt(1:2, 300), "one number")
  expect_error(state_pt(3))
  expect_equal(round(state_pt(3L, 300L)[["rho"]], 3), 997.853)
})
