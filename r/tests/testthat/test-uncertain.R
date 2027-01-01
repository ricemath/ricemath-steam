# Given uncertain S3 objects, when an existing function runs, then it propagates them through
# the C library. The small class below has linear arithmetic over named sources, so a shared
# source gives correlation. The accessors live in the global environment, as the package looks
# them up there.
make_u <- function(nominal, sources) structure(list(n = nominal, s = sources), class = c("test_u", "measured"))
assign("nominal_value", function(x) UseMethod("nominal_value"), envir = globalenv())
assign("nominal_value.test_u", function(x) x$n, envir = globalenv())
assign("std_dev", function(x) UseMethod("std_dev"), envir = globalenv())
assign("std_dev.test_u", function(x) sqrt(sum(x$s^2)), envir = globalenv())
assign("covariance", function(x, y) UseMethod("covariance"), envir = globalenv())
assign("covariance.test_u", function(x, y) {
  k <- intersect(names(x$s), names(y$s))
  sum(x$s[k] * y$s[k])
}, envir = globalenv())
withr_cleanup <- function() {
  rm(list = c("nominal_value", "nominal_value.test_u", "std_dev", "std_dev.test_u",
              "covariance", "covariance.test_u", "+.test_u", "-.test_u", "*.test_u"), envir = globalenv())
}
# The package does its arithmetic from its own namespace, so S3 operator methods must be visible
# from the global environment, as the accessors are.
assign("+.test_u", function(e1, e2) {
  if (!inherits(e1, "test_u")) e1 <- make_u(e1, c(a = 0)[0])
  if (!inherits(e2, "test_u")) e2 <- make_u(e2, c(a = 0)[0])
  k <- union(names(e1$s), names(e2$s))
  s <- setNames(numeric(length(k)), k)
  s[names(e1$s)] <- s[names(e1$s)] + e1$s
  s[names(e2$s)] <- s[names(e2$s)] + e2$s
  make_u(e1$n + e2$n, s)
}, envir = globalenv())
assign("-.test_u", function(e1, e2) {
  if (!inherits(e2, "test_u")) return(e1 + (-e2))
  e1 + make_u(-e2$n, -e2$s)
}, envir = globalenv())
assign("*.test_u", function(e1, e2) {
  if (inherits(e1, "test_u")) make_u(e1$n * e2, e1$s * e2) else make_u(e2$n * e1, e2$s * e1)
}, envir = globalenv())

t0 <- make_u(300, c(tt = 0.5))
p0 <- make_u(3, c(pp = 0.01))

test_that("Plain R compatibility: plain calls keep their result and errors", {
  expect_equal(round(state_pt(3.0, 300.0)[["rho"]], 3), 997.853)
  expect_false(inherits(state_pt(3.0, 300.0), "ricemathsteam_uncertain"))
  err <- tryCatch(state_pt(c(1, 2), 300), error = function(e) e)
  expect_match(conditionMessage(err), "every argument must be one number")
  expect_false(grepl("Imports", paste(readLines(system.file("DESCRIPTION", package = "ricemathsteam")), collapse = "\n")))
})

test_that("Mixed R scalar inputs: nominal bits are the plain ones, any position", {
  plain <- state_pt(3.0, 300.0)
  mixed <- state_pt(p0, 300.0)
  expect_identical(nominal_value(mixed[["h"]]), plain[["h"]])
  expect_gt(std_dev(mixed[["h"]]), 0)
  both <- state_pt(p0, t0)
  expect_gt(std_dev(both[["h"]]), std_dev(mixed[["h"]]))
  tonly <- state_pt(3.0, t0)
  expect_identical(nominal_value(tonly[["rho"]]), plain[["rho"]])
  exact <- state_pt(make_u(3, c(a = 0)), 300.0)
  expect_equal(std_dev(exact[["h"]]), 0)
  expect_equal(nominal_value(saturation_pressure(t0)), saturation_pressure(300))
  expect_equal(nominal_value(viscosity(997, t0)), viscosity(997, 300))
  expect_equal(nominal_value(refractive_index(t0, 997, 0.589)), refractive_index(300, 997, 0.589))
  expect_length(wet_properties_px(make_u(1, c(a = 0.01)), 0.5), 4L)
})

