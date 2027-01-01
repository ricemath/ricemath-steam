/* MEX gateway of the ricemath.steam functions: one translation unit over the C library.
 * Call: ricemath_steam_mex(name, arg1, ...), or the commands 'version' and 'functions'.
 * Bulk: [outs, status] = ricemath_steam_mex('bulk', name, col1, ...) makes one library call for the
 * whole column; ricemath_steam_mex('bulk_calls') is the number of such calls so far.
 * Real arrays in, broadcast, input shape kept; single input calls the _f32 export.
 */
#include <float.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_steam_bulk.h"
#include "ricemath_steam_mex_table.h"

#define RMX_MAXDIM 32
#define RMX_MAXIN 5
#define RMX_MAXOUT 10
#define RMX_ID "invalid_input"

static void fail(const char *kind, const char *text)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:steam:%s", kind);
    mexErrMsgIdAndTxt(id, "%s", text);
}

static mxArray *error_detail(int32_t code, const rm_steam_error_detail *d)
{
    const char *names[] = {"status", "kind_name", "code", "set", "field", "reason"};
    mxArray *s = mxCreateStructMatrix(1, 1, 6, names);
    mxSetField(s, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(s, 0, "kind_name", mxCreateString(rm_steam_error_kind_name(code)));
    mxSetField(s, 0, "code", mxCreateDoubleScalar((double)d->code));
    mxSetField(s, 0, "set", mxCreateDoubleScalar((double)d->set));
    mxSetField(s, 0, "field", mxCreateString(d->field));
    mxSetField(s, 0, "reason", mxCreateString(d->reason));
    const char *optional[] = {"expected", "found", "index", "expected_value", "found_value"};
    for (unsigned int i = 0; i < 5; i++) {
        if ((d->set & (1u << i)) != 0) {
            (void)mxAddField(s, optional[i]);
            if (i < 3) {
                const uint64_t values[] = {d->expected, d->found, d->index};
                mxArray *v = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                *(uint64_t *)mxGetData(v) = values[i];
                mxSetField(s, 0, optional[i], v);
            } else {
                mxSetField(s, 0, optional[i], mxCreateDoubleScalar(
                    i == 3 ? d->expected_value : d->found_value));
            }
        }
    }
    return s;
}

static double element(const mxArray *m, mwSize i)
{
    if (mxIsSingle(m)) {
        const float *f = (const float *)mxGetData(m);
        return (double)f[i];
    }
    return mxGetPr(m)[i];
}

static void store(const mxArray *m, int single, mwSize i, double v)
{
    if (single) {
        float *f = (float *)mxGetData(m);
        f[i] = (float)v;
    } else {
        mxGetPr(m)[i] = v;
    }
}

static int same_shape(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

/* Checks the arguments; returns the array that gives the shape; sets single. */
static const mxArray *check_args(const rmx_entry *e, const mxArray *const *args, int *single)
{
    const mxArray *src = args[0];
    *single = 0;
    for (int j = 0; j < e->nin; j++) {
        const mxArray *m = args[j];
        if (!mxIsNumeric(m) || mxIsComplex(m) || !(mxIsDouble(m) || mxIsSingle(m))) {
            fail(RMX_ID, "arguments must be real double or single arrays");
        }
        *single = *single || mxIsSingle(m);
        if (mxGetNumberOfElements(src) == 1) {
            src = m;
        }
    }
    for (int j = 0; j < e->nin; j++) {
        if (mxGetNumberOfElements(args[j]) != 1 && !same_shape(src, args[j])) {
            fail(RMX_ID, "array arguments must have the same size or be scalars");
        }
    }
    if (mxGetNumberOfDimensions(src) >= RMX_MAXDIM) {
        fail(RMX_ID, "too many dimensions");
    }
    return src;
}

static mxArray *evaluate_elements(const rmx_entry *e, const mxArray *const *args,
    int single, mxArray **outs, mwSize n)
{
    for (mwSize i = 0; i < n; i++) {
        double a[RMX_MAXIN] = {0.0};
        double res[RMX_MAXOUT] = {0.0};
        rm_steam_error_detail d;
        (void)memset(&d, 0, sizeof d);
        for (int j = 0; j < e->nin; j++) {
            a[j] = element(args[j], mxGetNumberOfElements(args[j]) == 1 ? 0 : i);
        }
        const int32_t code = e->fn(single, a, res, &d);
        if (code != 0) {
            return error_detail(code, &d);
        }
        for (mwSize k = 0; k < (mwSize)e->nout; k++) {
            store(outs[e->is_struct ? k : 0], single, e->is_struct ? i : k * n + i, res[k]);
        }
    }
    return NULL;
}

static mxArray *evaluate(const rmx_entry *e, const mxArray *const *args, mxArray **err)
{
    int single = 0;
    const mxArray *src = check_args(e, args, &single);
    const mwSize n = (mwSize)mxGetNumberOfElements(src);
    const mwSize nout = (mwSize)e->nout;
    mwSize dims[RMX_MAXDIM];
    mwSize nd = mxGetNumberOfDimensions(src);
    memcpy(dims, mxGetDimensions(src), (size_t)nd * sizeof(mwSize));
    const mwSize ndim = nd;
    if (!e->is_struct && nout > 1) {
        if (n == 1 && nd == 2) {
            dims[0] = 1;
            dims[1] = nout;
        } else {
            dims[nd] = nout;
            nd++;
        }
    }
    const mwSize narr = e->is_struct ? nout : 1;
    mxArray *outs[RMX_MAXOUT];
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    for (mwSize k = 0; k < narr; k++) {
        outs[k] = mxCreateNumericArray(e->is_struct ? ndim : nd, dims, cls, mxREAL);
    }
    *err = evaluate_elements(e, args, single, outs, n);
    if (*err != NULL) {
        for (mwSize k = 0; k < narr; k++) {
            mxDestroyArray(outs[k]);
        }
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    *err = mxCreateDoubleMatrix(0, 0, mxREAL);
    if (!e->is_struct) {
        return outs[0];
    }
    const char *names[RMX_MAXOUT];
    for (mwSize k = 0; k < nout; k++) {
        names[k] = rmx_state_fields[k];
    }
    mxArray *s = mxCreateStructMatrix(1, 1, e->nout, names);
    for (mwSize k = 0; k < nout; k++) {
        mxSetFieldByNumber(s, 0, (int)k, outs[k]);
    }
    return s;
}

/* Uncertain path: only reached when the plain path finds an argument that is not a number
 * and that argument is a struct. Inputs count as independent (identity correlation). */
static int is_number(const mxArray *m)
{
    return mxIsNumeric(m) && !mxIsComplex(m) && (mxIsDouble(m) || mxIsSingle(m));
}

static int has_struct(const rmx_entry *e, const mxArray *const *args)
{
    for (int j = 0; j < e->nin; j++) {
        if (!is_number(args[j]) && mxIsStruct(args[j])) {
            return 1;
        }
    }
    return 0;
}

static void fail_input(const char *kind, const char *input, const char *text)
{
    char msg[160];
    (void)snprintf(msg, sizeof msg, "%s of input '%s': %s", kind, input, text);
    fail(strcmp(kind, "std_dev") == 0 ? "invalid_std_dev" : RMX_ID, msg);
}

static double scalar_field(const mxArray *s, const char *field, const char *input)
{
    const mxArray *f = mxGetField(s, 0, field);
    if (f == NULL) {
        fail_input(strcmp(field, "std_dev") == 0 ? "std_dev" : "value", input, "missing");
    } else if (!is_number(f) || mxGetNumberOfElements(f) != 1) {
        fail_input(strcmp(field, "std_dev") == 0 ? "std_dev" : "value", input,
            "must be a real scalar number");
    }
    return element(f, 0);
}

/* Reads one argument: a plain scalar number (std_dev 0) or a struct with value and std_dev. */
static void read_input(const mxArray *m, const char *input, double *value, double *std_dev,
    int *single)
{
    if (is_number(m)) {
        if (mxGetNumberOfElements(m) != 1) {
            fail_input("value", input, "arrays are not allowed next to a struct input");
        }
        *value = element(m, 0);
        *std_dev = 0.0;
        *single = *single || mxIsSingle(m);
        return;
    }
    if (!mxIsStruct(m)) {
        fail(RMX_ID, "arguments must be real double or single arrays or a struct");
    }
    if (mxGetNumberOfElements(m) != 1) {
        fail_input("std_dev", input, "an array of structs is not supported, use a scalar struct");
    }
    *value = scalar_field(m, "value", input);
    *std_dev = scalar_field(m, "std_dev", input);
    if (!(*std_dev >= 0.0) || *std_dev > DBL_MAX) {
        fail_input("std_dev", input, "negative, infinite or NaN");
    }
    *single = *single || mxIsSingle(mxGetField(m, 0, "value"));
}

static mxArray *record(double value, double std_dev, const double *grad, int n)
{
    const char *names[] = {"value", "std_dev", "gradient"};
    mxArray *s = mxCreateStructMatrix(1, 1, 3, names);
    mxArray *g = mxCreateDoubleMatrix(1, (mwSize)n, mxREAL);
    for (int i = 0; i < n; i++) {
        mxGetPr(g)[i] = grad[i];
    }
    mxSetField(s, 0, "value", mxCreateDoubleScalar(value));
    mxSetField(s, 0, "std_dev", mxCreateDoubleScalar(std_dev));
    mxSetField(s, 0, "gradient", g);
    return s;
}

typedef struct {
    double value[RMX_MAXOUT];
    double std_dev[RMX_MAXOUT];
    double grad[RMX_MAXOUT * RMX_MAXIN];
    int32_t note[RMX_MAXOUT];
} rmx_propagated;

/* Warns once per input for a near_limit note and adds the field near_limit to the record. */
static void mark_near_limit(const rmx_entry *e, int32_t note, mxArray *rec, unsigned int *warned)
{
    const int pos = (int)(note / 256) - 1;
    const char *input = (pos >= 0 && pos < e->nin) ? e->in[pos] : "";
    (void)mxAddField(rec, "near_limit");
    mxSetField(rec, 0, "near_limit", mxCreateString(input));
    if (pos < 0 || (*warned & (1u << pos)) == 0) {
        mexWarnMsgIdAndTxt("ricemath:steam:near_limit",
            "%s: near_limit: input '%s' is within 2 standard deviations of a limit", e->name,
            pos >= 0 ? input : "an input");
        *warned |= pos >= 0 ? (1u << pos) : 0u;
    }
}

static mxArray *shape_result(const rmx_entry *e, const rmx_propagated *p)
{
    const int m = e->nout;
    mxArray *outs[RMX_MAXOUT] = {NULL};
    mxArray *reasons = mxCreateStructMatrix(1, 1, 0, NULL);
    unsigned int warned = 0;
    int missing = 0;
    const char *why = "no output is available";
    for (int k = 0; k < m; k++) {
        if (p->note[k] % 256 == RM_STEAM_NOTE_UNAVAILABLE) {
            why = rm_steam_note_text(p->note[k]);
            (void)mxAddField(reasons, e->out[k]);
            mxSetField(reasons, 0, e->out[k], mxCreateString(rm_steam_note_text(p->note[k])));
            missing++;
            continue;
        }
        outs[k] = record(p->value[k], p->std_dev[k], p->grad + (ptrdiff_t)k * e->nin, e->nin);
        if (p->note[k] % 256 == RM_STEAM_NOTE_NEAR_LIMIT) {
            mark_near_limit(e, p->note[k], outs[k], &warned);
        }
    }
    if (missing == m) {
        mexErrMsgIdAndTxt("ricemath:steam:no_value", "%s: unavailable: %s", e->name, why);
    }
    if (m == 1) {
        mxDestroyArray(reasons);
        return outs[0];
    }
    mxArray *s = mxCreateStructMatrix(1, 1, 0, NULL);
    for (int k = 0; k < m; k++) {
        if (outs[k] != NULL) {
            (void)mxAddField(s, e->out[k]);
            mxSetField(s, 0, e->out[k], outs[k]);
        }
    }
    if (missing > 0) {
        (void)mxAddField(s, "unavailable");
        mxSetField(s, 0, "unavailable", reasons);
    } else {
        mxDestroyArray(reasons);
    }
    return s;
}

static mxArray *evaluate_uncertain(const rmx_entry *e, const mxArray *const *args, mxArray **err)
{
    double value[RMX_MAXIN] = {0.0};
    double std_dev[RMX_MAXIN] = {0.0};
    int single = 0;
    rmx_propagated p;
    rm_steam_error_detail d;
    (void)memset(&p, 0, sizeof p);
    (void)memset(&d, 0, sizeof d);
    for (int j = 0; j < e->nin; j++) {
        read_input(args[j], e->in[j], &value[j], &std_dev[j], &single);
    }
    const int32_t code = e->prop(single, value, std_dev, p.value, p.std_dev, p.note, p.grad, &d);
    if (code != 0) {
        *err = error_detail(code, &d);
        return mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    *err = mxCreateDoubleMatrix(0, 0, mxREAL);
    return shape_result(e, &p);
}

static mxArray *list_functions(void)
{
    mxArray *c = mxCreateCellMatrix(1, RMX_COUNT);
    for (int i = 0; i < RMX_COUNT; i++) {
        mxSetCell(c, (mwIndex)i, mxCreateString(rmx_table[i].name));
    }
    return c;
}

#define RMX_MAXCOL 16

static int bulk_calls;

/* Read the input columns of a bulk call; return the number of rows, or -1 after a failure. */
static long bulk_inputs(size_t n_in, const mxArray *prhs[], const double *in_ptr[], size_t lens[])
{
    static const double dummy_in = 0.0;
    long rows = 1;
    for (size_t i = 0; i < n_in; i++) {
        const mxArray *col = prhs[i];
        if (!mxIsDouble(col) || mxIsComplex(col)) {
            fail(RMX_ID, "each column must be a real double array");
            return -1;
        }
        lens[i] = mxGetNumberOfElements(col);
        in_ptr[i] = lens[i] == 0 ? &dummy_in : mxGetPr(col);
    }
    for (size_t i = 0; i < n_in; i++) {
        if (lens[i] != 1) {
            rows = (long)lens[i];
            break;
        }
    }
    return rows;
}

/* Statistics of the library as MATLAB structures. The statistics are calculated in the library;
   this gateway only copies them. A summary keeps the private state of the library as bytes. */
#define RMX_MAX_LIMITS 16
#define RMX_MAX_GROUPS 64

static double field_number(const mxArray *s, const char *name)
{
    const mxArray *f = s == NULL ? NULL : mxGetField(s, 0, name);
    return (f != NULL && (mxIsDouble(f) || mxIsLogical(f)) && mxGetNumberOfElements(f) == 1) ? mxGetScalar(f) : mxGetNaN();
}

static mxArray *number_or_nan(double v)
{
    return mxCreateDoubleScalar(v);
}

static mxArray *summary_to_matlab(const rm_steam_summary *s)
{
    const char *names[] = {"count", "failed", "mean", "variance", "std_dev",
                                        "min_row", "min", "max_row", "max", "state"};
    mxArray *res = mxCreateStructMatrix(1, 1, 10, names);
    mxArray *state = mxCreateNumericMatrix(sizeof s->state, 1, mxUINT8_CLASS, mxREAL);
    memcpy(mxGetData(state), s->state, sizeof s->state);
    mxSetField(res, 0, "count", mxCreateDoubleScalar((double)s->count));
    mxSetField(res, 0, "failed", mxCreateDoubleScalar((double)s->failed));
    mxSetField(res, 0, "mean", number_or_nan(s->mean));
    mxSetField(res, 0, "variance", number_or_nan(s->variance));
    mxSetField(res, 0, "std_dev", number_or_nan(s->std_dev));
    mxSetField(res, 0, "min_row", number_or_nan(s->has_min != 0 ? (double)s->min_row : mxGetNaN()));
    mxSetField(res, 0, "min", number_or_nan(s->has_min != 0 ? s->min : mxGetNaN()));
    mxSetField(res, 0, "max_row", number_or_nan(s->has_max != 0 ? (double)s->max_row : mxGetNaN()));
    mxSetField(res, 0, "max", number_or_nan(s->has_max != 0 ? s->max : mxGetNaN()));
    mxSetField(res, 0, "state", state);
    return res;
}

static int summary_from_matlab(const mxArray *x, rm_steam_summary *s)
{
    const mxArray *state = x == NULL ? NULL : mxGetField(x, 0, "state");
    memset(s, 0, sizeof *s);
    s->size = sizeof *s;
    if (state == NULL || !mxIsUint8(state) || mxGetNumberOfElements(state) != sizeof s->state) {
        return -1;
    }
    memcpy(s->state, mxGetData(state), sizeof s->state);
    s->count = (uint64_t)field_number(x, "count");
    s->failed = (uint64_t)field_number(x, "failed");
    s->mean = field_number(x, "mean");
    s->variance = field_number(x, "variance");
    s->std_dev = field_number(x, "std_dev");
    s->has_min = mxIsNaN(field_number(x, "min")) ? 0 : 1;
    s->has_max = mxIsNaN(field_number(x, "max")) ? 0 : 1;
    if (s->has_min != 0) {
        s->min_row = (uint64_t)field_number(x, "min_row");
        s->min = field_number(x, "min");
    }
    if (s->has_max != 0) {
        s->max_row = (uint64_t)field_number(x, "max_row");
        s->max = field_number(x, "max");
    }
    return 0;
}

static mxArray *counts_to_matlab(const uint64_t *c, size_t n)
{
    mxArray *res = mxCreateDoubleMatrix((mwSize)n, 1, mxREAL);
    double *p = mxGetPr(res);
    for (size_t i = 0; i < n; i++) {
        p[i] = (double)c[i];
    }
    return res;
}

static mxArray *stats_to_matlab(const rm_steam_bulk_stats *st)
{
    const char *names[] = {"column", "first_row", "summary", "limits", "below", "at_or_above", "bins",
                                        "low", "high", "counts", "hist_below", "hist_above", "groups"};
    mxArray *res = mxCreateStructMatrix(1, 1, 13, names);
    mxArray *lim = mxCreateDoubleMatrix((mwSize)st->n_limits, 1, mxREAL);
    mxArray *groups = mxCreateCellMatrix((mwSize)st->n_groups, 1);
    for (size_t k = 0; k < st->n_limits; k++) {
        mxGetPr(lim)[k] = st->limits[k];
    }
    for (size_t k = 0; k < st->n_groups; k++) {
        mxSetCell(groups, (mwIndex)k, summary_to_matlab(&st->groups[k]));
    }
    mxSetField(res, 0, "column", mxCreateDoubleScalar((double)st->column));
    mxSetField(res, 0, "first_row", mxCreateDoubleScalar((double)st->first_row));
    mxSetField(res, 0, "summary", summary_to_matlab(&st->summary));
    mxSetField(res, 0, "limits", lim);
    mxSetField(res, 0, "below", counts_to_matlab(st->below, st->n_limits));
    mxSetField(res, 0, "at_or_above", counts_to_matlab(st->at_or_above, st->n_limits));
    mxSetField(res, 0, "bins", mxCreateDoubleScalar((double)st->bins));
    mxSetField(res, 0, "low", mxCreateDoubleScalar(st->low));
    mxSetField(res, 0, "high", mxCreateDoubleScalar(st->high));
    mxSetField(res, 0, "counts", counts_to_matlab(st->bin_counts, st->bins));
    mxSetField(res, 0, "hist_below", mxCreateDoubleScalar((double)st->hist_below));
    mxSetField(res, 0, "hist_above", mxCreateDoubleScalar((double)st->hist_above));
    mxSetField(res, 0, "groups", groups);
    return res;
}

/* Fixed room for one structure: the limits are at most 16 and the groups at most 64. */
typedef struct {
    rm_steam_bulk_stats st;
    double limits[RMX_MAX_LIMITS];
    uint64_t below[RMX_MAX_LIMITS];
    uint64_t above[RMX_MAX_LIMITS];
    rm_steam_summary groups[RMX_MAX_GROUPS];
} rmx_stats_room;

static void room_init(rmx_stats_room *r, uint64_t *counts, size_t n_limits, size_t bins, size_t n_groups)
{
    memset(r, 0, sizeof *r);
    r->st.size = sizeof r->st;
    r->st.n_limits = n_limits;
    r->st.limits = r->limits;
    r->st.below = r->below;
    r->st.at_or_above = r->above;
    r->st.bins = bins;
    r->st.bin_counts = counts;
    r->st.n_groups = n_groups;
    r->st.groups = r->groups;
}

/* Rebuild the structure from the MATLAB structure; bin counts go to `counts` (bins values). */
static int stats_from_matlab(const mxArray *x, rmx_stats_room *r, uint64_t *counts, size_t max_bins)
{
    const mxArray *lim = mxGetField(x, 0, "limits");
    const mxArray *below = mxGetField(x, 0, "below");
    const mxArray *above = mxGetField(x, 0, "at_or_above");
    const mxArray *cnt = mxGetField(x, 0, "counts");
    const mxArray *groups = mxGetField(x, 0, "groups");
    if (lim == NULL || below == NULL || above == NULL || cnt == NULL || groups == NULL || !mxIsCell(groups)) {
        return -1;
    }
    const size_t n_l = mxGetNumberOfElements(lim);
    const size_t bins = mxGetNumberOfElements(cnt);
    const size_t n_g = mxGetNumberOfElements(groups);
    if (n_l > RMX_MAX_LIMITS || n_g > RMX_MAX_GROUPS || bins > max_bins || mxGetNumberOfElements(below) != n_l ||
        mxGetNumberOfElements(above) != n_l) {
        return -1;
    }
    room_init(r, counts, n_l, bins, n_g);
    r->st.column = (size_t)field_number(x, "column");
    r->st.first_row = (uint64_t)field_number(x, "first_row");
    r->st.low = field_number(x, "low");
    r->st.high = field_number(x, "high");
    r->st.hist_below = (uint64_t)field_number(x, "hist_below");
    r->st.hist_above = (uint64_t)field_number(x, "hist_above");
    for (size_t k = 0; k < n_l; k++) {
        r->limits[k] = mxGetPr(lim)[k];
        r->below[k] = (uint64_t)mxGetPr(below)[k];
        r->above[k] = (uint64_t)mxGetPr(above)[k];
    }
    for (size_t k = 0; k < bins; k++) {
        counts[k] = (uint64_t)mxGetPr(cnt)[k];
    }
    for (size_t k = 0; k < n_g; k++) {
        if (summary_from_matlab(mxGetCell(groups, (mwIndex)k), &r->groups[k]) != 0) {
            return -1;
        }
    }
    return summary_from_matlab(mxGetField(x, 0, "summary"), &r->st.summary);
}

#define RMX_MAX_BINS 100000

/* ricemath_steam_mex('stats_merge', a, b): the sum of two statistics of equal shape. */
static void run_stats_merge(int nrhs, mxArray *plhs[], const mxArray *prhs[])
{
    static uint64_t counts_a[RMX_MAX_BINS];
    static uint64_t counts_b[RMX_MAX_BINS];
    static rmx_stats_room a;
    static rmx_stats_room b;
    if (nrhs != 3 || !mxIsStruct(prhs[1]) || !mxIsStruct(prhs[2]) ||
        stats_from_matlab(prhs[1], &a, counts_a, RMX_MAX_BINS) != 0 ||
        stats_from_matlab(prhs[2], &b, counts_b, RMX_MAX_BINS) != 0) {
        fail(RMX_ID, "not a statistics structure of the library");
        return;
    }
    if (rm_steam_stats_merge(&a.st, &b.st) != 0) {
        fail(RMX_ID, "statistics cannot be merged: the shapes differ");
        return;
    }
    plhs[0] = stats_to_matlab(&a.st);
}

/* The request of a statistics call: struct with column, first_row, limits, bins, low, high,
   group_ids (uint32 or double row of group numbers) and values (logical). */
static int stats_request(const mxArray *opts, rmx_stats_room *r, uint64_t *counts, uint32_t **ids_out,
                         size_t *n_ids, int *want_values)
{
    const mxArray *lim = mxGetField(opts, 0, "limits");
    const mxArray *gid = mxGetField(opts, 0, "group_ids");
    const size_t n_l = lim == NULL ? 0 : mxGetNumberOfElements(lim);
    const double bins_d = field_number(opts, "bins");
    const size_t bins = (mxIsNaN(bins_d) || bins_d < 0.0 || bins_d > (double)RMX_MAX_BINS) ? 0 : (size_t)bins_d;
    size_t n_g = 0;
    *n_ids = gid == NULL ? 0 : mxGetNumberOfElements(gid);
    uint32_t *ids = (uint32_t *)mxCalloc(*n_ids + 1U, sizeof(uint32_t));
    *ids_out = ids;
    if (n_l > RMX_MAX_LIMITS || (lim != NULL && !mxIsDouble(lim)) || (gid != NULL && !mxIsDouble(gid))) {
        return -1;
    }
    for (size_t k = 0; k < *n_ids; k++) {
        const double g = mxGetPr(gid)[k];
        if (!(g >= 0.0 && g < (double)RMX_MAX_GROUPS)) {
            return -1;
        }
        ids[k] = (uint32_t)g;
        if ((size_t)ids[k] + 1U > n_g) {
            n_g = (size_t)ids[k] + 1U;
        }
    }
    room_init(r, counts, n_l, bins, n_g);
    for (size_t k = 0; k < n_l; k++) {
        r->limits[k] = mxGetPr(lim)[k];
    }
    r->st.column = (size_t)field_number(opts, "column");
    r->st.first_row = (uint64_t)field_number(opts, "first_row");
    r->st.low = field_number(opts, "low");
    r->st.high = field_number(opts, "high");
    r->st.group_ids = ids;
    r->st.n_group_ids = *n_ids;
    *want_values = field_number(opts, "values") != 0.0 ? 1 : 0;
    return 0;
}

/* The library call of a bulk request: with a statistics block it asks for the statistics; outs NULL means no values. */
static int32_t bulk_dispatch(rm_steam_bulk_stats *st, int32_t id, size_t rows, const double *const *in_ptr,
                             const size_t *lens, double *const *out_ptr, int32_t *codes)
{
    double *none[RMX_MAXCOL] = {NULL};
    if (st == NULL) {
        return rm_steam_call_batch(id, rows, in_ptr, lens, out_ptr, codes);
    }
    return rm_steam_call_batch_stats(id, rows, in_ptr, lens, out_ptr != NULL ? out_ptr : none, codes, st);
}

/* Hand the results of a bulk call to MATLAB; the statistics block is the third result. */
static void bulk_publish(int nlhs, mxArray *plhs[], mxArray *outs, mxArray *status, const rm_steam_bulk_stats *st)
{
    plhs[0] = outs;
    if (nlhs > 1) {
        plhs[1] = status;
    } else {
        mxDestroyArray(status);
    }
    if (st != NULL && nlhs > 2) {
        plhs[2] = stats_to_matlab(st);
    }
}

/* The function number of a bulk call, or -1 when the name or the number of columns is wrong. */
static int32_t bulk_resolve(const char *fname, int n_cols, size_t *n_in, size_t *n_out)
{
    const int32_t id = rm_steam_function_id(fname);
    if (id < 0 || rm_steam_function_shape(id, n_in, n_out) != 0 || *n_in > RMX_MAXCOL || *n_out > RMX_MAXCOL ||
        (size_t)n_cols != *n_in) {
        return -1;
    }
    return id;
}

/* The cell of output column vectors; out_ptr gets the data pointers (the dummy when no values are wanted). */
static mxArray *bulk_alloc_outs(size_t n_out, size_t out_rows, double **out_ptr, double *dummy)
{
    mxArray *outs = mxCreateCellMatrix((mwSize)n_out, 1);
    for (size_t k = 0; k < n_out; k++) {
        mxArray *col = mxCreateDoubleMatrix((mwSize)out_rows, 1, mxREAL);
        mxSetCell(outs, (mwIndex)k, col);
        out_ptr[k] = out_rows == 0 ? dummy : mxGetPr(col);
    }
    return outs;
}

/* One call of the C library for a whole column: outs is a cell of column vectors, status an int32 column.
   With stats_arg >= 0 the argument at that place is the statistics request, the columns follow it, and
   the third result is the statistics structure. */
static void run_bulk(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[], int with_stats)
{
    char fname[64];
    size_t lens[RMX_MAXCOL] = {0};
    const double *in_ptr[RMX_MAXCOL] = {NULL};
    double *out_ptr[RMX_MAXCOL] = {NULL};
    static double dummy_out;
    static int32_t dummy_status;
    static uint64_t counts[RMX_MAX_BINS];
    uint32_t *ids = NULL;
    static rmx_stats_room room;
    size_t n_ids = 0;
    int want_values = 1;
    const int first = with_stats != 0 ? 3 : 2;
    if (nrhs < first || !mxIsChar(prhs[1]) || mxGetString(prhs[1], fname, sizeof fname) != 0) {
        fail(RMX_ID, "the bulk call needs a function name");
        return;
    }
    size_t n_in = 0;
    size_t n_out = 0;
    const int32_t id = bulk_resolve(fname, nrhs - first, &n_in, &n_out);
    if (id < 0) {
        fail(RMX_ID, "unknown function or wrong number of input arguments");
        return;
    }
    if (with_stats != 0 &&
        (!mxIsStruct(prhs[2]) || mxGetNumberOfElements(prhs[2]) != 1 ||
         stats_request(prhs[2], &room, counts, &ids, &n_ids, &want_values) != 0)) {
        fail(RMX_ID, "bad statistics request (limits: at most 16; groups: 0 to 63)");
        return;
    }
    const long rows = bulk_inputs(n_in, &prhs[first], in_ptr, lens);
    if (rows < 0) {
        return;
    }
    const size_t out_rows = want_values != 0 ? (size_t)rows : 0U;
    mxArray *outs = bulk_alloc_outs(n_out, out_rows, out_ptr, &dummy_out);
    mxArray *status = mxCreateNumericMatrix((mwSize)rows, 1, mxINT32_CLASS, mxREAL);
    bulk_calls++;
    int32_t *codes = rows == 0 ? &dummy_status : (int32_t *)mxGetData(status);
    const int32_t code = bulk_dispatch(with_stats != 0 ? &room.st : NULL, id, (size_t)rows, in_ptr, lens,
                                       want_values != 0 ? out_ptr : NULL, codes);
    if (code != 0) {
        mxDestroyArray(outs);
        mxDestroyArray(status);
        fail(RMX_ID, "input lengths are not the rows and not 1");
        return;
    }
    bulk_publish(nlhs, plhs, outs, status, with_stats != 0 ? &room.st : NULL);
}

/* Scalar counts use the C bulk registry or the gateway's call counter. */
static int run_count_command(const char *name, int nlhs, mxArray *plhs[], int nrhs)
{
    if (strcmp(name, "function_count") == 0) {
        if (nrhs != 1 || nlhs > 1) {
            fail(RMX_ID, "function_count takes no inputs and returns one result");
            return 1;
        }
        plhs[0] = mxCreateDoubleScalar((double)rm_steam_function_count());
        return 1;
    }
    if (strcmp(name, "bulk_calls") == 0) {
        plhs[0] = mxCreateDoubleScalar((double)bulk_calls);
        return 1;
    }
    return 0;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[64];

    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        fail(RMX_ID, "the first argument must be a function name");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_steam_version());
        return;
    }
    if (strcmp(name, "bulk") == 0) {
        run_bulk(nlhs, plhs, nrhs, prhs, 0);
        return;
    }
    if (strcmp(name, "bulk_stats") == 0) {
        run_bulk(nlhs, plhs, nrhs, prhs, 1);
        return;
    }
    if (strcmp(name, "stats_merge") == 0) {
        run_stats_merge(nrhs, plhs, prhs);
        return;
    }
    if (run_count_command(name, nlhs, plhs, nrhs) != 0) {
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = list_functions();
        return;
    }
    for (int i = 0; i < RMX_COUNT; i++) {
        if (strcmp(name, rmx_table[i].name) != 0) {
            continue;
        }
        if (nrhs - 1 != rmx_table[i].nin) {
            fail(RMX_ID, "wrong number of input arguments");
            return;
        }
        mxArray *err = NULL;
        if (rmx_table[i].prop != NULL && has_struct(&rmx_table[i], &prhs[1])) {
            plhs[0] = evaluate_uncertain(&rmx_table[i], &prhs[1], &err);
        } else {
            plhs[0] = evaluate(&rmx_table[i], &prhs[1], &err);
        }
        if (nlhs > 1) {
            plhs[1] = err;
        } else {
            mxDestroyArray(err);
        }
        return;
    }
    fail(RMX_ID, "unknown function name");
}
