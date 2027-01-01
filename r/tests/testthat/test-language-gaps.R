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

test_that("conductivity replays its independent reference data", {
  rows <- gap_rows("conductivity_critical.tsv")
  rows <- Filter(function(f) f[1] == "thermal_conductivity", rows)
  expect_gt(length(rows), 0L)
  for (f in rows) {
    args <- as.list(as.numeric(f[2:3]))
    if (f[4] != "-") {
      expect_error(do.call(thermal_conductivity, args), class = "ricemathsteam_error")
    } else {
      expect_lte(abs(do.call(thermal_conductivity, args) - as.numeric(f[5])),
                 as.numeric(f[6]) * abs(as.numeric(f[5])))
    }
  }
})

test_that("ionization and its convenience forms replay reference states", {
  rows <- gap_rows("ionization_reference.tsv")
  for (f in Filter(function(f) f[1] == "grid", rows)) {
    want <- as.numeric(f[4])
    expect_lte(abs(ionization_pkw(as.numeric(f[2]), 1000 * as.numeric(f[3])) - want),
               1e-12 * abs(want))
  }
  states <- gap_rows("state_pairs.tsv")
  states <- Filter(function(f) f[1] == "single" && f[2] == "2" && as.numeric(f[4]) < 1200, states)
  for (f in head(states, 5)) {
    p <- as.numeric(f[3]); t <- as.numeric(f[4]); rho <- 1 / as.numeric(f[5])
    want <- ionization_pkw(t, rho)
    expect_equal(ionization_pkw_pt(p, t), want, tolerance = 1e-10)
    expect_equal(neutral_ph(p, t), want / 2, tolerance = 1e-10)
    liquid <- saturated_liquid(t)
    expect_equal(ionization_pkw_saturated_liquid(t), ionization_pkw(t, liquid[["rho"]]))
  }
  expect_gt(length(states), 0L)
})

test_that("state pairs and property calls replay single and wet states", {
  rows <- gap_rows("state_pairs.tsv")
  singles <- Filter(function(f) f[1] == "single" && f[2] == "1" && as.numeric(f[4]) > 300 && as.numeric(f[4]) < 600 && as.numeric(f[3]) > 1, rows)
  wet <- Filter(function(f) f[1] == "wet" && as.numeric(f[2]) == 0.5 && as.numeric(f[4]) > 300, rows)
  rows <- c(head(singles, 3), head(wet, 3))
  expect_length(rows, 6L)
  for (f in rows) {
    p <- as.numeric(f[3]); t <- as.numeric(f[4]); v <- as.numeric(f[5])
    h <- as.numeric(f[7]); s <- as.numeric(f[8])
    states <- list(state_hs(h, s), state_pv(p, v), state_tv(t, v),
                   state_trho(t, 1 / v), state_ts(t, s))
    if (f[1] == "wet") states <- c(states, list(state_px(p, as.numeric(f[2])), state_tx(t, as.numeric(f[2]))))
    for (got in states) {
      expect_identical(names(got), c("p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w"))
      expect_equal(unname(got[c("p", "t", "v", "u", "h", "s")]), as.numeric(f[3:8]), tolerance = 1e-7)
    }
    if (f[1] == "single") {
      expect_equal(property(2L, 1L, p, 0L, t), h, tolerance = 1e-7)
      expect_equal(property_text("H", "P", p, "T", t), h, tolerance = 1e-7)
    }
  }
})

test_that("pressures from temperature and entropy replay vapor states", {
  rows <- Filter(function(f) f[1] == "single" && f[2] == "2" && as.numeric(f[4]) > 400,
                 gap_rows("state_pairs.tsv"))
  expect_gt(length(rows), 0L)
  for (f in head(rows, 5)) {
    p <- as.numeric(f[3]); t <- as.numeric(f[4]); s <- as.numeric(f[8])
    roots <- pressures_ts(t, s)
    expect_length(roots, 2L)
    expect_lte(min(abs(roots - p), na.rm = TRUE), 1e-8 * abs(p))
  }
})

test_that("invalid inputs preserve R error details and scalar guards", {
  cases <- list(ionization_pkw = c(300, -1), ionization_pkw_pt = c(0, 300),
                ionization_pkw_saturated_liquid = 700, neutral_ph = c(0, 300),
                pressures_ts = c(-1, 1), state_hs = c(NaN, 1), state_pv = c(-1, 1),
                state_px = c(1, -1), state_trho = c(300, -1), state_ts = c(-1, 1),
                state_tv = c(300, -1), state_tx = c(300, -1), thermal_conductivity = c(0, 300))
  for (name in names(cases)) {
    expect_error(do.call(name, as.list(cases[[name]])), class = "ricemathsteam_error")
    expect_error(do.call(name, rep(list(numeric(0)), length(cases[[name]]))), "one number")
  }
  expect_error(property(2.5, 1, 1, 0, 300), "codes")
  expect_error(property_text(NA_character_, "P", 1, "T", 300), "string")
  expect_error(property_text("H", "P", c(1, 2), "T", 300), "one number")
  expect_error(property_text("unknown", "P", 1, "T", 300), class = "ricemathsteam_error")
  expect_error(property(2, 1, -1, 0, 300), class = "ricemathsteam_error")
})

test_that("function count covers the bulk registry and summaries merge replay rows", {
  expect_type(function_count(), "integer")
  expect_gt(function_count(), 0L)
  rows <- gap_rows("conductivity_critical.tsv")
  rows <- Filter(function(f) f[1] == "thermal_conductivity" && f[4] == "-", rows)
  p <- vapply(rows, function(f) as.numeric(f[2]), numeric(1))
  t <- vapply(rows, function(f) as.numeric(f[3]), numeric(1))
  stats <- function(i, ...) attr(steam_bulk("thermal_conductivity", p[i], t[i], summary = TRUE, ...), "statistics")
  n <- length(p)
  a <- stats(seq_len(n %/% 2))
  b <- stats(seq.int(n %/% 2 + 1, n), first_row = n %/% 2, limits = 1)
  merged <- summary_merge(a, b)
  expect_equal(unname(unlist(merged)), unname(unlist(stats(seq_len(n))$summary)), tolerance = 1e-10)
  expect_equal(summary_merge(merged, stats(integer(0))), merged)
  failed <- attr(steam_bulk("thermal_conductivity", 0, 300, summary = TRUE), "statistics")
  expect_equal(summary_merge(failed, failed)$failed, 2)
  expect_error(summary_merge(list(), a))
  expect_error(steam_bulk("not_a_function", 1), "unknown function")
})
