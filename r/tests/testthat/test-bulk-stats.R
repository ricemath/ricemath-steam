# Given the rows of the bulk statistics tests, when the statistics are asked for in the call,
# then each statistic equals a second pass over the stored results (the Rust result).
t <- ifelse(seq_len(60) %% 7 == 4, -1, 280 + (seq_len(60) - 1) * 5.3)
lim <- c(0.01, 1)
second <- function(t) {
  out <- steam_bulk("saturation_pressure", t)
  list(good = which(out$status == 0L), value = out$value, failed = sum(out$status != 0L))
}

test_that("summary equals a second pass and failed rows are counted", {
  sp <- second(t)
  v <- sp$value[sp$good]
  s <- attr(steam_bulk("saturation_pressure", t, summary = TRUE), "statistics")$summary
  expect_gt(sp$failed, 0)
  expect_equal(c(s$count, s$failed), c(length(v), sp$failed))
  expect_equal(s$mean, mean(v), tolerance = 1e-12)
  expect_equal(s$std_dev, sd(v), tolerance = 1e-9)
  expect_equal(s$min, min(v))
  expect_equal(s$min_row, sp$good[which.min(v)] - 1)
  expect_equal(s$max, max(v))
  expect_equal(s$max_row, sp$good[which.max(v)] - 1)
})

test_that("limits, histogram and groups equal a second pass", {
  sp <- second(t)
  v <- sp$value[sp$good]
  g <- rep(0:2, length.out = length(t))
  st <- attr(steam_bulk("saturation_pressure", t, limits = lim, histogram = c(0, 2, 4), groups = g), "statistics")
  expect_equal(st$limits$limit, lim)
  expect_equal(st$limits$below, vapply(lim, function(l) sum(v < l), numeric(1)))
  expect_equal(st$limits$at_or_above, vapply(lim, function(l) sum(v >= l), numeric(1)))
  expect_equal(sum(st$histogram$counts) + st$histogram$below + st$histogram$above, length(v))
  expect_equal(st$histogram$counts, as.numeric(table(factor(findInterval(v, seq(0, 2, length.out = 5), left.open = FALSE)[v >= 0 & v < 2], levels = 1:4))))
  expect_length(st$groups, 3L)
  for (k in 0:2) {
    gv <- sp$value[sp$good[g[sp$good] == k]]
    expect_equal(st$groups[[k + 1]]$count, length(gv))
    expect_equal(st$groups[[k + 1]]$mean, mean(gv), tolerance = 1e-12)
  }
})

test_that("values = FALSE keeps no result column and the statistics are the same", {
  a <- attr(steam_bulk("saturation_pressure", t, summary = TRUE), "statistics")$summary
  b <- steam_bulk("saturation_pressure", t, summary = TRUE, values = FALSE)
  expect_false("value" %in% names(b))
  expect_equal(nrow(b), length(t))
  expect_identical(attr(b, "statistics")$summary, a)
})

test_that("no statistics parameter gives the same result as before", {
  out <- steam_bulk("saturation_pressure", c(300, 400, 500))
  expect_null(attr(out, "statistics"))
  expect_identical(names(out), c("value", "status"))
  expect_identical(out$value, vapply(c(300, 400, 500), saturation_pressure, numeric(1)))
})

test_that("named fields have the documented names", {
  st <- attr(steam_bulk("saturation_pressure", t, summary = TRUE, limits = 1, histogram = c(0, 2, 2), groups = rep(0L, 60)), "statistics")
  expect_s3_class(st, "ricemathsteam_statistics")
  expect_identical(names(st), c("summary", "limits", "histogram", "groups"))
  expect_identical(names(st$summary), c("count", "failed", "mean", "variance", "std_dev", "min_row", "min", "max_row", "max"))
  expect_identical(names(st$limits), c("limit", "below", "at_or_above"))
  expect_identical(names(st$histogram), c("low", "high", "counts", "below", "above"))
})

test_that("merge of two parts equals the statistics of the joined input", {
  call <- function(x, ...) attr(steam_bulk("saturation_pressure", x, summary = TRUE, limits = lim, histogram = c(0, 2, 4), ...), "statistics")
  a <- call(t[1:25])
  b <- call(t[26:60])
  whole <- call(t)
  m <- steam_stats_merge(a, b)
  expect_equal(m$summary$count, whole$summary$count)
  expect_equal(m$summary$failed, whole$summary$failed)
  expect_equal(m$summary$mean, whole$summary$mean, tolerance = 1e-12)
  expect_equal(m$summary$variance, whole$summary$variance, tolerance = 1e-9)
  expect_equal(m$summary$min, whole$summary$min)
  expect_equal(m$summary$max, whole$summary$max)
  expect_equal(m$limits, whole$limits)
  expect_equal(m$histogram$counts, whole$histogram$counts)
  other <- attr(steam_bulk("saturation_pressure", t, limits = 5), "statistics")
  expect_error(steam_stats_merge(a, other), "cannot be merged")
})

test_that("empty and all-failed input give no invented value", {
  s <- attr(steam_bulk("saturation_pressure", numeric(0), summary = TRUE), "statistics")$summary
  expect_equal(s$count, 0)
  expect_true(is.na(s$mean) && is.na(s$min))
  s <- attr(steam_bulk("saturation_pressure", c(-1, -2), summary = TRUE), "statistics")$summary
  expect_equal(c(s$count, s$failed), c(0, 2))
  expect_true(is.na(s$mean))
})

test_that("the statistics are made by one call into the library", {
  before <- steam_bulk_calls()
  steam_bulk("saturation_pressure", seq(280, 640, length.out = 1000), summary = TRUE)
  expect_equal(steam_bulk_calls() - before, 1L)
})
