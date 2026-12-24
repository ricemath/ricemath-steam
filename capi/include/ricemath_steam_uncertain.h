/* Optional uncertainty header of ricemath-steam. Hand written; the plain header is unchanged. */
#ifndef RICEMATH_STEAM_UNCERTAIN_H
#define RICEMATH_STEAM_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_steam.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Frozen layout, equal in each ricemath library. Each type has its own guard, so a
 * header of another library may define the same type first, in either order.
 * rm_measured: value at offset 0, std_dev at offset 8, size 16.
 * rm_measured_out: value 0, std_dev 8, note 16, size 24.
 * rm_measured_f32: value 0, std_dev 4, size 8.
 * rm_measured_out_f32: value 0, std_dev 4, note 8, size 12.
 * Note: 0 is nothing to report; else kind + 256 * (input position + 1), position zero-based.
 * Kind 1 near_limit; kind 2 unavailable (value and std_dev are NaN).
 * Kind alone is a seam with no named input. A call with a note returns status 0.
 * rm_steam_note_text returns a static text for a note; never free it.
 */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
/* Uncertainty status kinds (the numbers 1 to 6 of the plain header are unchanged). */
#define RM_STEAM_INVALID_STD_DEV 7
#define RM_STEAM_UNCERTAIN_UNSUPPORTED 8
#define RM_STEAM_NOTE_NEAR_LIMIT 1
#define RM_STEAM_NOTE_UNAVAILABLE 2
const char *rm_steam_note_text(int32_t note);
/* Propagation: one _propagate call per in-scope function (plain input order). value and std_dev
 * hold the n inputs as doubles (also for _f32); corr is null (identity) or n*n row-major;
 * out_value, out_std_dev, out_note hold one element per output; out_grad is null or
 * outputs*n row-major (output by input). Outputs are written only on status 0. */
int32_t rm_steam_b23_pressure_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_b23_pressure_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_b23_temperature_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_b23_temperature_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_dielectric_constant_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_dielectric_constant_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_quality_ph_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_quality_ph_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_quality_ps_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_quality_ps_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_refractive_index_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_refractive_index_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region1_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region1_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region2_metastable_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region2_metastable_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region2_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region2_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region3_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region3_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region3_pt_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region3_pt_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region5_ph_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region5_ph_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region5_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region5_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region5_ps_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region5_ps_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region5_thermal_coefficients_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_region5_thermal_coefficients_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_liquid_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_liquid_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_liquid_region3_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_liquid_region3_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_vapor_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_vapor_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_vapor_region3_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_vapor_region3_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_pressure_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_pressure_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_pressure_slope_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_pressure_slope_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_temperature_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_temperature_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_temperature_slope_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_temperature_slope_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_state_ph_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_state_ph_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_state_ps_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_state_ps_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_state_pt_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_state_pt_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_surface_tension_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_surface_tension_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_coefficients_pt_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_coefficients_pt_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_background_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_background_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_rho_t_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_rho_t_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_vaporization_enthalpy_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_vaporization_enthalpy_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_viscosity_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_viscosity_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_wet_properties_px_propagate
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
int32_t rm_steam_wet_properties_px_propagate_f32
    (const double *value, const double *std_dev, const double *corr, double *out_value,
    double *out_std_dev, int32_t *out_note, double *out_grad, rm_steam_error_detail *detail);
/* Measured calls: rm_steam_<name>_u (double) and rm_steam_<name>_f32_u (float) for each
 * in-scope plain function. The plain argument order is kept; each real input is an
 * rm_measured (value, std_dev), the result is an rm_measured_out (value, std_dev, note) or one
 * per field, and the detail pointer stays last. The inputs are independent. The result is
 * written only on status 0. ALWAYS READ note: 0 is nothing to report, kind 1 (near_limit)
 * warns that an input is within 2 standard deviations of a limit, kind 2 (unavailable) marks
 * a field whose value and std_dev are NaN. A negative, infinite or NaN std_dev gives status 7
 * (RM_STEAM_INVALID_STD_DEV) and the detail field names the input. */
