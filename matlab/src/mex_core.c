/* Copyright (c) 2026 Kevin J. Rice */
#include "mex.h"
#include "ricemath_graphinv.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static void invalid(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:graphinvariants:invalid_input", "%s", reason);
}
static double read_number(const mxArray *a, size_t i, double limit) {
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a)) { invalid("Expected real full doubles"); }
    const double value = mxGetPr(a)[mxGetNumberOfElements(a) == 1 ? 0 : i];
    if (!isfinite(value) || value < 0 || value >= limit || floor(value) != value) {
        invalid("Expected a nonnegative integer within the C input range");
    }
    return value;
}
static int32_t read_status_code(const mxArray *a, size_t i) {
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a)) { invalid("Expected real full doubles"); }
    const double value = mxGetPr(a)[mxGetNumberOfElements(a) == 1 ? 0 : i];
    if (!isfinite(value) || value < INT32_MIN || value > INT32_MAX || floor(value) != value) {
        invalid("Expected an int32 status code");
    }
    return (int32_t)value;
}
static size_t read_vector(const mxArray *a) {
    if (!mxIsDouble(a) || mxIsComplex(a) || mxIsSparse(a) ||
        mxGetNumberOfDimensions(a) != 2 ||
        (mxGetM(a) != 1 && mxGetN(a) != 1 &&
         !(mxGetM(a) == 0 && mxGetN(a) == 0))) {
        invalid("Expected a real full vector");
    }
    return mxGetNumberOfElements(a);
}
static rm_graphinv_graph read_graph(const mxArray *a, size_t i) {
    if (!mxIsStruct(a)) { invalid("Expected a graph struct"); }
    const size_t at = mxGetNumberOfElements(a) == 1 ? 0 : i;
    const mxArray *n = mxGetField(a, (mwIndex)at, "n");
    const mxArray *adj = mxGetField(a, (mwIndex)at, "adjacency");
    if (n == NULL || adj == NULL || !mxIsUint32(n) || !mxIsUint32(adj) ||
        mxIsComplex(n) || mxIsComplex(adj) || mxGetNumberOfElements(n) != 1 ||
        mxGetNumberOfElements(adj) != 32) {
        invalid("Expected a C graph struct with uint32 n and adjacency[32]");
    }
    rm_graphinv_graph g = {0};
    memcpy(&g.n, mxGetData(n), sizeof(g.n));
    memcpy(g.adjacency, mxGetData(adj), sizeof(g.adjacency));
    return g;
}
static mxArray *pack_error(int32_t status, const rm_graphinv_error_detail *d) {
    const char *fields[] = {"status", "kind_name", "code", "set", "field", "reason"};
    mxArray *out = mxCreateStructMatrix(1, 1, 6, fields);
    mxArray *code = mxCreateNumericMatrix(1, 1, mxINT32_CLASS, mxREAL);
    memcpy(mxGetData(code), &status, sizeof(status));
    mxSetField(out, 0, "status", code);
    mxSetField(out, 0, "code", mxDuplicateArray(code));
    mxSetField(out, 0, "set", mxCreateDoubleScalar(d->set));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_graphinv_error_kind_name(status)));
    mxSetField(out, 0, "field", mxCreateString(d->field));
    mxSetField(out, 0, "reason", mxCreateString(d->reason));
    const char *names[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {d->expected, d->found, d->index};
    const double values[] = {d->expected_value, d->found_value};
    for (size_t k = 0; k < 5; ++k) {
        if ((d->set & (UINT32_C(1) << k)) != 0) {
            mxArray *value;
            if (k < 3) {
                value = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
                memcpy(mxGetData(value), &integers[k], sizeof(integers[k]));
            } else { value = mxCreateDoubleScalar(values[k - 3]); }
            (void)mxAddField(out, names[k]);
            mxSetField(out, 0, names[k], value);
        }
    }
    return out;
}
#include "ricemath_graphinvariants_mex_table.h"
static size_t check_inputs(const Entry *entry, int nrhs, const mxArray *prhs[]) {
    if (entry->inputs >= 0) {
        if (nrhs != entry->inputs + 1) { invalid("Wrong number of arguments"); }
    } else {
        if (nrhs != 2 && nrhs != 3) { invalid("Wrong number of arguments"); }
        if (nrhs == 3) {
            if (mxGetNumberOfElements(prhs[2]) != 1) { invalid("Expected scalar out_len"); }
            return (size_t)read_number(prhs[2], 0, (double)SIZE_MAX + 1.0);
        }
    }
    return RM_GRAPHINV_MAX_VERTICES;
}
static mxArray *invoke(const Entry *entry, int nrhs, const mxArray *prhs[],
                       rm_graphinv_error_detail *detail, int32_t *status) {
    const size_t capacity = check_inputs(entry, nrhs, prhs);
    if (entry->vector != 0) { return entry->call(prhs + 1, capacity, detail, status); }
    const mxArray *shape = NULL;
    for (int k = 1; k < nrhs; ++k) {
        if (mxGetNumberOfElements(prhs[k]) != 1) {
            shape = prhs[k];
        }
    }
    const mwSize scalar[] = {1, 1};
    const mwSize nd = shape == NULL ? 2 : mxGetNumberOfDimensions(shape);
    const mwSize *dims = shape == NULL ? scalar : mxGetDimensions(shape);
    mxArray *out = mxCreateCellArray(nd, dims);
    const size_t count = mxGetNumberOfElements(out);
    for (int k = 1; k < nrhs; ++k) {
        if (mxGetNumberOfElements(prhs[k]) != 1 &&
            (mxGetNumberOfDimensions(prhs[k]) != nd ||
             memcmp(mxGetDimensions(prhs[k]), dims, (size_t)nd * sizeof(*dims)) != 0)) {
            invalid("Input shapes must agree after broadcasting");
        }
    }
    for (size_t i = 0; i < count; ++i) {
        mxSetCell(out, (mwIndex)i, entry->call(prhs + 1, i, detail, status));
        if (*status != 0) { break; }
    }
    return out;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) || mxGetM(prhs[0]) != 1) {
        invalid("Expected a function name and at most two outputs");
    }
    if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    char name[128];
    if (mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Function name is too long"); }
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_graphinv_version());
        return;
    }
    const size_t count = sizeof(entries) / sizeof(*entries);
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        plhs[0] = mxCreateCellMatrix(1, (mwSize)(count + 1));
        mxSetCell(plhs[0], 0, mxCreateString("version"));
        for (size_t i = 0; i < count; ++i) {
            mxSetCell(plhs[0], (mwIndex)(i + 1), mxCreateString(entries[i].name));
        }
        return;
    }
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(name, entries[i].name) == 0) {
            rm_graphinv_error_detail detail = {0};
            int32_t status = 0;
            plhs[0] = invoke(&entries[i], nrhs, prhs, &detail, &status);
            if (status != 0) {
                mxDestroyArray(plhs[0]);
                plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
                if (nlhs > 1) {
                    mxDestroyArray(plhs[1]);
                    plhs[1] = pack_error(status, &detail);
                }
            }
            return;
        }
    }
    invalid("Unknown function name");
}
