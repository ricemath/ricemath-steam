#include "ricemath_steam.h"
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
static unsigned checks;
static int failed;
static void check(int ok, const char *name)
{
    ++checks;
    if (!ok) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define FIELDS(X) X(p, 0) X(t, 1) X(rho, 2) X(v, 3) X(u, 4) \
    X(h, 5) X(s, 6) X(cp, 7) X(cv, 8) X(w, 9)
#define LAYOUT64(f, i) CHECK(offsetof(rm_steam_state, f) == (i) * sizeof(double));
#define LAYOUT32(f, i) CHECK(offsetof(rm_steam_state_f32, f) == (i) * sizeof(float));
#define EQUAL(f, i) CHECK(a.f == b.f);
#define FINITE(f, i) CHECK(isfinite(a.f));
/* Given both C types, when exports run, then layouts, values and errors agree. */
#define SUITE(suffix, T, S, htol, ptol, ttol, reltol) \
static void suite##suffix(void) \
{ \
    S a = {0}; S b = {0}; T v = (T)0; T p = (T)0; int32_t region = 0; \
    CHECK(rm_steam_region1##suffix((T)3, (T)300, &a, NULL) == 0); \
    CHECK(fabs((double)a.h - 115.331273) <= (htol)); \
    CHECK(rm_steam_state_pt##suffix((T)3, (T)300, &b, NULL) == 0); \
    FIELDS(EQUAL) \
    CHECK(rm_steam_region2##suffix((T)0.0035, (T)300, &a, NULL) == 0); FIELDS(FINITE) \
    CHECK(rm_steam_region3##suffix((T)500, (T)650, &a, NULL) == 0); FIELDS(FINITE) \
    CHECK(rm_steam_region5##suffix((T)30, (T)1500, &a, NULL) == 0); FIELDS(FINITE) \
    CHECK(rm_steam_saturation_pressure##suffix((T)373.15, &v, NULL) == 0); \
    CHECK(fabs((double)v - 0.101418) <= (ptol)); \
    CHECK(rm_steam_saturation_temperature##suffix((T)0.1, &v, NULL) == 0); \
    CHECK(fabs((double)v - 372.755919) <= (ttol)); \
    CHECK(rm_steam_saturation_pressure##suffix((T)300, &p, NULL) == 0); \
    CHECK(rm_steam_saturated_liquid##suffix((T)300, &a, NULL) == 0); FIELDS(FINITE) \
    CHECK(fabs((double)a.p - (double)p) <= (reltol) * fabs((double)p)); \
    CHECK(rm_steam_saturated_vapor##suffix((T)300, &a, NULL) == 0); FIELDS(FINITE) \
    CHECK(rm_steam_b23_pressure##suffix((T)800, &v, NULL) == 0); CHECK(isfinite(v)); \
    CHECK(rm_steam_b23_temperature##suffix((T)60, &v, NULL) == 0); CHECK(isfinite(v)); \
    CHECK(rm_steam_surface_tension##suffix((T)300, &v, NULL) == 0); CHECK(isfinite(v)); \
    CHECK(rm_steam_viscosity##suffix((T)1000, (T)300, &v, NULL) == 0); CHECK(isfinite(v)); \
    CHECK(rm_steam_thermal_conductivity_background##suffix((T)1000, (T)300, &v, NULL) == 0); CHECK(isfinite(v)); \
    CHECK(rm_steam_saturation_pressure_slope##suffix((T)373.15, &v, NULL) == 0); CHECK(v > 0); \
    CHECK(rm_steam_saturation_temperature_slope##suffix((T)0.1, &v, NULL) == 0); CHECK(v > 0); \
    CHECK(rm_steam_vaporization_enthalpy##suffix((T)373.15, &v, NULL) == 0); CHECK(v > 2000); \
    CHECK(rm_steam_region3_pt##suffix((T)25, (T)650, &a, NULL) == 0); FIELDS(FINITE) \
    CHECK(rm_steam_saturated_liquid_region3##suffix((T)640, &a, NULL) == 0); FIELDS(FINITE) \
    CHECK(rm_steam_saturated_vapor_region3##suffix((T)640, &a, NULL) == 0); FIELDS(FINITE) \
    CHECK(rm_steam_region3_pt##suffix((T)-1, (T)650, &a, NULL) == 257); \
    CHECK(rm_steam_region_of##suffix((T)3, (T)300, &region, NULL) == 0); \
    CHECK(region == RM_STEAM_REGION_1); \
    CHECK(rm_steam_region_of##suffix((T)0.0035, (T)300, &region, NULL) == 0); \
    CHECK(region == RM_STEAM_REGION_2); \
    CHECK(rm_steam_region_of##suffix((T)50, (T)700, &region, NULL) == 0); \
    CHECK(region == RM_STEAM_REGION_3); \
    CHECK(rm_steam_region_of##suffix((T)30, (T)1500, &region, NULL) == 0); \
    CHECK(region == RM_STEAM_REGION_5); \
    T triple[3] = {0}; T wet[4] = {0}; \
    CHECK(rm_steam_region5_thermal_coefficients##suffix((T)30, (T)1500, &triple, NULL) == 0); \
    CHECK(rm_steam_region5_ph##suffix((T)1, (T)5000, &a, NULL) == 0); \
    CHECK(rm_steam_region5_ps##suffix((T)1, (T)9, &a, NULL) == 0); \
    CHECK(rm_steam_state_ph##suffix((T)3, (T)500, &a, NULL) == 0); \
    CHECK(rm_steam_state_ps##suffix((T)3, (T)1, &a, NULL) == 0); \
    CHECK(rm_steam_thermal_coefficients_pt##suffix((T)3, (T)300, &triple, NULL) == 0); \
    CHECK(rm_steam_quality_ph##suffix((T)1, (T)1500, &v, NULL) == 0); \
    CHECK(rm_steam_quality_ps##suffix((T)1, (T)4, &v, NULL) == 0); \
    CHECK(rm_steam_wet_properties_px##suffix((T)1, (T)0.5, &wet, NULL) == 0); \
    CHECK(isfinite(triple[0]) && isfinite(wet[3])); \
    T saved = wet[3]; \
    CHECK(rm_steam_wet_properties_px##suffix((T)1, (T)2, &wet, NULL) == 514); \
    CHECK(wet[3] == saved); \
    CHECK(rm_steam_region5_thermal_coefficients##suffix((T)1, (T)1500, NULL, NULL) == 772); \
    a = b; \
    CHECK(rm_steam_region1##suffix((T)-1, (T)300, &a, NULL) == 257); \
    FIELDS(EQUAL) \
    CHECK(rm_steam_state_pt##suffix((T)50, (T)700, &a, NULL) == 258); \
    FIELDS(EQUAL) \
    CHECK(rm_steam_viscosity##suffix((T)1000, (T)300, NULL, NULL) == 772); \
}
SUITE(, double, rm_steam_state, 1e-6, 1e-6, 1e-6, 1e-15)
SUITE(_f32, float, rm_steam_state_f32, 1e-2, 1e-5, 1e-3, 1e-7)
int main(void)
{
    static const char *const names[] = {
        "ok", "invalid_input", "out_of_range", "no_value", "null_pointer", "panic", "unknown_error"
    };
    CHECK(sizeof(rm_steam_state) == 10 * sizeof(double));
    CHECK(sizeof(rm_steam_state_f32) == 10 * sizeof(float));
    FIELDS(LAYOUT64)
    FIELDS(LAYOUT32)
    suite();
    suite_f32();
    {
        rm_steam_error_detail d; rm_steam_state st; double x = 0;
        CHECK(sizeof(rm_steam_error_detail) == 208);
        CHECK(offsetof(rm_steam_error_detail, code) == 0);
        CHECK(offsetof(rm_steam_error_detail, set) == 4);
        CHECK(offsetof(rm_steam_error_detail, expected) == 8);
        CHECK(offsetof(rm_steam_error_detail, found) == 16);
        CHECK(offsetof(rm_steam_error_detail, index) == 24);
        CHECK(offsetof(rm_steam_error_detail, expected_value) == 32);
        CHECK(offsetof(rm_steam_error_detail, found_value) == 40);
        CHECK(offsetof(rm_steam_error_detail, field) == 48);
        CHECK(offsetof(rm_steam_error_detail, reason) == 80);
        memset(&d, 0, sizeof d);
        CHECK(rm_steam_region1(3, 700, &st, &d) == 514);
        CHECK(d.code == 514 && strcmp(d.field, "t") == 0 && d.reason[0] != '\0' && d.set == 0);
        CHECK(rm_steam_viscosity(1000, 300, NULL, &d) == 772);
        CHECK(strcmp(d.field, "out") == 0);
        CHECK(rm_steam_viscosity(1000, 300, &x, &d) == 0);
        CHECK(d.code == 0 && d.set == 0 && d.expected == 0 && d.found == 0 && d.index == 0);
        CHECK(d.expected_value == 0.0 && d.found_value == 0.0 && d.field[0] == '\0' && d.reason[0] == '\0');
    }
    CHECK(rm_steam_error_kind(257) == 1);
    CHECK(strcmp(rm_steam_error_kind_name(257), "invalid_input") == 0);
    CHECK(strcmp(rm_steam_error_kind_name(258), "out_of_range") == 0);
    for (int32_t i = 0; i <= 6; ++i) {
        CHECK(rm_steam_error_kind(i) == i);
        CHECK(strcmp(rm_steam_error_kind_name(i), names[i]) == 0);
    }
    CHECK(strcmp(rm_steam_error_kind_name(99), "unknown") == 0);
    CHECK(rm_steam_version()[0] != '\0');
    printf("%u checks\n", checks);
    return failed;
}
