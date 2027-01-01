\name{ricemathsteam}
\alias{ricemathsteam}
\alias{steam_version}
\alias{region1}
\alias{region1_f32}
\alias{region2}
\alias{region2_f32}
\alias{region3}
\alias{region3_f32}
\alias{region5}
\alias{region5_f32}
\alias{state_pt}
\alias{state_pt_f32}
\alias{saturated_liquid}
\alias{saturated_liquid_f32}
\alias{saturated_vapor}
\alias{saturated_vapor_f32}
\alias{saturation_pressure}
\alias{saturation_pressure_f32}
\alias{saturation_temperature}
\alias{saturation_temperature_f32}
\alias{b23_pressure}
\alias{b23_pressure_f32}
\alias{b23_temperature}
\alias{b23_temperature_f32}
\alias{surface_tension}
\alias{surface_tension_f32}
\alias{viscosity}
\alias{viscosity_f32}
\alias{thermal_conductivity_background}
\alias{thermal_conductivity_background_f32}
\alias{region_of}
\alias{region_of_f32}
\alias{saturation_pressure_slope}
\alias{saturation_pressure_slope_f32}
\alias{saturation_temperature_slope}
\alias{saturation_temperature_slope_f32}
\alias{vaporization_enthalpy}
\alias{vaporization_enthalpy_f32}
\alias{region3_pt}
\alias{region3_pt_f32}
\alias{saturated_liquid_region3}
\alias{saturated_liquid_region3_f32}
\alias{saturated_vapor_region3}
\alias{saturated_vapor_region3_f32}
\alias{region5_thermal_coefficients}
\alias{region5_thermal_coefficients_f32}
\alias{region5_ph}
\alias{region5_ph_f32}
\alias{region5_ps}
\alias{region5_ps_f32}
\alias{state_ph}
\alias{state_ph_f32}
\alias{state_ps}
\alias{state_ps_f32}
\alias{thermal_coefficients_pt}
\alias{thermal_coefficients_pt_f32}
\alias{quality_ph}
\alias{quality_ph_f32}
\alias{quality_ps}
\alias{quality_ps_f32}
\alias{wet_properties_px}
\alias{wet_properties_px_f32}
\alias{function_count}
\alias{ionization_pkw}
\alias{ionization_pkw_pt}
\alias{ionization_pkw_saturated_liquid}
\alias{neutral_ph}
\alias{pressures_ts}
\alias{property}
\alias{property_text}
\alias{state_hs}
\alias{state_pv}
\alias{state_px}
\alias{state_trho}
\alias{state_ts}
\alias{state_tv}
\alias{state_tx}
\alias{summary_merge}
\alias{thermal_conductivity}
\title{Properties of water and steam}
\description{Calls the ricemath-steam C library: IAPWS-IF97 states, the saturation line, the
region boundary, viscosity, thermal conductivity and surface tension. Pressure is in MPa,
temperature in K, density in kg/m^3. A function with the suffix \code{_f32} rounds each
result once to single precision.}
\usage{
function_count()
ionization_pkw(t, rho)
ionization_pkw_pt(p, t)
ionization_pkw_saturated_liquid(t)
neutral_ph(p, t)
pressures_ts(t, s)
property(output, input1, value1, input2, value2)
property_text(output, input1, value1, input2, value2)
state_hs(h, s)
state_pv(p, v)
state_px(p, x)
state_trho(t, rho)
state_ts(t, s)
state_tv(t, v)
state_tx(t, x)
summary_merge(a, b)
thermal_conductivity(p, t)
steam_version()
region1(p, t)
region1_f32(p, t)
region2(p, t)
region2_f32(p, t)
region3(rho, t)
region3_f32(rho, t)
region5(p, t)
region5_f32(p, t)
state_pt(p, t)
state_pt_f32(p, t)
saturated_liquid(t)
saturated_liquid_f32(t)
saturated_vapor(t)
saturated_vapor_f32(t)
saturation_pressure(t)
saturation_pressure_f32(t)
saturation_temperature(p)
saturation_temperature_f32(p)
b23_pressure(t)
b23_pressure_f32(t)
b23_temperature(p)
b23_temperature_f32(p)
surface_tension(t)
surface_tension_f32(t)
viscosity(rho, t)
viscosity_f32(rho, t)
thermal_conductivity_background(rho, t)
thermal_conductivity_background_f32(rho, t)
region_of(p, t)
region_of_f32(p, t)
saturation_pressure_slope(t)
saturation_pressure_slope_f32(t)
saturation_temperature_slope(p)
saturation_temperature_slope_f32(p)
vaporization_enthalpy(t)
vaporization_enthalpy_f32(t)
region3_pt(p, t)
region3_pt_f32(p, t)
saturated_liquid_region3(t)
saturated_liquid_region3_f32(t)
saturated_vapor_region3(t)
saturated_vapor_region3_f32(t)
region5_thermal_coefficients(p, t)
region5_thermal_coefficients_f32(p, t)
region5_ph(p, h)
region5_ph_f32(p, h)
region5_ps(p, s)
region5_ps_f32(p, s)
state_ph(p, h)
state_ph_f32(p, h)
state_ps(p, s)
state_ps_f32(p, s)
thermal_coefficients_pt(p, t)
thermal_coefficients_pt_f32(p, t)
quality_ph(p, h)
quality_ph_f32(p, h)
quality_ps(p, s)
quality_ps_f32(p, s)
wet_properties_px(p, x)
wet_properties_px_f32(p, x)
}
\arguments{
\item{p}{pressure in MPa}
\item{t}{temperature in K}
\item{rho}{density in kg/m^3}
\item{h}{specific enthalpy in kJ/kg}
\item{s}{specific entropy in kJ/(kg K)}
\item{v}{specific volume in m^3/kg}
\item{output, input1, input2}{property codes (0 to 14) or text names; see the package README}
\item{value1, value2}{values of the selected input properties}
\item{a, b}{bulk statistics objects or earlier summary merge results}
\item{x}{steam quality, from 0 to 1}
}
\value{A number, or a named numeric vector for a state (p, t, rho, v, u, h, s, cp, cv, w), or a
plain numeric vector for a coefficient set. \code{region_of} gives an integer region code.
A rejected input raises an error of class \code{ricemathsteam_error} with fields
\code{status}, \code{kind}, \code{field} and \code{position}.}
\examples{
state_pt(3, 300)
saturation_temperature(1)
}
