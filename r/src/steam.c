/* .Call wrappers over the C library (ricemath_steam.h). One entry point calls any function by name. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_steam.h"
#include "ricemath_steam_uncertain.h"
#include "ricemath_steam_bulk.h"

enum kind { S1, S2, D1, D2, D3, I2, A2, A3, A4 };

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
    F64(ionization_pkw, D2),
    F64(ionization_pkw_pt, D2),
    F64(ionization_pkw_saturated_liquid, D1),
    F64(neutral_ph, D2),
    F64(pressures_ts, A2),
    F64(state_hs, S2),
    F64(state_pv, S2),
    F64(state_px, S2),
    F64(state_trho, S2),
    F64(state_ts, S2),
    F64(state_tv, S2),
    F64(state_tx, S2),
    F64(thermal_conductivity, D2),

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
  case A2:
    *code = ((int32_t(*)(double, double, double(*)[2], rm_steam_error_detail *))e->fn)(x[0], x[1], (double(*)[2])o->a, det);
    return 2;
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

typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, int32_t *,
                           double *, rm_steam_error_detail *);

typedef struct prop_entry {
  const char *name;
  int inputs;
  int outputs;
  prop_fn f64;
  prop_fn f32;
} prop_entry;

#define PROP(n, i, o) {#n, i, o, rm_steam_##n##_propagate, rm_steam_##n##_propagate_f32}

static const prop_entry PROPS[] = {
    PROP(region1, 2, 10),
    PROP(region2, 2, 10),
    PROP(region3, 2, 10),
    PROP(region5, 2, 10),
    PROP(state_pt, 2, 10),
    PROP(saturated_liquid, 1, 10),
    PROP(saturated_vapor, 1, 10),
    PROP(saturation_pressure, 1, 1),
    PROP(saturation_temperature, 1, 1),
    PROP(b23_pressure, 1, 1),
    PROP(b23_temperature, 1, 1),
    PROP(surface_tension, 1, 1),
    PROP(viscosity, 2, 1),
    PROP(thermal_conductivity_background, 2, 1),
    PROP(thermal_conductivity, 2, 1),
    PROP(saturation_pressure_slope, 1, 1),
    PROP(saturation_temperature_slope, 1, 1),
    PROP(vaporization_enthalpy, 1, 1),
    PROP(region3_pt, 2, 10),
    PROP(saturated_liquid_region3, 1, 10),
    PROP(saturated_vapor_region3, 1, 10),
    PROP(region5_thermal_coefficients, 2, 3),
    PROP(region5_ph, 2, 10),
    PROP(region5_ps, 2, 10),
    PROP(state_ph, 2, 10),
    PROP(state_ps, 2, 10),
    PROP(thermal_coefficients_pt, 2, 3),
    PROP(quality_ph, 2, 1),
    PROP(quality_ps, 2, 1),
    PROP(wet_properties_px, 2, 4),
    PROP(thermal_conductivity_rho_t, 2, 1),
    PROP(region2_metastable, 2, 10),
    PROP(dielectric_constant, 2, 1),
    PROP(refractive_index, 3, 1),
};

static SEXP real_vector(const double *x, int n) {
  SEXP v = PROTECT(Rf_allocVector(REALSXP, n));
  int k;
  for (k = 0; k < n; k++) {
    REAL(v)[k] = x[k];
  }
  UNPROTECT(1);
  return v;
}

/* rm_propagate(name, value, std_dev, corr): corr is NULL or the n*n row-major correlation.
 * Returns list(status, field, kind, values, notes, texts, grad); grad is outputs*n row-major. */
