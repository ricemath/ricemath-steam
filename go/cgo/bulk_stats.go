//go:build cgo && ricemath_capi

package steamcgo

/*
#include <stdint.h>
#include <stdlib.h>
#include <stddef.h>
#include <string.h>
#include "ricemath_steam.h"
#include "ricemath_steam_bulk.h"

// One call into the C library with statistics. The structure and the arrays it points to are
// made by the caller in C memory (a Go pointer inside C memory is not allowed).
static int32_t bulk_stats(int32_t id, size_t rows, const double *in0, size_t l0, const double *in1, size_t l1,
 const double *in2, size_t l2, double *out, int32_t *status, int store, size_t n_out, rm_steam_bulk_stats *stats) {
 const double *inputs[3] = {in0, in1, in2};
 const size_t lens[3] = {l0, l1, l2};
 double *outputs[10];
 for (size_t k = 0; k < 10; k++) outputs[k] = store && k < n_out ? out + k * rows : NULL;
 return rm_steam_call_batch_stats(id, rows, inputs, lens, store ? outputs : NULL, status, stats);
}
*/
import "C"

import (
	"errors"
	"fmt"
	"unsafe"
)

const (
	maxLimits = 16
	maxGroups = 64
)

// HistogramSpec is the shape of a histogram: Bins equal bins between Low and High.
type HistogramSpec struct {
	Low, High float64
	Bins      int
}

// StatsOptions asks for statistics in BulkStats. The zero value asks for none, and the result
// columns are kept. Limits has at most 16 values; Groups gives one group number (0 to 63) for each
// row of the whole table (indexed by FirstRow plus the row). NoValues leaves the result columns
// out (only the statistics are wanted). Column is the result column that the statistics describe.
type StatsOptions struct {
	Summary   bool
	Limits    []float64
	Histogram *HistogramSpec
	Groups    []int
	NoValues  bool
	Column    int
	FirstRow  int64
}

// Summary is the count, the failed rows, the mean, the deviation and the extremes of a set of rows.
// Mean is NaN with no value; Variance and StdDev are NaN with fewer than two values. HasMin and
// HasMax tell if MinRow/Min and MaxRow/Max are set.
type Summary struct {
	Count, Failed          uint64
	Mean, Variance, StdDev float64
	HasMin, HasMax         bool
	MinRow, MaxRow         uint64
	Min, Max               float64
	raw                    C.rm_steam_summary
}

// LimitCount holds the rows below a limit and the rows at or above it.
type LimitCount struct {
	Limit            float64
	Below, AtOrAbove uint64
}

// Histogram holds the count of each bin and the rows outside the edges.
type Histogram struct {
	Low, High    float64
	Counts       []uint64
	Below, Above uint64
}

// Statistics is the result of the statistics of a bulk call. The library calculates it.
type Statistics struct {
	Summary   Summary
	Limits    []LimitCount
	Histogram *Histogram
	Groups    []Summary

	column   uint64
	firstRow uint64
	hasHist  bool
	bins     int
}

// BulkStatsResult is the result of BulkStats: the columns (empty when NoValues is set) and the
// statistics.
type BulkStatsResult struct {
	BulkResult
	Stats Statistics
}

func toSummary(c C.rm_steam_summary) Summary {
	return Summary{
		Count: uint64(c.count), Failed: uint64(c.failed),
		Mean: float64(c.mean), Variance: float64(c.variance), StdDev: float64(c.std_dev),
		HasMin: c.has_min != 0, HasMax: c.has_max != 0,
		MinRow: uint64(c.min_row), MaxRow: uint64(c.max_row), Min: float64(c.min), Max: float64(c.max),
		raw: c,
	}
}

// cStats holds a statistics structure and its arrays in C memory.
type cStats struct {
	p      *C.rm_steam_bulk_stats
	limits *C.double
	below  *C.uint64_t
	above  *C.uint64_t
	counts *C.uint64_t
	ids    *C.uint32_t
	groups *C.rm_steam_summary
	nGroup int
}

func cAlloc(n int, size uintptr) unsafe.Pointer {
	if n < 1 {
		n = 1
	}
	return C.calloc(C.size_t(n), C.size_t(size))
}

