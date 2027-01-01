// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java package.
@file:JvmName("SteamFunctions")

package com.ricemath.steam.kotlin

import com.ricemath.steam.BulkResult
import com.ricemath.steam.BulkStatistics
import com.ricemath.steam.BulkStatsResult
import com.ricemath.steam.Measured
import com.ricemath.steam.Region
import com.ricemath.steam.State
import com.ricemath.steam.StateF32
import com.ricemath.steam.UncertainResult
import com.ricemath.steam.UncertainState
import com.ricemath.steam.Steam as JavaSteam

/**
 * Returns the file name that this platform gives the C library.
 *
 * @return the expected file name
 */
fun libraryFileName(): String =
    JavaSteam.libraryFileName()

/**
 * Calculates one function for a whole column with one call into the C library.
 *
 * @param name the function name, as in the table of the bulk call
 * @param columns one array for each input, of the rows, or of one value used for every row
 * @return the result columns and one status code for each row
 * @throws IllegalArgumentException for an unknown name, a wrong number of columns, or a length that
 * is not the rows and not 1
 */
fun bulk(name: String, vararg columns: DoubleArray): BulkResult =
    JavaSteam.bulk(name, *columns)

/**
 * Calculates one function for a whole column with one call into the C library, with statistics.
 * `bulk` does not change. The library calculates the statistics.
 *
 * @param name the function name, as in the table of the bulk call
 * @param options what statistics to ask for
 * @param columns one array for each input, of the rows, or of one value used for every row
 * @return the result columns (none with `values` false), the status codes and the statistics
 * @throws IllegalArgumentException for an unknown name, wrong columns or lengths, or bad options
 */
fun bulkStats(name: String, options: BulkStatistics.Options, vararg columns: DoubleArray): BulkStatsResult =
    JavaSteam.bulkStats(name, options, *columns)

/**
 * Returns the number of functions in the C bulk registry.
 *
 * @return the number of valid bulk function ids
 */
fun functionCount(): Int =
    JavaSteam.functionCount()

/**
 * Returns the number of calls into the C library that `bulk` has made.
 *
 * @return the count
 */
fun bulkCalls(): Long =
    JavaSteam.bulkCalls()

/**
 * Returns the version of the C library.
 *
 * @return the version text
 */
fun version(): String =
    JavaSteam.version()