SEXP rm_propagate(SEXP name, SEXP value, SEXP std_dev, SEXP corr) {
  const char *text;
  size_t len, k, i;
  int single = 0;
  const prop_entry *e = NULL;
  rm_steam_error_detail det;
  double out_value[10], out_std[10], out_grad[30];
  int32_t out_note[10], code;
  SEXP res, names, notes, texts;
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) {
    Rf_error("name must be one string");
  }
  text = CHAR(STRING_ELT(name, 0));
  len = strlen(text);
  if (len > 4 && strcmp(text + len - 4, "_f32") == 0) {
    single = 1;
    len -= 4;
  }
  for (i = 0; i < sizeof PROPS / sizeof PROPS[0]; i++) {
    if (strlen(PROPS[i].name) == len && strncmp(PROPS[i].name, text, len) == 0) {
      e = &PROPS[i];
    }
  }
  if (e == NULL) {
    Rf_error("unknown function");
  }
  if (TYPEOF(value) != REALSXP || TYPEOF(std_dev) != REALSXP || XLENGTH(value) != e->inputs ||
      XLENGTH(std_dev) != e->inputs) {
    Rf_error("wrong number of arguments");
  }
  if (corr != R_NilValue && (TYPEOF(corr) != REALSXP || XLENGTH(corr) != e->inputs * e->inputs)) {
    Rf_error("wrong size of the correlation matrix");
  }
  memset(&det, 0, sizeof det);
  memset(out_value, 0, sizeof out_value);
  memset(out_std, 0, sizeof out_std);
  memset(out_grad, 0, sizeof out_grad);
  memset(out_note, 0, sizeof out_note);
  code = (single ? e->f32 : e->f64)(REAL(value), REAL(std_dev), corr == R_NilValue ? NULL : REAL(corr),
                                    out_value, out_std, out_note, out_grad, &det);
  det.field[sizeof det.field - 1] = '\0';
  res = PROTECT(Rf_allocVector(VECSXP, 7));
  names = PROTECT(Rf_allocVector(STRSXP, 7));
  SET_STRING_ELT(names, 0, Rf_mkChar("status"));
  SET_STRING_ELT(names, 1, Rf_mkChar("field"));
  SET_STRING_ELT(names, 2, Rf_mkChar("kind"));
  SET_STRING_ELT(names, 3, Rf_mkChar("values"));
  SET_STRING_ELT(names, 4, Rf_mkChar("notes"));
  SET_STRING_ELT(names, 5, Rf_mkChar("texts"));
  SET_STRING_ELT(names, 6, Rf_mkChar("grad"));
  Rf_setAttrib(res, R_NamesSymbol, names);
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(code));
  SET_VECTOR_ELT(res, 1, Rf_mkString(code == 0 ? "" : det.field));
  SET_VECTOR_ELT(res, 2, Rf_mkString(rm_steam_error_kind_name(code)));
  if (code == 0) {
    const int m = e->outputs;
    notes = PROTECT(Rf_allocVector(INTSXP, m));
    texts = PROTECT(Rf_allocVector(STRSXP, m));
    for (k = 0; k < (size_t)m; k++) {
      const char *t = out_note[k] != 0 ? rm_steam_note_text(out_note[k]) : "";
      INTEGER(notes)[k] = (int)out_note[k];
      SET_STRING_ELT(texts, (R_xlen_t)k, Rf_mkChar(t != NULL ? t : ""));
    }
    SET_VECTOR_ELT(res, 3, real_vector(out_value, m));
    SET_VECTOR_ELT(res, 4, notes);
    SET_VECTOR_ELT(res, 5, texts);
    SET_VECTOR_ELT(res, 6, real_vector(out_grad, m * e->inputs));
    UNPROTECT(2);
  } else {
    SET_VECTOR_ELT(res, 3, Rf_allocVector(REALSXP, 0));
    SET_VECTOR_ELT(res, 4, Rf_allocVector(INTSXP, 0));
    SET_VECTOR_ELT(res, 5, Rf_allocVector(STRSXP, 0));
    SET_VECTOR_ELT(res, 6, Rf_allocVector(REALSXP, 0));
  }
  UNPROTECT(2);
  return res;
}