test_that("R correlation survives calls", {
  a <- saturation_pressure(t0)
  b <- saturation_pressure(t0)
  expect_equal(std_dev(a - b), 0, tolerance = 1e-12)
  hh <- state_pt(p0, t0)[["h"]]
  d <- hh - state_pt(p0, t0)[["h"]]
  expect_equal(std_dev(d), 0, tolerance = 1e-12)
  # Two inputs sharing one source are fully correlated inside one call.
  x <- make_u(3, c(k = 0.01))
  y <- make_u(400, c(k = 0.5))
  correlated <- state_pt(x, y)[["h"]]
  z <- make_u(400, c(j = 0.5))
  independent <- state_pt(x, z)[["h"]]
  expect_false(isTRUE(all.equal(std_dev(correlated), std_dev(independent))))
})

test_that("R rejects invalid inputs", {
  bad <- function(v) tryCatch(state_pt(make_u(3, c(a = v)), 300), error = function(e) e)
  for (v in c(Inf, NaN)) expect_match(conditionMessage(bad(v)), "std_dev")
  neg <- tryCatch(state_pt(structure(list(n = 3, s = c(a = 1)), class = c("neg_u", "measured")), 300),
                  error = function(e) e)
  expect_s3_class(neg, "error")
  assign("std_dev.neg_u", function(x) -1, envir = globalenv())
  assign("nominal_value.neg_u", function(x) 3, envir = globalenv())
  neg <- tryCatch(state_pt(structure(list(), class = c("neg_u", "measured")), 300), error = function(e) e)
  expect_match(conditionMessage(neg), "std_dev of p")
  rm("std_dev.neg_u", "nominal_value.neg_u", envir = globalenv())
  batch <- tryCatch(state_pt(list(p0, p0), 300), error = function(e) e)
  expect_s3_class(batch, "ricemathsteam_type_error")
  expect_match(conditionMessage(batch), "batch")
  batch2 <- tryCatch(state_pt(c(1, 2), t0), error = function(e) e)
  expect_s3_class(batch2, "ricemathsteam_type_error")
  out <- tryCatch(state_pt(make_u(200, c(a = 0.1)), 300), error = function(e) e)
  expect_s3_class(out, "ricemathsteam_error")
  expect_match(conditionMessage(out), "argument")
})

test_that("R propagation diagnostics: near_limit warns, unavailable is NA with a reason", {
  warned <- NULL
  res <- withCallingHandlers(
    state_pt(make_u(0.001, c(a = 0.01)), make_u(400, c(b = 1))),
    near_limit = function(w) {
      warned <<- w
      invokeRestart("muffleWarning")
    })
  expect_s3_class(warned, "near_limit")
  expect_s3_class(res, "ricemathsteam_uncertain")
  expect_true(is.character(attr(res, "unavailable")))
})

test_that("R test duration: the uncertain call is fast", {
  elapsed <- system.time(for (i in 1:200) state_pt(p0, t0))[["elapsed"]]
  expect_lt(elapsed, 10)
})



# Given generated conductivity references and measured inputs, when R dispatches the call,
# then the nominal result agrees and shared uncertainty cancels in a repeated call.
test_that("conductivity uses the measured scalar propagation path", {
  root <- normalizePath(file.path(testthat::test_path(), "..", "..", ".."), mustWork = FALSE)
  path <- file.path(root, "tests", "data", "conductivity_critical.tsv")
  skip_if_not(file.exists(path), "reference data not in this tree")
  rows <- readLines(path)
  rows <- strsplit(rows[startsWith(rows, "thermal_conductivity\t")], "\t", fixed = TRUE)
  n <- 0L
  for (f in rows) {
    if (f[4] != "-") next
    p <- as.numeric(f[2]); t <- as.numeric(f[3]); want <- as.numeric(f[5])
    x <- make_u(p, c(pressure = 0.000001))
    y <- make_u(t, c(temperature = 0.000001))
    got <- suppressWarnings(thermal_conductivity(x, y))
    expect_s3_class(got, "measured")
    expect_lte(abs(nominal_value(got) - want), as.numeric(f[6]) * abs(want))
    expect_gt(std_dev(got), 0)
    expect_equal(std_dev(got - suppressWarnings(thermal_conductivity(x, y))), 0)
    expect_equal(nominal_value(suppressWarnings(thermal_conductivity(x, t))), thermal_conductivity(p, t))
    n <- n + 1L
  }
  expect_gt(n, 0L)
})

withr_cleanup()
