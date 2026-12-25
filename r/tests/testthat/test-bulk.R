# Given a column, when the bulk call runs, then each row agrees with the plain call.
sat_t <- c(300, 400, 500)

test_that("good rows agree with the plain call", {
  out <- steam_bulk("saturation_pressure", sat_t)
  expect_equal(out$status, c(0L, 0L, 0L))
  expect_identical(out$value, vapply(sat_t, saturation_pressure, numeric(1)))
})

test_that("a failed row in R gives NA and a status code, first and last position", {
  t <- c(-1, 300, 450, 700)
  out <- steam_bulk("saturation_pressure", t)
  expect_equal(out$status, c(1L, 0L, 0L, 2L))
  expect_true(is.na(out$value[1]) && is.na(out$value[4]))
  expect_false(anyNA(out$value[2:3]))
  expect_identical(out$value[2], saturation_pressure(300))
})

test_that("one library call for 1000 rows", {
  before <- steam_bulk_calls()
  out <- steam_bulk("saturation_pressure", seq(280, 640, length.out = 1000))
  expect_equal(steam_bulk_calls() - before, 1L)
  expect_equal(nrow(out), 1000L)
})

test_that("a constant input applies to each row", {
  rho <- c(900, 950, 1000)
  out <- steam_bulk("viscosity", rho, 400)
  expect_identical(out$value, vapply(rho, function(r) viscosity(r, 400), numeric(1)))
})

test_that("edge lengths follow the C rule", {
  expect_equal(nrow(steam_bulk("saturation_pressure", numeric(0))), 0L)
  expect_equal(nrow(steam_bulk("viscosity", numeric(0), 400)), 0L)
  one <- steam_bulk("saturation_pressure", 300)
  expect_equal(one$status, 0L)
  err <- tryCatch(steam_bulk("viscosity", c(900, 950, 1000), c(400, 500)),
                  ricemathsteam_error = function(e) e)
  expect_s3_class(err, "ricemathsteam_error")
  expect_equal(err$status, -3L)
})