/* Calls of rm_steam_call_batch made so far; a test reads it to prove one call for a whole column. */
static int bulk_calls = 0;

SEXP rm_bulk_calls(void) { return Rf_ScalarInteger(bulk_calls); }

/* Look a field up by name in a list; R_NilValue when it is not there. */
static SEXP field(SEXP list, const char *name) {
  SEXP names = Rf_getAttrib(list, R_NamesSymbol);
  R_xlen_t i;
  if (TYPEOF(list) != VECSXP || TYPEOF(names) != STRSXP) {
    return R_NilValue;
  }
  for (i = 0; i < XLENGTH(list); i++) {
    if (strcmp(CHAR(STRING_ELT(names, i)), name) == 0) {
      return VECTOR_ELT(list, i);
    }
  }
  return R_NilValue;
}

static SEXP named_list(const char *const *names, R_xlen_t n) {
  SEXP res = PROTECT(Rf_allocVector(VECSXP, n));
  SEXP nm = PROTECT(Rf_allocVector(STRSXP, n));
  R_xlen_t i;
  for (i = 0; i < n; i++) {
    SET_STRING_ELT(nm, i, Rf_mkChar(names[i]));
  }
  Rf_setAttrib(res, R_NamesSymbol, nm);
  UNPROTECT(2);
  return res;
}

static double num(SEXP x) { return (TYPEOF(x) == REALSXP && XLENGTH(x) == 1) ? REAL(x)[0] : NA_REAL; }

static SEXP real_or_na(double v) { return Rf_ScalarReal(ISNAN(v) ? NA_REAL : v); }

/* A summary of the library as an R list; "state" is private (raw bytes), used only by the merge. */
static SEXP summary_to_r(const rm_steam_summary *s) {
  static const char *const names[] = {"count", "failed", "mean", "variance", "std_dev",
                                      "min_row", "min", "max_row", "max", "state"};
  SEXP res = PROTECT(named_list(names, 10));
  SEXP state = PROTECT(Rf_allocVector(RAWSXP, (R_xlen_t)sizeof s->state));
  memcpy(RAW(state), s->state, sizeof s->state);
  SET_VECTOR_ELT(res, 0, Rf_ScalarReal((double)s->count));
  SET_VECTOR_ELT(res, 1, Rf_ScalarReal((double)s->failed));
  SET_VECTOR_ELT(res, 2, real_or_na(s->mean));
  SET_VECTOR_ELT(res, 3, real_or_na(s->variance));
  SET_VECTOR_ELT(res, 4, real_or_na(s->std_dev));
  SET_VECTOR_ELT(res, 5, s->has_min ? Rf_ScalarReal((double)s->min_row) : Rf_ScalarReal(NA_REAL));
  SET_VECTOR_ELT(res, 6, s->has_min ? Rf_ScalarReal(s->min) : Rf_ScalarReal(NA_REAL));
  SET_VECTOR_ELT(res, 7, s->has_max ? Rf_ScalarReal((double)s->max_row) : Rf_ScalarReal(NA_REAL));
  SET_VECTOR_ELT(res, 8, s->has_max ? Rf_ScalarReal(s->max) : Rf_ScalarReal(NA_REAL));
  SET_VECTOR_ELT(res, 9, state);
  UNPROTECT(2);
  return res;
}

static void summary_from_r(SEXP x, rm_steam_summary *s) {
  SEXP state = field(x, "state");
  memset(s, 0, sizeof *s);
  s->size = sizeof *s;
  if (TYPEOF(state) != RAWSXP || (size_t)XLENGTH(state) != sizeof s->state) {
    Rf_error("a summary needs the field state of the library");
  }
  memcpy(s->state, RAW(state), sizeof s->state);
  s->count = (uint64_t)num(field(x, "count"));
  s->failed = (uint64_t)num(field(x, "failed"));
  s->mean = num(field(x, "mean"));
  s->variance = num(field(x, "variance"));
  s->std_dev = num(field(x, "std_dev"));
  s->has_min = !ISNAN(num(field(x, "min")));
  s->has_max = !ISNAN(num(field(x, "max")));
  s->min_row = s->has_min ? (uint64_t)num(field(x, "min_row")) : 0;
  s->max_row = s->has_max ? (uint64_t)num(field(x, "max_row")) : 0;
  s->min = s->has_min ? num(field(x, "min")) : 0.0;
  s->max = s->has_max ? num(field(x, "max")) : 0.0;
}

