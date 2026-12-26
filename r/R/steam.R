# Wrappers over the C library. Each function takes plain numbers and returns numbers.
# An input that the library rejects raises an R error of class "ricemathsteam_error".

state_names <- c("p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w")

steam_error <- function(res, name) {
  status <- res$status
  position <- if (status >= 256L) status %/% 256L - 1L else NA_integer_
  field <- if (nzchar(res$field)) res$field else NA_character_
  text <- if (is.na(field)) res$kind else paste0(res$kind, ": argument ", field)
  structure(
    class = c("ricemathsteam_error", "error", "condition"),
    list(message = paste0(name, ": ", text), call = NULL, status = status,
         kind = res$kind, field = field, position = position)
  )
}

call_steam <- function(name, ...) {
  args <- list(...)
  for (a in args) {
    if (is.object(a) || is.list(a)) {
      if (has_measured(args)) return(call_uncertain(name, args))
    }
    if (!is.numeric(a) || length(a) != 1L) {
      if (has_measured(args)) return(call_uncertain(name, args))
      stop(name, ": every argument must be one number", call. = FALSE)
    }
  }
  res <- .Call(rm_call, name, as.numeric(unlist(args)))
  if (res$status != 0L) {
    stop(steam_error(res, name))
  }
  res$values
}

with_state_names <- function(x) {
  names(x) <- state_names
  x
}

# Version of the C library, as a string.
steam_version <- function() .Call(rm_version)

region1 <- function(p, t) with_state_names(call_steam("region1", p, t))

region1_f32 <- function(p, t) with_state_names(call_steam("region1_f32", p, t))

region2 <- function(p, t) with_state_names(call_steam("region2", p, t))

region2_f32 <- function(p, t) with_state_names(call_steam("region2_f32", p, t))

region3 <- function(rho, t) with_state_names(call_steam("region3", rho, t))

region3_f32 <- function(rho, t) with_state_names(call_steam("region3_f32", rho, t))

region5 <- function(p, t) with_state_names(call_steam("region5", p, t))

region5_f32 <- function(p, t) with_state_names(call_steam("region5_f32", p, t))

state_pt <- function(p, t) with_state_names(call_steam("state_pt", p, t))

state_pt_f32 <- function(p, t) with_state_names(call_steam("state_pt_f32", p, t))

saturated_liquid <- function(t) with_state_names(call_steam("saturated_liquid", t))

saturated_liquid_f32 <- function(t) with_state_names(call_steam("saturated_liquid_f32", t))

saturated_vapor <- function(t) with_state_names(call_steam("saturated_vapor", t))

saturated_vapor_f32 <- function(t) with_state_names(call_steam("saturated_vapor_f32", t))

saturation_pressure <- function(t) call_steam("saturation_pressure", t)

saturation_pressure_f32 <- function(t) call_steam("saturation_pressure_f32", t)

saturation_temperature <- function(p) call_steam("saturation_temperature", p)

saturation_temperature_f32 <- function(p) call_steam("saturation_temperature_f32", p)

b23_pressure <- function(t) call_steam("b23_pressure", t)

b23_pressure_f32 <- function(t) call_steam("b23_pressure_f32", t)

b23_temperature <- function(p) call_steam("b23_temperature", p)

b23_temperature_f32 <- function(p) call_steam("b23_temperature_f32", p)

surface_tension <- function(t) call_steam("surface_tension", t)

surface_tension_f32 <- function(t) call_steam("surface_tension_f32", t)

viscosity <- function(rho, t) call_steam("viscosity", rho, t)

viscosity_f32 <- function(rho, t) call_steam("viscosity_f32", rho, t)

thermal_conductivity_background <- function(rho, t) call_steam("thermal_conductivity_background", rho, t)

thermal_conductivity_background_f32 <- function(rho, t) call_steam("thermal_conductivity_background_f32", rho, t)

region_of <- function(p, t) as.integer(call_steam("region_of", p, t))

region_of_f32 <- function(p, t) as.integer(call_steam("region_of_f32", p, t))

saturation_pressure_slope <- function(t) call_steam("saturation_pressure_slope", t)

saturation_pressure_slope_f32 <- function(t) call_steam("saturation_pressure_slope_f32", t)

saturation_temperature_slope <- function(p) call_steam("saturation_temperature_slope", p)

saturation_temperature_slope_f32 <- function(p) call_steam("saturation_temperature_slope_f32", p)

vaporization_enthalpy <- function(t) call_steam("vaporization_enthalpy", t)