/**
 * Calls the C function rm_steam_region1.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region1(p: Double, t: Double): State =
    JavaSteam.region1(p, t)

/**
 * Calls the C function rm_steam_region1_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region1(p: Float, t: Float): StateF32 =
    JavaSteam.region1(p, t)

/**
 * Calls the C function rm_steam_region2.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region2(p: Double, t: Double): State =
    JavaSteam.region2(p, t)

/**
 * Calls the C function rm_steam_region2_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region2(p: Float, t: Float): StateF32 =
    JavaSteam.region2(p, t)

/**
 * Calls the C function rm_steam_region3.
 *
 * @param rho input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region3(rho: Double, t: Double): State =
    JavaSteam.region3(rho, t)

/**
 * Calls the C function rm_steam_region3_f32.
 *
 * @param rho input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region3(rho: Float, t: Float): StateF32 =
    JavaSteam.region3(rho, t)

/**
 * Calls the C function rm_steam_region5.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region5(p: Double, t: Double): State =
    JavaSteam.region5(p, t)

/**
 * Calls the C function rm_steam_region5_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region5(p: Float, t: Float): StateF32 =
    JavaSteam.region5(p, t)

/**
 * Calls the C function rm_steam_state_pt.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePt(p: Double, t: Double): State =
    JavaSteam.statePt(p, t)

/**
 * Calls the C function rm_steam_state_pt_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePt(p: Float, t: Float): StateF32 =
    JavaSteam.statePt(p, t)

/**
 * Calls the C function rm_steam_saturated_liquid.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturatedLiquid(t: Double): State =
    JavaSteam.saturatedLiquid(t)

/**
 * Calls the C function rm_steam_saturated_liquid_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturatedLiquid(t: Float): StateF32 =
    JavaSteam.saturatedLiquid(t)

/**
 * Calls the C function rm_steam_saturated_vapor.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturatedVapor(t: Double): State =
    JavaSteam.saturatedVapor(t)

/**
 * Calls the C function rm_steam_saturated_vapor_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturatedVapor(t: Float): StateF32 =
    JavaSteam.saturatedVapor(t)

/**
 * Calls the C function rm_steam_saturation_pressure.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturationPressure(t: Double): Double =
    JavaSteam.saturationPressure(t)

/**
 * Calls the C function rm_steam_saturation_pressure_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturationPressure(t: Float): Float =
    JavaSteam.saturationPressure(t)

/**
 * Calls the C function rm_steam_saturation_temperature.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturationTemperature(p: Double): Double =
    JavaSteam.saturationTemperature(p)

/**
 * Calls the C function rm_steam_saturation_temperature_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturationTemperature(p: Float): Float =
    JavaSteam.saturationTemperature(p)

/**
 * Calls the C function rm_steam_b23_pressure.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun b23Pressure(t: Double): Double =
    JavaSteam.b23Pressure(t)

/**
 * Calls the C function rm_steam_b23_pressure_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun b23Pressure(t: Float): Float =
    JavaSteam.b23Pressure(t)

/**
 * Calls the C function rm_steam_b23_temperature.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun b23Temperature(p: Double): Double =
    JavaSteam.b23Temperature(p)

/**
 * Calls the C function rm_steam_b23_temperature_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun b23Temperature(p: Float): Float =
    JavaSteam.b23Temperature(p)

/**
 * Calls the C function rm_steam_surface_tension.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun surfaceTension(t: Double): Double =
    JavaSteam.surfaceTension(t)

/**
 * Calls the C function rm_steam_surface_tension_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun surfaceTension(t: Float): Float =
    JavaSteam.surfaceTension(t)

/**
 * Calls the C function rm_steam_viscosity.
 *
 * @param rho input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun viscosity(rho: Double, t: Double): Double =
    JavaSteam.viscosity(rho, t)

/**
 * Calls the C function rm_steam_viscosity_f32.
 *
 * @param rho input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun viscosity(rho: Float, t: Float): Float =
    JavaSteam.viscosity(rho, t)

/**
 * Calls the C function rm_steam_thermal_conductivity_background.
 *
 * @param rho input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun thermalConductivityBackground(rho: Double, t: Double): Double =
    JavaSteam.thermalConductivityBackground(rho, t)

/**
 * Calls the C function rm_steam_thermal_conductivity_background_f32.
 *
 * @param rho input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun thermalConductivityBackground(rho: Float, t: Float): Float =
    JavaSteam.thermalConductivityBackground(rho, t)

/**
 * Calls the C function rm_steam_thermal_conductivity.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun thermalConductivity(p: Double, t: Double): Double =
    JavaSteam.thermalConductivity(p, t)

/**
 * Calls the C function rm_steam_thermal_conductivity_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun thermalConductivity(p: Float, t: Float): Float =
    JavaSteam.thermalConductivity(p, t)

/**
 * Calls the C function rm_steam_thermal_conductivity_rho_t.
 *
 * @param rho input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun thermalConductivityRhoT(rho: Double, t: Double): Double =
    JavaSteam.thermalConductivityRhoT(rho, t)

/**
 * Calls the C function rm_steam_thermal_conductivity_rho_t_f32.
 *
 * @param rho input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun thermalConductivityRhoT(rho: Float, t: Float): Float =
    JavaSteam.thermalConductivityRhoT(rho, t)

/**
 * Calls the C function rm_steam_region2_metastable.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region2Metastable(p: Double, t: Double): State =
    JavaSteam.region2Metastable(p, t)

/**
 * Calls the C function rm_steam_region2_metastable_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region2Metastable(p: Float, t: Float): StateF32 =
    JavaSteam.region2Metastable(p, t)

/**
 * Calls the C function rm_steam_dielectric_constant.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param rho input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun dielectricConstant(t: Double, rho: Double): Double =
    JavaSteam.dielectricConstant(t, rho)

/**
 * Calls the C function rm_steam_dielectric_constant_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param rho input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun dielectricConstant(t: Float, rho: Float): Float =
    JavaSteam.dielectricConstant(t, rho)

/**
 * Calls the C function rm_steam_refractive_index.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param rho input of the function (see java/README.md for the unit)
 * @param wavelength input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun refractiveIndex(t: Double, rho: Double, wavelength: Double): Double =
    JavaSteam.refractiveIndex(t, rho, wavelength)

/**
 * Calls the C function rm_steam_refractive_index_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param rho input of the function (see java/README.md for the unit)
 * @param wavelength input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun refractiveIndex(t: Float, rho: Float, wavelength: Float): Float =
    JavaSteam.refractiveIndex(t, rho, wavelength)

/**
 * Calls the C function rm_steam_region_of.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun regionOf(p: Double, t: Double): Region =
    JavaSteam.regionOf(p, t)

/**
 * Calls the C function rm_steam_region_of_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun regionOf(p: Float, t: Float): Region =
    JavaSteam.regionOf(p, t)

/**
 * Calls the C function rm_steam_saturation_pressure_slope.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturationPressureSlope(t: Double): Double =
    JavaSteam.saturationPressureSlope(t)

/**
 * Calls the C function rm_steam_saturation_pressure_slope_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturationPressureSlope(t: Float): Float =
    JavaSteam.saturationPressureSlope(t)

/**
 * Calls the C function rm_steam_saturation_temperature_slope.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturationTemperatureSlope(p: Double): Double =
    JavaSteam.saturationTemperatureSlope(p)

/**
 * Calls the C function rm_steam_saturation_temperature_slope_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturationTemperatureSlope(p: Float): Float =
    JavaSteam.saturationTemperatureSlope(p)

/**
 * Calls the C function rm_steam_vaporization_enthalpy.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun vaporizationEnthalpy(t: Double): Double =
    JavaSteam.vaporizationEnthalpy(t)

/**
 * Calls the C function rm_steam_vaporization_enthalpy_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun vaporizationEnthalpy(t: Float): Float =
    JavaSteam.vaporizationEnthalpy(t)

/**
 * Calls the C function rm_steam_region3_pt.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region3Pt(p: Double, t: Double): State =
    JavaSteam.region3Pt(p, t)

/**
 * Calls the C function rm_steam_region3_pt_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region3Pt(p: Float, t: Float): StateF32 =
    JavaSteam.region3Pt(p, t)

/**
 * Calls the C function rm_steam_saturated_liquid_region3.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturatedLiquidRegion3(t: Double): State =
    JavaSteam.saturatedLiquidRegion3(t)

/**
 * Calls the C function rm_steam_saturated_liquid_region3_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturatedLiquidRegion3(t: Float): StateF32 =
    JavaSteam.saturatedLiquidRegion3(t)

/**
 * Calls the C function rm_steam_saturated_vapor_region3.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturatedVaporRegion3(t: Double): State =
    JavaSteam.saturatedVaporRegion3(t)

/**
 * Calls the C function rm_steam_saturated_vapor_region3_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun saturatedVaporRegion3(t: Float): StateF32 =
    JavaSteam.saturatedVaporRegion3(t)

/**
 * Calls the C function rm_steam_region5_thermal_coefficients.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region5ThermalCoefficients(p: Double, t: Double): DoubleArray =
    JavaSteam.region5ThermalCoefficients(p, t)

/**
 * Calls the C function rm_steam_region5_thermal_coefficients_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region5ThermalCoefficients(p: Float, t: Float): FloatArray =
    JavaSteam.region5ThermalCoefficients(p, t)

/**
 * Calls the C function rm_steam_region5_ph.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param h input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region5Ph(p: Double, h: Double): State =
    JavaSteam.region5Ph(p, h)

/**
 * Calls the C function rm_steam_region5_ph_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param h input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region5Ph(p: Float, h: Float): StateF32 =
    JavaSteam.region5Ph(p, h)

/**
 * Calls the C function rm_steam_region5_ps.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region5Ps(p: Double, s: Double): State =
    JavaSteam.region5Ps(p, s)

/**
 * Calls the C function rm_steam_region5_ps_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun region5Ps(p: Float, s: Float): StateF32 =
    JavaSteam.region5Ps(p, s)

/**
 * Calls the C function rm_steam_state_px.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param x input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePx(p: Double, x: Double): State =
    JavaSteam.statePx(p, x)

/**
 * Calls the C function rm_steam_state_px_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param x input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePx(p: Float, x: Float): StateF32 =
    JavaSteam.statePx(p, x)

/**
 * Calls the C function rm_steam_state_tx.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param x input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateTx(t: Double, x: Double): State =
    JavaSteam.stateTx(t, x)

/**
 * Calls the C function rm_steam_state_tx_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param x input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateTx(t: Float, x: Float): StateF32 =
    JavaSteam.stateTx(t, x)

/**
 * Calls the C function rm_steam_state_tv.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param v input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateTv(t: Double, v: Double): State =
    JavaSteam.stateTv(t, v)

/**
 * Calls the C function rm_steam_state_tv_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param v input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateTv(t: Float, v: Float): StateF32 =
    JavaSteam.stateTv(t, v)

/**
 * Calls the C function rm_steam_state_trho.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param rho input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateTrho(t: Double, rho: Double): State =
    JavaSteam.stateTrho(t, rho)

/**
 * Calls the C function rm_steam_state_trho_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param rho input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateTrho(t: Float, rho: Float): StateF32 =
    JavaSteam.stateTrho(t, rho)

/**
 * Calls the C function rm_steam_state_pv.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param v input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePv(p: Double, v: Double): State =
    JavaSteam.statePv(p, v)

/**
 * Calls the C function rm_steam_state_pv_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param v input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePv(p: Float, v: Float): StateF32 =
    JavaSteam.statePv(p, v)

/**
 * Calls the C function rm_steam_state_hs.
 *
 * @param h input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateHs(h: Double, s: Double): State =
    JavaSteam.stateHs(h, s)

/**
 * Calls the C function rm_steam_state_hs_f32.
 *
 * @param h input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateHs(h: Float, s: Float): StateF32 =
    JavaSteam.stateHs(h, s)

/**
 * Calls the C function rm_steam_state_ts.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateTs(t: Double, s: Double): State =
    JavaSteam.stateTs(t, s)

/**
 * Calls the C function rm_steam_state_ts_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun stateTs(t: Float, s: Float): StateF32 =
    JavaSteam.stateTs(t, s)

/**
 * Calls the C function rm_steam_ionization_pkw.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param rho input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun ionizationPkw(t: Double, rho: Double): Double =
    JavaSteam.ionizationPkw(t, rho)

/**
 * Calls the C function rm_steam_ionization_pkw_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param rho input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun ionizationPkw(t: Float, rho: Float): Float =
    JavaSteam.ionizationPkw(t, rho)

/**
 * Calls the C function rm_steam_ionization_pkw_pt.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun ionizationPkwPt(p: Double, t: Double): Double =
    JavaSteam.ionizationPkwPt(p, t)

/**
 * Calls the C function rm_steam_ionization_pkw_pt_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun ionizationPkwPt(p: Float, t: Float): Float =
    JavaSteam.ionizationPkwPt(p, t)

/**
 * Calls the C function rm_steam_ionization_pkw_saturated_liquid.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun ionizationPkwSaturatedLiquid(t: Double): Double =
    JavaSteam.ionizationPkwSaturatedLiquid(t)

/**
 * Calls the C function rm_steam_ionization_pkw_saturated_liquid_f32.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun ionizationPkwSaturatedLiquid(t: Float): Float =
    JavaSteam.ionizationPkwSaturatedLiquid(t)

/**
 * Calls the C function rm_steam_neutral_ph.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun neutralPh(p: Double, t: Double): Double =
    JavaSteam.neutralPh(p, t)

/**
 * Calls the C function rm_steam_neutral_ph_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun neutralPh(p: Float, t: Float): Float =
    JavaSteam.neutralPh(p, t)

/**
 * Calls the C function rm_steam_pressures_ts; the second value is NaN when there is one root.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun pressuresTs(t: Double, s: Double): DoubleArray =
    JavaSteam.pressuresTs(t, s)

/**
 * Calls the C function rm_steam_property with integer codes.
 *
 * @param output input of the function (see java/README.md for the unit)
 * @param input1 input of the function (see java/README.md for the unit)
 * @param value1 input of the function (see java/README.md for the unit)
 * @param input2 input of the function (see java/README.md for the unit)
 * @param value2 input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun property(output: Int, input1: Int, value1: Double, input2: Int, value2: Double): Double =
    JavaSteam.property(output, input1, value1, input2, value2)

/**
 * Calls the C function rm_steam_property_text with short names.
 *
 * @param output input of the function (see java/README.md for the unit)
 * @param input1 input of the function (see java/README.md for the unit)
 * @param value1 input of the function (see java/README.md for the unit)
 * @param input2 input of the function (see java/README.md for the unit)
 * @param value2 input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun propertyText(output: String, input1: String, value1: Double, input2: String, value2: Double): Double =
    JavaSteam.propertyText(output, input1, value1, input2, value2)

/**
 * Calls the C function rm_steam_pressures_ts_f32; the second value is NaN when there is one root.
 *
 * @param t input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun pressuresTs(t: Float, s: Float): FloatArray =
    JavaSteam.pressuresTs(t, s)

/**
 * Calls the C function rm_steam_property_f32 with integer codes.
 *
 * @param output input of the function (see java/README.md for the unit)
 * @param input1 input of the function (see java/README.md for the unit)
 * @param value1 input of the function (see java/README.md for the unit)
 * @param input2 input of the function (see java/README.md for the unit)
 * @param value2 input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun property(output: Int, input1: Int, value1: Float, input2: Int, value2: Float): Float =
    JavaSteam.property(output, input1, value1, input2, value2)

/**
 * Calls the C function rm_steam_property_text_f32 with short names.
 *
 * @param output input of the function (see java/README.md for the unit)
 * @param input1 input of the function (see java/README.md for the unit)
 * @param value1 input of the function (see java/README.md for the unit)
 * @param input2 input of the function (see java/README.md for the unit)
 * @param value2 input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun propertyText(output: String, input1: String, value1: Float, input2: String, value2: Float): Float =
    JavaSteam.propertyText(output, input1, value1, input2, value2)

/**
 * Calls the C function rm_steam_state_ph.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param h input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePh(p: Double, h: Double): State =
    JavaSteam.statePh(p, h)

/**
 * Calls the C function rm_steam_state_ph_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param h input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePh(p: Float, h: Float): StateF32 =
    JavaSteam.statePh(p, h)

/**
 * Calls the C function rm_steam_state_ps.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePs(p: Double, s: Double): State =
    JavaSteam.statePs(p, s)

/**
 * Calls the C function rm_steam_state_ps_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun statePs(p: Float, s: Float): StateF32 =
    JavaSteam.statePs(p, s)

/**
 * Calls the C function rm_steam_thermal_coefficients_pt.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun thermalCoefficientsPt(p: Double, t: Double): DoubleArray =
    JavaSteam.thermalCoefficientsPt(p, t)

/**
 * Calls the C function rm_steam_thermal_coefficients_pt_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param t input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun thermalCoefficientsPt(p: Float, t: Float): FloatArray =
    JavaSteam.thermalCoefficientsPt(p, t)

/**
 * Calls the C function rm_steam_quality_ph.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param h input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun qualityPh(p: Double, h: Double): Double =
    JavaSteam.qualityPh(p, h)

/**
 * Calls the C function rm_steam_quality_ph_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param h input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun qualityPh(p: Float, h: Float): Float =
    JavaSteam.qualityPh(p, h)

/**
 * Calls the C function rm_steam_quality_ps.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun qualityPs(p: Double, s: Double): Double =
    JavaSteam.qualityPs(p, s)

/**
 * Calls the C function rm_steam_quality_ps_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param s input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun qualityPs(p: Float, s: Float): Float =
    JavaSteam.qualityPs(p, s)

/**
 * Calls the C function rm_steam_wet_properties_px.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param x input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun wetPropertiesPx(p: Double, x: Double): DoubleArray =
    JavaSteam.wetPropertiesPx(p, x)

/**
 * Calls the C function rm_steam_wet_properties_px_f32.
 *
 * @param p input of the function (see java/README.md for the unit)
 * @param x input of the function (see java/README.md for the unit)
 * @return the result of the function
 * @throws SteamException when the library rejects the input
 */