static SEXP counts_to_r(const uint64_t *c, size_t n) {
  SEXP res = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
  size_t i;
  for (i = 0; i < n; i++) {
    REAL(res)[i] = (double)c[i];
  }
  UNPROTECT(1);
  return res;
}

/* The filled structure as the list that the R wrapper reads (and that rm_stats_merge takes). */
static SEXP stats_to_r(const rm_steam_bulk_stats *st) {
  static const char *const names[] = {"column", "first_row", "summary", "limits", "below", "at_or_above",
                                      "bins", "low", "high", "counts", "hist_below", "hist_above", "groups"};
  SEXP res = PROTECT(named_list(names, 13));
  SEXP lim = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)st->n_limits));
  SEXP groups = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)st->n_groups));
  size_t k;
  for (k = 0; k < st->n_limits; k++) {
    REAL(lim)[k] = st->limits[k];
  }
  for (k = 0; k < st->n_groups; k++) {
    SET_VECTOR_ELT(groups, (R_xlen_t)k, summary_to_r(&st->groups[k]));
  }
  SET_VECTOR_ELT(res, 0, Rf_ScalarReal((double)st->column));
  SET_VECTOR_ELT(res, 1, Rf_ScalarReal((double)st->first_row));
  SET_VECTOR_ELT(res, 2, summary_to_r(&st->summary));
  SET_VECTOR_ELT(res, 3, lim);
  SET_VECTOR_ELT(res, 4, counts_to_r(st->below, st->n_limits));
  SET_VECTOR_ELT(res, 5, counts_to_r(st->at_or_above, st->n_limits));
  SET_VECTOR_ELT(res, 6, Rf_ScalarReal((double)st->bins));
  SET_VECTOR_ELT(res, 7, Rf_ScalarReal(st->low));
  SET_VECTOR_ELT(res, 8, Rf_ScalarReal(st->high));
  SET_VECTOR_ELT(res, 9, counts_to_r(st->bin_counts, st->bins));
  SET_VECTOR_ELT(res, 10, Rf_ScalarReal((double)st->hist_below));
  SET_VECTOR_ELT(res, 11, Rf_ScalarReal((double)st->hist_above));
  SET_VECTOR_ELT(res, 12, groups);
  UNPROTECT(3);
  return res;
}

/* Memory of one structure; R_alloc frees it at the end of the .Call. */
static void stats_arrays(rm_steam_bulk_stats *st, size_t n_limits, size_t bins, size_t n_groups) {
  memset(st, 0, sizeof *st);
  st->size = sizeof *st;
  st->n_limits = n_limits;
  st->bins = bins;
  st->n_groups = n_groups;
  st->limits = (double *)R_alloc(n_limits + 1, sizeof(double));
  st->below = (uint64_t *)R_alloc(n_limits + 1, sizeof(uint64_t));
  st->at_or_above = (uint64_t *)R_alloc(n_limits + 1, sizeof(uint64_t));
  st->bin_counts = (uint64_t *)R_alloc(bins + 1, sizeof(uint64_t));
  st->groups = (rm_steam_summary *)R_alloc(n_groups + 1, sizeof(rm_steam_summary));
  memset((void *)st->below, 0, (n_limits + 1) * sizeof(uint64_t));
  memset((void *)st->at_or_above, 0, (n_limits + 1) * sizeof(uint64_t));
  memset((void *)st->bin_counts, 0, (bins + 1) * sizeof(uint64_t));
  memset((void *)st->groups, 0, (n_groups + 1) * sizeof(rm_steam_summary));
}