typedef struct rm_steam_state_measured { rm_measured_out p, t, rho, v, u, h, s, cp, cv, w; } rm_steam_state_measured;
typedef struct rm_steam_state_measured_f32 { rm_measured_out_f32 p, t, rho, v, u, h, s, cp, cv, w; } rm_steam_state_measured_f32;
int32_t rm_steam_region1_u(rm_measured p, rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_region1_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_region2_u(rm_measured p, rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_region2_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_region3_u(rm_measured rho, rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_region3_f32_u(rm_measured_f32 rho, rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_region5_u(rm_measured p, rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_region5_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_state_pt_u(rm_measured p, rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_state_pt_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_liquid_u(rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_liquid_f32_u(rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_vapor_u(rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_vapor_f32_u(rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_pressure_u(rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_pressure_f32_u(rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_temperature_u(rm_measured p, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_temperature_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_b23_pressure_u(rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_b23_pressure_f32_u(rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_b23_temperature_u(rm_measured p, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_b23_temperature_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_surface_tension_u(rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_surface_tension_f32_u(rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_viscosity_u(rm_measured rho, rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_viscosity_f32_u(rm_measured_f32 rho, rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_background_u(rm_measured rho, rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_background_f32_u(rm_measured_f32 rho, rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_u(rm_measured p, rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_rho_t_u(rm_measured rho, rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_conductivity_rho_t_f32_u(rm_measured_f32 rho, rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_region2_metastable_u(rm_measured p, rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_region2_metastable_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_dielectric_constant_u(rm_measured t, rm_measured rho, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_dielectric_constant_f32_u(rm_measured_f32 t, rm_measured_f32 rho, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_refractive_index_u(rm_measured t, rm_measured rho, rm_measured wavelength, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_refractive_index_f32_u(rm_measured_f32 t, rm_measured_f32 rho, rm_measured_f32 wavelength, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_pressure_slope_u(rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_pressure_slope_f32_u(rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_temperature_slope_u(rm_measured p, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturation_temperature_slope_f32_u(rm_measured_f32 p, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_vaporization_enthalpy_u(rm_measured t, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_vaporization_enthalpy_f32_u(rm_measured_f32 t, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_region3_pt_u(rm_measured p, rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_region3_pt_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_liquid_region3_u(rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_liquid_region3_f32_u(rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_vapor_region3_u(rm_measured t, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_saturated_vapor_region3_f32_u(rm_measured_f32 t, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_region5_thermal_coefficients_u(rm_measured p, rm_measured t, rm_measured_out (*out)[3], rm_steam_error_detail *detail);
int32_t rm_steam_region5_thermal_coefficients_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_measured_out_f32 (*out)[3], rm_steam_error_detail *detail);
int32_t rm_steam_region5_ph_u(rm_measured p, rm_measured h, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_region5_ph_f32_u(rm_measured_f32 p, rm_measured_f32 h, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_region5_ps_u(rm_measured p, rm_measured s, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_region5_ps_f32_u(rm_measured_f32 p, rm_measured_f32 s, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_state_ph_u(rm_measured p, rm_measured h, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_state_ph_f32_u(rm_measured_f32 p, rm_measured_f32 h, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_state_ps_u(rm_measured p, rm_measured s, rm_steam_state_measured *out, rm_steam_error_detail *detail);
int32_t rm_steam_state_ps_f32_u(rm_measured_f32 p, rm_measured_f32 s, rm_steam_state_measured_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_thermal_coefficients_pt_u(rm_measured p, rm_measured t, rm_measured_out (*out)[3], rm_steam_error_detail *detail);
int32_t rm_steam_thermal_coefficients_pt_f32_u(rm_measured_f32 p, rm_measured_f32 t, rm_measured_out_f32 (*out)[3], rm_steam_error_detail *detail);
int32_t rm_steam_quality_ph_u(rm_measured p, rm_measured h, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_quality_ph_f32_u(rm_measured_f32 p, rm_measured_f32 h, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_quality_ps_u(rm_measured p, rm_measured s, rm_measured_out *out, rm_steam_error_detail *detail);
int32_t rm_steam_quality_ps_f32_u(rm_measured_f32 p, rm_measured_f32 s, rm_measured_out_f32 *out, rm_steam_error_detail *detail);
int32_t rm_steam_wet_properties_px_u(rm_measured p, rm_measured x, rm_measured_out (*out)[4], rm_steam_error_detail *detail);
int32_t rm_steam_wet_properties_px_f32_u(rm_measured_f32 p, rm_measured_f32 x, rm_measured_out_f32 (*out)[4], rm_steam_error_detail *detail);
#ifdef __cplusplus
}
#endif
#endif