fun wetPropertiesPx(p: Float, x: Float): FloatArray =
    JavaSteam.wetPropertiesPx(p, x)

/**
 * Calls the C function rm_steam_region1_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region1(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.region1(p, t) else JavaSteam.region1(p, t, corr)

/**
 * Calls the C function rm_steam_region2_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region2(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.region2(p, t) else JavaSteam.region2(p, t, corr)

/**
 * Calls the C function rm_steam_region3_propagate.
 *
 * @param rho the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region3(rho: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.region3(rho, t) else JavaSteam.region3(rho, t, corr)

/**
 * Calls the C function rm_steam_region5_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region5(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.region5(p, t) else JavaSteam.region5(p, t, corr)

/**
 * Calls the C function rm_steam_state_pt_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun statePt(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.statePt(p, t) else JavaSteam.statePt(p, t, corr)

/**
 * Calls the C function rm_steam_region2_metastable_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region2Metastable(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.region2Metastable(p, t) else JavaSteam.region2Metastable(p, t, corr)

/**
 * Calls the C function rm_steam_region3_pt_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region3Pt(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.region3Pt(p, t) else JavaSteam.region3Pt(p, t, corr)

/**
 * Calls the C function rm_steam_region5_ph_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param h the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region5Ph(p: Measured, h: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.region5Ph(p, h) else JavaSteam.region5Ph(p, h, corr)

/**
 * Calls the C function rm_steam_region5_ps_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param s the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region5Ps(p: Measured, s: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.region5Ps(p, s) else JavaSteam.region5Ps(p, s, corr)

/**
 * Calls the C function rm_steam_state_ph_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param h the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun statePh(p: Measured, h: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.statePh(p, h) else JavaSteam.statePh(p, h, corr)

/**
 * Calls the C function rm_steam_state_ps_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param s the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun statePs(p: Measured, s: Measured, corr: Array<DoubleArray>? = null): UncertainState =
    if (corr == null) JavaSteam.statePs(p, s) else JavaSteam.statePs(p, s, corr)

/**
 * Calls the C function rm_steam_saturated_liquid_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun saturatedLiquid(t: Measured): UncertainState =
    JavaSteam.saturatedLiquid(t)

/**
 * Calls the C function rm_steam_saturated_vapor_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun saturatedVapor(t: Measured): UncertainState =
    JavaSteam.saturatedVapor(t)

/**
 * Calls the C function rm_steam_saturated_liquid_region3_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun saturatedLiquidRegion3(t: Measured): UncertainState =
    JavaSteam.saturatedLiquidRegion3(t)

/**
 * Calls the C function rm_steam_saturated_vapor_region3_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun saturatedVaporRegion3(t: Measured): UncertainState =
    JavaSteam.saturatedVaporRegion3(t)

/**
 * Calls the C function rm_steam_thermal_coefficients_pt_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun thermalCoefficientsPt(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): Array<UncertainResult> =
    if (corr == null) JavaSteam.thermalCoefficientsPt(p, t) else JavaSteam.thermalCoefficientsPt(p, t, corr)

/**
 * Calls the C function rm_steam_region5_thermal_coefficients_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun region5ThermalCoefficients(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): Array<UncertainResult> =
    if (corr == null) JavaSteam.region5ThermalCoefficients(p, t) else JavaSteam.region5ThermalCoefficients(p, t, corr)

/**
 * Calls the C function rm_steam_wet_properties_px_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param x the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun wetPropertiesPx(p: Measured, x: Measured, corr: Array<DoubleArray>? = null): Array<UncertainResult> =
    if (corr == null) JavaSteam.wetPropertiesPx(p, x) else JavaSteam.wetPropertiesPx(p, x, corr)

/**
 * Calls the C function rm_steam_saturation_pressure_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun saturationPressure(t: Measured): UncertainResult =
    JavaSteam.saturationPressure(t)

/**
 * Calls the C function rm_steam_saturation_temperature_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun saturationTemperature(p: Measured): UncertainResult =
    JavaSteam.saturationTemperature(p)

/**
 * Calls the C function rm_steam_saturation_pressure_slope_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun saturationPressureSlope(t: Measured): UncertainResult =
    JavaSteam.saturationPressureSlope(t)

/**
 * Calls the C function rm_steam_saturation_temperature_slope_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun saturationTemperatureSlope(p: Measured): UncertainResult =
    JavaSteam.saturationTemperatureSlope(p)

/**
 * Calls the C function rm_steam_vaporization_enthalpy_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun vaporizationEnthalpy(t: Measured): UncertainResult =
    JavaSteam.vaporizationEnthalpy(t)

/**
 * Calls the C function rm_steam_b23_pressure_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun b23Pressure(t: Measured): UncertainResult =
    JavaSteam.b23Pressure(t)

/**
 * Calls the C function rm_steam_b23_temperature_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun b23Temperature(p: Measured): UncertainResult =
    JavaSteam.b23Temperature(p)

/**
 * Calls the C function rm_steam_surface_tension_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 */
