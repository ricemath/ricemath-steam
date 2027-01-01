//go:build cgo && ricemath_capi

package steamcgo

/*
#include <stdint.h>
#include <stdlib.h>
#include <stddef.h>
#include "ricemath_steam.h"
#include "ricemath_steam_bulk.h"

// One call into the C library for a whole column. in0..in2 are the input columns (a length of
// 0 may come with any pointer); out holds the results one column after another.
static int32_t bulk(int32_t id, size_t rows, const double *in0, size_t l0, const double *in1, size_t l1,
 const double *in2, size_t l2, double *out, int32_t *status) {
 const double *inputs[3] = {in0, in1, in2};
 const size_t lens[3] = {l0, l1, l2};
 double *outputs[10];
 for (size_t k = 0; k < 10; k++) outputs[k] = out + k * rows;
 return rm_steam_call_batch(id, rows, inputs, lens, outputs, status);
}
*/
import "C"

import (
	"fmt"
	"sync/atomic"
	"unsafe"
)

// bulkCalls counts the calls into the C library made by Bulk.
var bulkCalls atomic.Int64

// FunctionCount returns the number of functions in the C bulk registry.
func FunctionCount() int { return int(C.rm_steam_function_count()) }

// BulkCalls returns the number of calls into the C library that Bulk has made.
func BulkCalls() int64 { return bulkCalls.Load() }

// BulkResult holds the columns of one bulk call. Outputs has one column for each result of the
// function (a state function gives p, t, rho, v, u, h, s, cp, cv, w). Status has one code for each
// row: 0 good, 1 invalid_input, 2 out_of_range, 3 no_value. A bad row has NaN results.
type BulkResult struct {
	Outputs [][]float64
	Status  []int32
}

// Bulk calculates the function of this name for a whole column with one call into the C library.
// Each input is a slice of the rows, or of one value that is used for every row. An unknown name,
// a wrong number of columns or a length that is not the rows and not 1 gives an error and
// writes nothing.
func Bulk(name string, columns ...[]float64) (BulkResult, error) {
	cname := C.CString(name)
	defer C.free(unsafe.Pointer(cname))
	id := C.rm_steam_function_id(cname)
	if id < 0 {
		return BulkResult{}, fmt.Errorf("steamcgo: unknown bulk function %q", name)
	}
	var nIn, nOut C.size_t
	if C.rm_steam_function_shape(id, &nIn, &nOut) != 0 {
		return BulkResult{}, fmt.Errorf("steamcgo: no shape for bulk function %q", name)
	}
	if len(columns) != int(nIn) {
		return BulkResult{}, fmt.Errorf("steamcgo: %s takes %d columns, got %d", name, nIn, len(columns))
	}
	rows := 0
	for _, c := range columns {
		if len(c) != 1 && len(c) > rows {
			rows = len(c)
		}
	}
	if rows == 0 && allOne(columns) {
		rows = 1
	}
	var ptr [3]*C.double
	var lens [3]C.size_t
	spare := make([]float64, 1)
	for i := range ptr {
		c := spare
		if i < len(columns) && len(columns[i]) > 0 {
			c = columns[i]
		}
		ptr[i] = (*C.double)(unsafe.Pointer(&c[0]))
		if i < len(columns) {
			lens[i] = C.size_t(len(columns[i]))
		}
	}
	out := make([]float64, max(10*rows, 1))
	status := make([]int32, max(rows, 1))
	bulkCalls.Add(1)
	rc := C.bulk(id, C.size_t(rows), ptr[0], lens[0], ptr[1], lens[1], ptr[2], lens[2],
		(*C.double)(unsafe.Pointer(&out[0])), (*C.int32_t)(unsafe.Pointer(&status[0])))
	if rc != 0 {
		return BulkResult{}, fmt.Errorf("steamcgo: bulk call %s failed with code %d (-3: a length is not the rows and not 1)", name, int(rc))
	}
	result := BulkResult{Outputs: make([][]float64, int(nOut)), Status: status[:rows]}
	for k := range result.Outputs {
		result.Outputs[k] = out[k*rows : (k+1)*rows : (k+1)*rows]
	}
	return result, nil
}

func allOne(columns [][]float64) bool {
	for _, c := range columns {
		if len(c) != 1 {
			return false
		}
	}
	return true
}