/* Rebuild the structure from the list that stats_to_r made. */
static void stats_from_r(SEXP x, rm_steam_bulk_stats *st) {
  SEXP lim = field(x, "limits"), below = field(x, "below"), above = field(x, "at_or_above");
  SEXP counts = field(x, "counts"), groups = field(x, "groups");
  size_t k, n_l, bins, n_g;
  if (TYPEOF(lim) != REALSXP || TYPEOF(below) != REALSXP || TYPEOF(above) != REALSXP ||
      TYPEOF(counts) != REALSXP || TYPEOF(groups) != VECSXP) {
    Rf_error("not a statistics object of the library");
  }
  n_l = (size_t)XLENGTH(lim);
  bins = (size_t)XLENGTH(counts);
  n_g = (size_t)XLENGTH(groups);
  if ((size_t)XLENGTH(below) != n_l || (size_t)XLENGTH(above) != n_l) {
    Rf_error("not a statistics object of the library");
  }
  stats_arrays(st, n_l, bins, n_g);
  st->column = (size_t)num(field(x, "column"));
  st->first_row = (uint64_t)num(field(x, "first_row"));
  summary_from_r(field(x, "summary"), &st->summary);
  for (k = 0; k < n_l; k++) {
    ((double *)st->limits)[k] = REAL(lim)[k];
    st->below[k] = (uint64_t)REAL(below)[k];
    st->at_or_above[k] = (uint64_t)REAL(above)[k];
  }
  for (k = 0; k < bins; k++) {
    st->bin_counts[k] = (uint64_t)REAL(counts)[k];
  }
  for (k = 0; k < n_g; k++) {
    summary_from_r(VECTOR_ELT(groups, (R_xlen_t)k), &st->groups[k]);
  }
  st->low = num(field(x, "low"));
  st->high = num(field(x, "high"));
  st->hist_below = (uint64_t)num(field(x, "hist_below"));
  st->hist_above = (uint64_t)num(field(x, "hist_above"));
}

/* Add the second statistics to the first (same shape); the library does the arithmetic. */
SEXP rm_stats_merge(SEXP a, SEXP b) {
  rm_steam_bulk_stats ta, tb;
  int32_t code;
  stats_from_r(a, &ta);
  stats_from_r(b, &tb);
  code = rm_steam_stats_merge(&ta, &tb);
  if (code != 0) {
    Rf_error("statistics cannot be merged (code %d): the shapes differ", (int)code);
  }
  return stats_to_r(&ta);
}

/* One call for a whole column: inputs is a list of double vectors; opts is NULL or the statistics
   request list(column, first_row, limits, bins, low, high, group_ids, values). Returns
   list(code, status, values, stats). */