fun surfaceTension(t: Measured): UncertainResult =
    JavaSteam.surfaceTension(t)

/**
 * Calls the C function rm_steam_viscosity_propagate.
 *
 * @param rho the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun viscosity(rho: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainResult =
    if (corr == null) JavaSteam.viscosity(rho, t) else JavaSteam.viscosity(rho, t, corr)

/**
 * Calls the C function rm_steam_thermal_conductivity_background_propagate.
 *
 * @param rho the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun thermalConductivityBackground(rho: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainResult =
    if (corr == null) JavaSteam.thermalConductivityBackground(rho, t) else JavaSteam.thermalConductivityBackground(rho, t, corr)

/**
 * Calls the C function rm_steam_thermal_conductivity_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun thermalConductivity(p: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainResult =
    if (corr == null) JavaSteam.thermalConductivity(p, t) else JavaSteam.thermalConductivity(p, t, corr)

/**
 * Calls the C function rm_steam_thermal_conductivity_rho_t_propagate.
 *
 * @param rho the input with its std_dev, in the unit of the plain method
 * @param t the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun thermalConductivityRhoT(rho: Measured, t: Measured, corr: Array<DoubleArray>? = null): UncertainResult =
    if (corr == null) JavaSteam.thermalConductivityRhoT(rho, t) else JavaSteam.thermalConductivityRhoT(rho, t, corr)

/**
 * Calls the C function rm_steam_dielectric_constant_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @param rho the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun dielectricConstant(t: Measured, rho: Measured, corr: Array<DoubleArray>? = null): UncertainResult =
    if (corr == null) JavaSteam.dielectricConstant(t, rho) else JavaSteam.dielectricConstant(t, rho, corr)

/**
 * Calls the C function rm_steam_refractive_index_propagate.
 *
 * @param t the input with its std_dev, in the unit of the plain method
 * @param rho the input with its std_dev, in the unit of the plain method
 * @param wavelength the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun refractiveIndex(t: Measured, rho: Measured, wavelength: Measured, corr: Array<DoubleArray>? = null): UncertainResult =
    if (corr == null) JavaSteam.refractiveIndex(t, rho, wavelength) else JavaSteam.refractiveIndex(t, rho, wavelength, corr)

/**
 * Calls the C function rm_steam_quality_ph_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param h the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun qualityPh(p: Measured, h: Measured, corr: Array<DoubleArray>? = null): UncertainResult =
    if (corr == null) JavaSteam.qualityPh(p, h) else JavaSteam.qualityPh(p, h, corr)

/**
 * Calls the C function rm_steam_quality_ps_propagate.
 *
 * @param p the input with its std_dev, in the unit of the plain method
 * @param s the input with its std_dev, in the unit of the plain method
 * @return the result of each output, with its gradient
 * @throws SteamException when the library rejects the input, or no output is available
 * @param corr the correlation matrix of the inputs, or null for none
 */
fun qualityPs(p: Measured, s: Measured, corr: Array<DoubleArray>? = null): UncertainResult =
    if (corr == null) JavaSteam.qualityPs(p, s) else JavaSteam.qualityPs(p, s, corr)

/**
 * Makes the options of [bulkStats]. A value with nothing set asks for no statistics.
 *
 * @param summary true to ask for the summary
 * @param limits up to 16 limits, or null
 * @param histogram the histogram shape, or null
 * @param groups one group number (0 to 63) for each row of the whole table, or null
 * @param values false to leave the result columns out
 * @param column the result column of the statistics
 * @param firstRow the row number of the first row of this call
 * @return the options
 */
fun bulkOptions(
    summary: Boolean = false,
    limits: DoubleArray? = null,
    histogram: BulkStatistics.HistogramSpec? = null,
    groups: IntArray? = null,
    values: Boolean = true,
    column: Int = 0,
    firstRow: Long = 0L,
): BulkStatistics.Options =
    BulkStatistics.Options(summary, limits, histogram, groups, values, column, firstRow)