vaporization_enthalpy_f32 <- function(t) call_steam("vaporization_enthalpy_f32", t)

region3_pt <- function(p, t) with_state_names(call_steam("region3_pt", p, t))

region3_pt_f32 <- function(p, t) with_state_names(call_steam("region3_pt_f32", p, t))

saturated_liquid_region3 <- function(t) with_state_names(call_steam("saturated_liquid_region3", t))

saturated_liquid_region3_f32 <- function(t) with_state_names(call_steam("saturated_liquid_region3_f32", t))

saturated_vapor_region3 <- function(t) with_state_names(call_steam("saturated_vapor_region3", t))

saturated_vapor_region3_f32 <- function(t) with_state_names(call_steam("saturated_vapor_region3_f32", t))

region5_thermal_coefficients <- function(p, t) call_steam("region5_thermal_coefficients", p, t)

region5_thermal_coefficients_f32 <- function(p, t) call_steam("region5_thermal_coefficients_f32", p, t)

region5_ph <- function(p, h) with_state_names(call_steam("region5_ph", p, h))

region5_ph_f32 <- function(p, h) with_state_names(call_steam("region5_ph_f32", p, h))

region5_ps <- function(p, s) with_state_names(call_steam("region5_ps", p, s))

region5_ps_f32 <- function(p, s) with_state_names(call_steam("region5_ps_f32", p, s))

state_ph <- function(p, h) with_state_names(call_steam("state_ph", p, h))

state_ph_f32 <- function(p, h) with_state_names(call_steam("state_ph_f32", p, h))

state_ps <- function(p, s) with_state_names(call_steam("state_ps", p, s))

state_ps_f32 <- function(p, s) with_state_names(call_steam("state_ps_f32", p, s))

thermal_coefficients_pt <- function(p, t) call_steam("thermal_coefficients_pt", p, t)

thermal_coefficients_pt_f32 <- function(p, t) call_steam("thermal_coefficients_pt_f32", p, t)

quality_ph <- function(p, h) call_steam("quality_ph", p, h)

quality_ph_f32 <- function(p, h) call_steam("quality_ph_f32", p, h)

quality_ps <- function(p, s) call_steam("quality_ps", p, s)

quality_ps_f32 <- function(p, s) call_steam("quality_ps_f32", p, s)

wet_properties_px <- function(p, x) call_steam("wet_properties_px", p, x)

wet_properties_px_f32 <- function(p, x) call_steam("wet_properties_px_f32", p, x)

thermal_conductivity_rho_t <- function(rho, t) call_steam("thermal_conductivity_rho_t", rho, t)

thermal_conductivity_rho_t_f32 <- function(rho, t) call_steam("thermal_conductivity_rho_t_f32", rho, t)

region2_metastable <- function(p, t) with_state_names(call_steam("region2_metastable", p, t))

region2_metastable_f32 <- function(p, t) with_state_names(call_steam("region2_metastable_f32", p, t))

dielectric_constant <- function(t, rho) call_steam("dielectric_constant", t, rho)

dielectric_constant_f32 <- function(t, rho) call_steam("dielectric_constant_f32", t, rho)

refractive_index <- function(t, rho, wavelength) call_steam("refractive_index", t, rho, wavelength)

refractive_index_f32 <- function(t, rho, wavelength) call_steam("refractive_index_f32", t, rho, wavelength)

# One call for a whole column. The arguments are numeric vectors or data frame columns, one for
# each input of the function (length rows, or length 1 for one value used in every row). The
# result is a data frame with one column for each result and a column "status" (0 good,
# 1 invalid_input, 2 out_of_range, 3 no_value). A failed row has NA in each result column.
steam_bulk <- function(name, ...) {
  inputs <- lapply(list(...), as.numeric)
  res <- .Call(rm_bulk, name, unname(inputs))
  if (res$code != 0L) {
    stop(structure(
      class = c("ricemathsteam_error", "error", "condition"),
      list(message = paste0(name, ": bulk call failed (code ", res$code, ")"), call = NULL,
           status = res$code, kind = "bulk", field = NA_character_, position = NA_integer_)
    ))
  }
  values <- res$values
  n <- length(values)
  names(values) <- if (n == 10L) state_names else if (n == 1L) "value" else paste0("v", seq_len(n))
  out <- lapply(values, function(v) { v[is.nan(v)] <- NA_real_; v })
  out$status <- res$status
  as.data.frame(out, stringsAsFactors = FALSE)
}

# Number of calls of the bulk entry of the C library since the package was loaded.
steam_bulk_calls <- function() .Call(rm_bulk_calls)
