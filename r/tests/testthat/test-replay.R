# Given the native fixture results, when each case is replayed through the R functions,
# then status, field and result bits all agree with the native record.

# Function numbers follow wasm/examples/fixture_results.rs.
function_names <- c(
  "b23_pressure", "b23_temperature", "thermal_conductivity_background", "region1", "region2",
  "saturation_pressure", "saturation_pressure_slope", "saturation_temperature_slope",
  "vaporization_enthalpy", "saturation_temperature", "region3", "region3_pt",
  "saturated_liquid_region3", "saturated_vapor_region3", "region5",
  "region5_thermal_coefficients", "region5_ph", "region5_ps", "region_of", "state_pt",
  "saturated_liquid", "saturated_vapor", "state_ph", "state_ps", "thermal_coefficients_pt",
  "quality_ph", "quality_ps", "wet_properties_px", "surface_tension", "viscosity"
)

value_of <- function(hex) {
  stopifnot(grepl("^[0-9a-f]{16}$", hex))
  bytes <- as.raw(strtoi(substring(hex, seq(1, 15, 2), seq(2, 16, 2)), 16L))
  readBin(bytes, "double", endian = "big")
}

bits_of <- function(x) {
  paste(rev(as.character(writeBin(x, raw(), endian = "little"))), collapse = "")
}

result_of <- function(fun, args) {
  got <- tryCatch(
    do.call(fun, as.list(args)),
    ricemathsteam_error = function(e) e
  )
  if (inherits(got, "ricemathsteam_error")) {
    field <- if (is.na(got$field)) "-" else got$field
    return(c(as.character(got$status), field, "-"))
  }
  bits <- vapply(as.numeric(got), bits_of, character(1))
  c("0", "-", paste(bits, collapse = ","))
}

test_that("every fixture row agrees with the native result", {
  path <- Sys.getenv("RICEMATH_STEAM_RESULTS")
  skip_if(path == "", "RICEMATH_STEAM_RESULTS is not set")
  lines <- readLines(path)
  lines <- lines[nzchar(lines)]
  end <- grep("^END ", lines)
  expect_equal(length(end), 1L)
  expect_equal(end, length(lines))
  rows <- lines[startsWith(lines, "R\t")]
  expect_equal(as.integer(sub("^END ", "", lines[end])), length(rows))
  expect_gt(length(rows), 100L)
  failures <- character(0)
  seen <- character(0)
  for (line in rows) {
    cols <- strsplit(line, "\t", fixed = TRUE)[[1]]
    if (length(cols) == 7L) cols <- c(cols, "-")
    expect_equal(length(cols), 8L)
    type <- cols[2]
    name <- function_names[as.integer(cols[3]) + 1L]
    fun <- get(if (type == "f32") paste0(name, "_f32") else name, envir = asNamespace("ricemathsteam"))
    args <- if (cols[5] == "-") numeric(0) else vapply(strsplit(cols[5], ",")[[1]], value_of, numeric(1))
    got <- result_of(fun, unname(args))
    want <- c(cols[7], cols[8], cols[6])
    seen <- union(seen, paste(name, type))
    if (!identical(got, want) && length(failures) < 10L) {
      failures <- c(failures, paste(cols[4], name, type, paste(got, collapse = " "), "native", paste(want, collapse = " ")))
    }
  }
  expect_equal(failures, character(0))
  expect_gt(length(seen), length(function_names))
})