SEXP rm_bulk(SEXP name, SEXP inputs, SEXP opts) {
  size_t n_in = 0, n_out = 0, rows = 1, i, k;
  const double *in_ptr[16];
  size_t in_len[16];
  double *out_ptr[16];
  double dummy = 0.0;
  int32_t id, code, dummy_status = 0;
  int want_values = 1;
  rm_steam_bulk_stats st;
  SEXP res, names, status, values, stats_r = R_NilValue;
  if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1 || TYPEOF(inputs) != VECSXP) {
    Rf_error("bulk call needs a function name and a list of columns");
  }
  id = rm_steam_function_id(CHAR(STRING_ELT(name, 0)));
  if (id < 0 || rm_steam_function_shape(id, &n_in, &n_out) != 0) {
    Rf_error("unknown function");
  }
  if ((size_t)XLENGTH(inputs) != n_in || n_in > 16 || n_out > 16) {
    Rf_error("wrong number of input columns");
  }
  for (i = 0; i < n_in; i++) {
    SEXP col = VECTOR_ELT(inputs, (R_xlen_t)i);
    if (TYPEOF(col) != REALSXP) {
      Rf_error("each column must be a numeric vector");
    }
    in_len[i] = (size_t)XLENGTH(col);
    in_ptr[i] = in_len[i] == 0 ? &dummy : REAL(col);
  }
  for (i = 0; i < n_in; i++) {
    if (in_len[i] != 1) {
      rows = in_len[i];
      break;
    }
  }
  if (opts != R_NilValue) {
    SEXP lim = field(opts, "limits"), ids = field(opts, "group_ids");
    size_t n_l = TYPEOF(lim) == REALSXP ? (size_t)XLENGTH(lim) : 0;
    size_t bins = (size_t)num(field(opts, "bins")), n_ids = TYPEOF(ids) == INTSXP ? (size_t)XLENGTH(ids) : 0;
    size_t n_g = 0;
    uint32_t *c_ids = (uint32_t *)R_alloc(n_ids + 1, sizeof(uint32_t));
    if (n_l > 16) {
      Rf_error("at most 16 limits");
    }
    for (k = 0; k < n_ids; k++) {
      if (INTEGER(ids)[k] == NA_INTEGER || INTEGER(ids)[k] < 0 || INTEGER(ids)[k] > 63) {
        Rf_error("group numbers are 0 to 63");
      }
      c_ids[k] = (uint32_t)INTEGER(ids)[k];
      if ((size_t)c_ids[k] + 1 > n_g) {
        n_g = (size_t)c_ids[k] + 1;
      }
    }
    stats_arrays(&st, n_l, bins, n_g);
    for (k = 0; k < n_l; k++) {
      ((double *)st.limits)[k] = REAL(lim)[k];
    }
    st.column = (size_t)num(field(opts, "column"));
    st.first_row = (uint64_t)num(field(opts, "first_row"));
    st.low = num(field(opts, "low"));
    st.high = num(field(opts, "high"));
    st.group_ids = c_ids;
    st.n_group_ids = n_ids;
    want_values = Rf_asLogical(field(opts, "values")) != 0;
  }
  res = PROTECT(Rf_allocVector(VECSXP, 4));
  names = PROTECT(Rf_allocVector(STRSXP, 4));
  SET_STRING_ELT(names, 0, Rf_mkChar("code"));
  SET_STRING_ELT(names, 1, Rf_mkChar("status"));
  SET_STRING_ELT(names, 2, Rf_mkChar("values"));
  SET_STRING_ELT(names, 3, Rf_mkChar("stats"));
  Rf_setAttrib(res, R_NamesSymbol, names);
  status = PROTECT(Rf_allocVector(INTSXP, (R_xlen_t)rows));
  values = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)n_out));
  for (k = 0; k < n_out; k++) {
    SEXP col = Rf_allocVector(REALSXP, want_values ? (R_xlen_t)rows : 0);
    SET_VECTOR_ELT(values, (R_xlen_t)k, col);
    out_ptr[k] = (rows == 0 || !want_values) ? &dummy : REAL(col);
  }
  bulk_calls++;
  if (opts == R_NilValue) {
    code = rm_steam_call_batch(id, rows, in_ptr, in_len, out_ptr, rows == 0 ? &dummy_status : INTEGER(status));
  } else {
    double *outs[16];
    for (k = 0; k < n_out; k++) {
      outs[k] = want_values ? out_ptr[k] : NULL;
    }
    code = rm_steam_call_batch_stats(id, rows, in_ptr, in_len, outs, rows == 0 ? &dummy_status : INTEGER(status), &st);
    if (code == 0) {
      stats_r = stats_to_r(&st);
    }
  }
  PROTECT(stats_r);
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(code));
  SET_VECTOR_ELT(res, 1, status);
  SET_VECTOR_ELT(res, 2, values);
  SET_VECTOR_ELT(res, 3, stats_r);
  UNPROTECT(5);
  return res;
}