func newCStats(limits, ids, nGroups, bins int) *cStats {
	s := &cStats{nGroup: nGroups}
	s.p = (*C.rm_steam_bulk_stats)(cAlloc(1, unsafe.Sizeof(C.rm_steam_bulk_stats{})))
	s.p.size = C.size_t(unsafe.Sizeof(C.rm_steam_bulk_stats{}))
	s.limits = (*C.double)(cAlloc(limits, 8))
	s.below = (*C.uint64_t)(cAlloc(limits, 8))
	s.above = (*C.uint64_t)(cAlloc(limits, 8))
	s.counts = (*C.uint64_t)(cAlloc(bins, 8))
	s.ids = (*C.uint32_t)(cAlloc(ids, 4))
	s.groups = (*C.rm_steam_summary)(cAlloc(nGroups, unsafe.Sizeof(C.rm_steam_summary{})))
	s.p.limits, s.p.below, s.p.at_or_above, s.p.bin_counts = s.limits, s.below, s.above, s.counts
	s.p.group_ids, s.p.groups = s.ids, s.groups
	return s
}

func (s *cStats) free() {
	for _, q := range []unsafe.Pointer{
		unsafe.Pointer(s.p), unsafe.Pointer(s.limits), unsafe.Pointer(s.below),
		unsafe.Pointer(s.above), unsafe.Pointer(s.counts), unsafe.Pointer(s.ids), unsafe.Pointer(s.groups),
	} {
		C.free(q)
	}
}

func cSlice[T any](p unsafe.Pointer, n int) []T {
	if n == 0 {
		return nil
	}
	return unsafe.Slice((*T)(p), n)
}

func (s *cStats) read(hasHist bool) Statistics {
	st := Statistics{Summary: toSummary(s.p.summary), column: uint64(s.p.column), firstRow: uint64(s.p.first_row), hasHist: hasHist, bins: int(s.p.bins)}
	n := int(s.p.n_limits)
	lim := cSlice[float64](unsafe.Pointer(s.limits), n)
	bl := cSlice[uint64](unsafe.Pointer(s.below), n)
	ab := cSlice[uint64](unsafe.Pointer(s.above), n)
	for k := 0; k < n; k++ {
		st.Limits = append(st.Limits, LimitCount{Limit: lim[k], Below: bl[k], AtOrAbove: ab[k]})
	}
	if hasHist {
		counts := cSlice[uint64](unsafe.Pointer(s.counts), int(s.p.bins))
		st.Histogram = &Histogram{
			Low: float64(s.p.low), High: float64(s.p.high), Counts: append([]uint64(nil), counts...),
			Below: uint64(s.p.hist_below), Above: uint64(s.p.hist_above),
		}
	}
	for _, g := range cSlice[C.rm_steam_summary](unsafe.Pointer(s.groups), int(s.p.n_groups)) {
		st.Groups = append(st.Groups, toSummary(g))
	}
	return st
}

func (opts StatsOptions) shape() (bins, nGroups int, low, high float64, err error) {
	if len(opts.Limits) > maxLimits {
		return 0, 0, 0, 0, fmt.Errorf("steamcgo: at most %d limits", maxLimits)
	}
	if h := opts.Histogram; h != nil {
		if h.Bins < 1 || !(h.Low < h.High) {
			return 0, 0, 0, 0, errors.New("steamcgo: the histogram needs Low < High and at least 1 bin")
		}
		bins, low, high = h.Bins, h.Low, h.High
	}
	for _, g := range opts.Groups {
		if g < 0 || g >= maxGroups {
			return 0, 0, 0, 0, fmt.Errorf("steamcgo: group numbers are 0 to %d", maxGroups-1)
		}
		nGroups = max(nGroups, g+1)
	}
	if opts.Column < 0 || opts.FirstRow < 0 {
		return 0, 0, 0, 0, errors.New("steamcgo: Column and FirstRow must not be negative")
	}
	return bins, nGroups, low, high, nil
}

func (opts StatsOptions) prepare() (*cStats, error) {
	bins, nGroups, low, high, err := opts.shape()
	if err != nil {
		return nil, err
	}
	cs := newCStats(len(opts.Limits), len(opts.Groups), nGroups, bins)
	cs.p.column, cs.p.first_row = C.size_t(opts.Column), C.uint64_t(opts.FirstRow)
	cs.p.n_limits, cs.p.bins, cs.p.low, cs.p.high = C.size_t(len(opts.Limits)), C.size_t(bins), C.double(low), C.double(high)
	cs.p.n_groups, cs.p.n_group_ids = C.size_t(nGroups), C.size_t(len(opts.Groups))
	for k, v := range opts.Limits {
		*(*C.double)(unsafe.Add(unsafe.Pointer(cs.limits), 8*k)) = C.double(v)
	}
	for k, v := range opts.Groups {
		*(*C.uint32_t)(unsafe.Add(unsafe.Pointer(cs.ids), 4*k)) = C.uint32_t(v)
	}
	return cs, nil
}

