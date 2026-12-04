/* MEX gateway of the ricemath.steam functions: one translation unit over the C library.
 * Call: ricemath_steam_mex(name, arg1, ...), or the commands 'version' and 'functions'.
 * Real arrays in, broadcast, input shape kept; single input calls the _f32 export.
 */
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_steam_mex_table.h"

#define RMX_MAXDIM 32
#define RMX_MAXIN 4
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

static mxArray *list_functions(void)
{
    mxArray *c = mxCreateCellMatrix(1, RMX_COUNT);
    for (int i = 0; i < RMX_COUNT; i++) {
        mxSetCell(c, (mwIndex)i, mxCreateString(rmx_table[i].name));
    }
    return c;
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
        plhs[0] = evaluate(&rmx_table[i], &prhs[1], &err);
        if (nlhs > 1) {
            plhs[1] = err;
        } else {
            mxDestroyArray(err);
        }
        return;
    }
    fail(RMX_ID, "unknown function name");
}