SEXP rm_version(void) { return Rf_mkString(rm_steam_version()); }

SEXP rm_function_count(void) { return Rf_ScalarInteger(rm_steam_function_count()); }

SEXP rm_summary_merge(SEXP a, SEXP b) {
  rm_steam_summary ta, tb;
  int32_t code;
  summary_from_r(a, &ta);
  summary_from_r(b, &tb);
  code = rm_steam_summary_merge(&ta, &tb);
  if (code != 0) {
    Rf_error("summaries cannot be merged (code %d)", (int)code);
  }
  return summary_to_r(&ta);
}

/* R validates names/codes and scalar inputs before this registered entry. */
SEXP rm_property(SEXP labels, SEXP values, SEXP text) {
  static const char *const names[] = {"status", "field", "kind", "values"};
  rm_steam_error_detail det;
  double result = 0.0;
  int32_t code;
  SEXP res;
  if (TYPEOF(labels) != VECSXP || XLENGTH(labels) != 3 ||
      TYPEOF(values) != REALSXP || XLENGTH(values) != 2) {
    Rf_error("property needs three identifiers and two values");
  }
  memset(&det, 0, sizeof det);
  if (Rf_asLogical(text) == 1) {
    int i;
    for (i = 0; i < 3; i++) {
      SEXP label = VECTOR_ELT(labels, i);
      if (TYPEOF(label) != STRSXP || XLENGTH(label) != 1 || STRING_ELT(label, 0) == NA_STRING) {
        Rf_error("property names must be one non-missing string");
      }
    }
    code = rm_steam_property_text(CHAR(STRING_ELT(VECTOR_ELT(labels, 0), 0)),
                                 CHAR(STRING_ELT(VECTOR_ELT(labels, 1), 0)), REAL(values)[0],
                                 CHAR(STRING_ELT(VECTOR_ELT(labels, 2), 0)), REAL(values)[1], &result, &det);
  } else {
    int32_t ids[3];
    int i;
    for (i = 0; i < 3; i++) {
      double id = Rf_asReal(VECTOR_ELT(labels, i));
      if (!R_FINITE(id) || id < 0 || id > 14 || id != (double)(int32_t)id) {
        Rf_error("property codes must be integers from 0 to 14");
      }
      ids[i] = (int32_t)id;
    }
    code = rm_steam_property(ids[0], ids[1], REAL(values)[0], ids[2], REAL(values)[1], &result, &det);
  }
  det.field[sizeof det.field - 1] = '\0';
  res = PROTECT(named_list(names, 4));
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(code));
  SET_VECTOR_ELT(res, 1, Rf_mkString(code == 0 ? "" : det.field));
  SET_VECTOR_ELT(res, 2, Rf_mkString(rm_steam_error_kind_name(code)));
  SET_VECTOR_ELT(res, 3, real_vector(&result, code == 0 ? 1 : 0));
  UNPROTECT(1);
  return res;
}

static const R_CallMethodDef CALLS[] = {
    {"rm_function_count", (DL_FUNC)&rm_function_count, 0},
    {"rm_summary_merge", (DL_FUNC)&rm_summary_merge, 2},
    {"rm_property", (DL_FUNC)&rm_property, 3},
    {"rm_call", (DL_FUNC)&rm_call, 2},
    {"rm_propagate", (DL_FUNC)&rm_propagate, 4},
    {"rm_version", (DL_FUNC)&rm_version, 0},
    {"rm_bulk", (DL_FUNC)&rm_bulk, 3},
    {"rm_stats_merge", (DL_FUNC)&rm_stats_merge, 2},
    {"rm_bulk_calls", (DL_FUNC)&rm_bulk_calls, 0},
    {NULL, NULL, 0},
};

void R_init_ricemathsteam(DllInfo *dll) {
  R_registerRoutines(dll, NULL, CALLS, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