func statsInputs(columns [][]float64) (ptr [3]*C.double, lens [3]C.size_t) {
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
	return ptr, lens
}

// BulkStats is Bulk with statistics: the same call into the C library, with a statistics options
// value. Bulk is unchanged. The statistics are calculated in the library.
func BulkStats(name string, opts StatsOptions, columns ...[]float64) (BulkStatsResult, error) {
	cs, err := opts.prepare()
	if err != nil {
		return BulkStatsResult{}, err
	}
	defer cs.free()
	cname := C.CString(name)
	defer C.free(unsafe.Pointer(cname))
	id := C.rm_steam_function_id(cname)
	if id < 0 {
		return BulkStatsResult{}, fmt.Errorf("steamcgo: unknown bulk function %q", name)
	}
	var nIn, nOut C.size_t
	if C.rm_steam_function_shape(id, &nIn, &nOut) != 0 {
		return BulkStatsResult{}, fmt.Errorf("steamcgo: no shape for bulk function %q", name)
	}
	if len(columns) != int(nIn) {
		return BulkStatsResult{}, fmt.Errorf("steamcgo: %s takes %d columns, got %d", name, nIn, len(columns))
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
	ptr, lens := statsInputs(columns)
	out := make([]float64, max(10*rows, 1))
	status := make([]int32, max(rows, 1))
	store := C.int(1)
	if opts.NoValues {
		store = 0
	}
	bulkCalls.Add(1)
	rc := C.bulk_stats(id, C.size_t(rows), ptr[0], lens[0], ptr[1], lens[1], ptr[2], lens[2],
		(*C.double)(unsafe.Pointer(&out[0])), (*C.int32_t)(unsafe.Pointer(&status[0])), store, nOut, cs.p)
	if rc != 0 {
		return BulkStatsResult{}, fmt.Errorf("steamcgo: bulk call %s failed with code %d (-3: a length is not the rows and not 1; -5: bad statistics options)", name, int(rc))
	}
	res := BulkStatsResult{Stats: cs.read(opts.Histogram != nil)}
	res.Status = status[:rows]
	if !opts.NoValues {
		res.Outputs = make([][]float64, int(nOut))
		for k := range res.Outputs {
			res.Outputs[k] = out[k*rows : (k+1)*rows : (k+1)*rows]
		}
	}
	return res, nil
}

// load writes this statistics value into C memory, with the arrays of its shape.
func (st Statistics) load() *cStats {
	s := newCStats(len(st.Limits), 0, len(st.Groups), st.bins)
	s.p.column, s.p.first_row = C.size_t(st.column), C.uint64_t(st.firstRow)
	s.p.summary = st.Summary.raw
	s.p.n_limits, s.p.bins = C.size_t(len(st.Limits)), C.size_t(st.bins)
	s.p.n_groups = C.size_t(len(st.Groups))
	for k, l := range st.Limits {
		*(*C.double)(unsafe.Add(unsafe.Pointer(s.limits), 8*k)) = C.double(l.Limit)
		*(*C.uint64_t)(unsafe.Add(unsafe.Pointer(s.below), 8*k)) = C.uint64_t(l.Below)
		*(*C.uint64_t)(unsafe.Add(unsafe.Pointer(s.above), 8*k)) = C.uint64_t(l.AtOrAbove)
	}
	if h := st.Histogram; h != nil {
		s.p.low, s.p.high, s.p.hist_below, s.p.hist_above = C.double(h.Low), C.double(h.High), C.uint64_t(h.Below), C.uint64_t(h.Above)
		for k, c := range h.Counts {
			*(*C.uint64_t)(unsafe.Add(unsafe.Pointer(s.counts), 8*k)) = C.uint64_t(c)
		}
	}
	for k, g := range st.Groups {
		*(*C.rm_steam_summary)(unsafe.Add(unsafe.Pointer(s.groups), uintptr(k)*unsafe.Sizeof(C.rm_steam_summary{}))) = g.raw
	}
	return s
}

// StatsMerge joins the statistics of two parts of equal shape (the same limits, histogram edges and
// bins, and groups) into the statistics of both. The library does the arithmetic; the result equals
// the statistics of one call over all rows, up to the last bits of the mean and the deviation.
// It gives an error when the shapes differ.
func StatsMerge(a, b Statistics) (Statistics, error) {
	ca, cb := a.load(), b.load()
	defer ca.free()
	defer cb.free()
	if rc := C.rm_steam_stats_merge(ca.p, cb.p); rc != 0 {
		return Statistics{}, fmt.Errorf("steamcgo: statistics cannot be merged (code %d): the shapes differ", int(rc))
	}
	return ca.read(a.hasHist), nil
}
