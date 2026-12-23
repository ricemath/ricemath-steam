/* .Call wrappers over the C library (ricemath_steam.h). One entry point calls any function by name. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_steam.h"

enum kind { S1, S2, D1, D2, D3, I2, A3, A4 };

typedef void (*generic_fn)(void);

typedef struct entry {
  const char *name;
  enum kind kind;
  int single;
  generic_fn fn;
} entry;

#define F64(n, k) {#n, k, 0, (generic_fn)rm_steam_##n}
#define F32(n, k) {#n "_f32", k, 1, (generic_fn)rm_steam_##n##_f32}
#define BOTH(n, k) F64(n, k), F32(n, k)

static const entry TABLE[] = {
    BOTH(region1, S2),
    BOTH(region2, S2),
    BOTH(region3, S2),
    BOTH(region5, S2),
    BOTH(state_pt, S2),
    BOTH(saturated_liquid, S1),
    BOTH(saturated_vapor, S1),
    BOTH(saturation_pressure, D1),
    BOTH(saturation_temperature, D1),
    BOTH(b23_pressure, D1),
    BOTH(b23_temperature, D1),
    BOTH(surface_tension, D1),
    BOTH(viscosity, D2),
    BOTH(thermal_conductivity_background, D2),
    BOTH(region_of, I2),
    BOTH(saturation_pressure_slope, D1),
    BOTH(saturation_temperature_slope, D1),
    BOTH(vaporization_enthalpy, D1),
    BOTH(region3_pt, S2),
    BOTH(saturated_liquid_region3, S1),
    BOTH(saturated_vapor_region3, S1),
    BOTH(region5_thermal_coefficients, A3),
    BOTH(region5_ph, S2),
    BOTH(region5_ps, S2),
    BOTH(state_ph, S2),
    BOTH(state_ps, S2),
    BOTH(thermal_coefficients_pt, A3),
    BOTH(quality_ph, D2),
    BOTH(quality_ps, D2),
    BOTH(wet_properties_px, A4),
    BOTH(thermal_conductivity_rho_t, D2),
    BOTH(region2_metastable, S2),
    BOTH(dielectric_constant, D2),
    BOTH(refractive_index, D3),
};

typedef union out {
  rm_steam_state s;
  rm_steam_state_f32 sf;
  double d;
  float f;
  int32_t i;
  double a[4];
  float af[4];
} out;

static const entry *find(const char *name) {
  size_t i;
  for (i = 0; i < sizeof TABLE / sizeof TABLE[0]; i++) {
    if (strcmp(TABLE[i].name, name) == 0) {
      return &TABLE[i];
    }
  }
  return NULL;
}

static int arity(enum kind k) {
  if (k == D3) {
    return 3;
  }
  return (k == S1 || k == D1) ? 1 : 2;
}

/* Run one entry. Writes the status and fills the result vector; returns its length. */
static int run(const entry *e, const double *x, out *o, rm_steam_error_detail *det, int32_t *code) {
  const int one = arity(e->kind) == 1;
  const int single = e->single;
  const float f0 = (float)x[0];
  const float f1 = one ? 0.0f : (float)x[1];
  const float f2 = arity(e->kind) == 3 ? (float)x[2] : 0.0f;
  switch (e->kind) {
  case S1:
    *code = single ? ((int32_t(*)(float, rm_steam_state_f32 *, rm_steam_error_detail *))e->fn)(f0, &o->sf, det)
                   : ((int32_t(*)(double, rm_steam_state *, rm_steam_error_detail *))e->fn)(x[0], &o->s, det);
    return 10;
  case S2:
    *code = single ? ((int32_t(*)(float, float, rm_steam_state_f32 *, rm_steam_error_detail *))e->fn)(f0, f1, &o->sf, det)
                   : ((int32_t(*)(double, double, rm_steam_state *, rm_steam_error_detail *))e->fn)(x[0], x[1], &o->s, det);
    return 10;
  case D1:
    *code = single ? ((int32_t(*)(float, float *, rm_steam_error_detail *))e->fn)(f0, &o->f, det)
                   : ((int32_t(*)(double, double *, rm_steam_error_detail *))e->fn)(x[0], &o->d, det);
    return 1;
  case D2:
    *code = single ? ((int32_t(*)(float, float, float *, rm_steam_error_detail *))e->fn)(f0, f1, &o->f, det)
                   : ((int32_t(*)(double, double, double *, rm_steam_error_detail *))e->fn)(x[0], x[1], &o->d, det);
    return 1;
  case D3:
    *code = single ? ((int32_t(*)(float, float, float, float *, rm_steam_error_detail *))e->fn)(f0, f1, f2, &o->f, det)
                   : ((int32_t(*)(double, double, double, double *, rm_steam_error_detail *))e->fn)(x[0], x[1], x[2], &o->d, det);
    return 1;
  case I2:
    *code = single ? ((int32_t(*)(float, float, int32_t *, rm_steam_error_detail *))e->fn)(f0, f1, &o->i, det)
                   : ((int32_t(*)(double, double, int32_t *, rm_steam_error_detail *))e->fn)(x[0], x[1], &o->i, det);
    return 1;
  case A3:
    *code = single ? ((int32_t(*)(float, float, float(*)[3], rm_steam_error_detail *))e->fn)(f0, f1, (float(*)[3])o->af, det)
                   : ((int32_t(*)(double, double, double(*)[3], rm_steam_error_detail *))e->fn)(x[0], x[1], (double(*)[3])o->a, det);
    return 3;
  default:
    *code = single ? ((int32_t(*)(float, float, float(*)[4], rm_steam_error_detail *))e->fn)(f0, f1, (float(*)[4])o->af, det)
                   : ((int32_t(*)(double, double, double(*)[4], rm_steam_error_detail *))e->fn)(x[0], x[1], (double(*)[4])o->a, det);
    return 4;
  }
}

static double value_at(const entry *e, const out *o, int k) {
  if (e->kind == I2) {
    return (double)o->i;
  }
  if (e->kind == S1 || e->kind == S2) {
    const double *d = &o->s.p;
    const float *f = &o->sf.p;
    return e->single ? (double)f[k] : d[k];
  }
  if (e->kind == D1 || e->kind == D2 || e->kind == D3) {
    return e->single ? (double)o->f : o->d;
  }
  return e->single ? (double)o->af[k] : o->a[k];
}

/* rm_call(name, args): list(status = int, field = chr, position = int, values = dbl). */
SEXP rm_call(SEXP name, SEXP args) {
  const entry *e;
  rm_steam_error_detail det;
  out o;
  int32_t code = 0;
  int n, k;
  SEXP res, names, vals;
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) {
    Rf_error("name must be one string");
  }
  e = find(CHAR(STRING_ELT(name, 0)));
  if (e == NULL) {
    Rf_error("unknown function");
  }
  if (TYPEOF(args) != REALSXP || XLENGTH(args) != arity(e->kind)) {
    Rf_error("wrong number of arguments");
  }
  memset(&det, 0, sizeof det);
  memset(&o, 0, sizeof o);
  n = run(e, REAL(args), &o, &det, &code);
  det.field[sizeof det.field - 1] = '\0';
  res = PROTECT(Rf_allocVector(VECSXP, 4));
  names = PROTECT(Rf_allocVector(STRSXP, 4));
  SET_STRING_ELT(names, 0, Rf_mkChar("status"));
  SET_STRING_ELT(names, 1, Rf_mkChar("field"));
  SET_STRING_ELT(names, 2, Rf_mkChar("kind"));
  SET_STRING_ELT(names, 3, Rf_mkChar("values"));
  Rf_setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(code));
  SET_VECTOR_ELT(res, 1, Rf_mkString(code == 0 ? "" : det.field));
  SET_VECTOR_ELT(res, 2, Rf_mkString(rm_steam_error_kind_name(code)));
  vals = PROTECT(Rf_allocVector(REALSXP, code == 0 ? n : 0));
  for (k = 0; code == 0 && k < n; k++) {
    REAL(vals)[k] = value_at(e, &o, k);
  }
  SET_VECTOR_ELT(res, 3, vals);
  UNPROTECT(3);
  return res;
}

SEXP rm_version(void) { return Rf_mkString(rm_steam_version()); }

static const R_CallMethodDef CALLS[] = {
    {"rm_call", (DL_FUNC)&rm_call, 2},
    {"rm_version", (DL_FUNC)&rm_version, 0},
    {NULL, NULL, 0},
};

void R_init_ricemathsteam(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
