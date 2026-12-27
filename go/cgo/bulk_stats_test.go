//go:build cgo && ricemath_capi

package steamcgo

import (
	"math"
	"testing"
)

var _ func(string, ...[]float64) (BulkResult, error) = Bulk

func temps(n int) []float64 {
	t := make([]float64, n)
	for i := range t {
		t[i] = 270 + 0.5*float64(i) // the first rows are bad (below the triple point), the last rows too
	}
	return t
}

// referenceOf calculates the figures of the plain results in the test, to check the library.
func referenceOf(x []float64, from, to int) (count, failed uint64, minimum, maximum, mean float64) {
	minimum, maximum = math.Inf(1), math.Inf(-1)
	var sum float64
	for _, v := range x[from:to] {
		p, err := SaturationPressure(v)
		if err != nil {
			failed++
			continue
		}
		count++
		sum += p
		minimum, maximum = math.Min(minimum, p), math.Max(maximum, p)
	}
	return count, failed, minimum, maximum, sum / float64(count)
}

func statsClose(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(1, math.Abs(b)) }

func checkReferenceSummary(t *testing.T, s Summary, x []float64) {
	t.Helper()
	count, failed, minimum, maximum, mean := referenceOf(x, 0, len(x))
	if s.Count != count || s.Failed != failed || !s.HasMin || !s.HasMax || !bitsEqual(s.Min, minimum) || !bitsEqual(s.Max, maximum) || !statsClose(s.Mean, mean) {
		t.Fatalf("summary %+v, want %d %d %v %v %v", s, count, failed, minimum, maximum, mean)
	}
	if failed == 0 {
		t.Fatal("the rows must have failed rows")
	}
}

// Scenario: the statistics of the reference rows equal the Rust result (summary, limits, histogram, groups).
func TestBulkStatsAgreeWithPlainResults(t *testing.T) {
	x := temps(800)
	ids := make([]int, len(x))
	for i := range ids {
		ids[i] = i % 3
	}
	opts := StatsOptions{Summary: true, Limits: []float64{0.1, 1}, Histogram: &HistogramSpec{Low: 0, High: 20, Bins: 4}, Groups: ids}
	r, err := BulkStats("saturation_pressure", opts, x)
	if err != nil {
		t.Fatal(err)
	}
	checkReferenceSummary(t, r.Stats.Summary, x)
	count := r.Stats.Summary.Count
	if len(r.Stats.Limits) != 2 || r.Stats.Limits[0].Below+r.Stats.Limits[0].AtOrAbove != count {
		t.Fatalf("limits %+v", r.Stats.Limits)
	}
	h := r.Stats.Histogram
	var inBins uint64
	for _, c := range h.Counts {
		inBins += c
	}
	if len(h.Counts) != 4 || inBins+h.Below+h.Above != count {
		t.Fatalf("histogram %+v", h)
	}
	if len(r.Stats.Groups) != 3 {
		t.Fatalf("%d groups", len(r.Stats.Groups))
	}
	var sum uint64
	for _, g := range r.Stats.Groups {
		sum += g.Count + g.Failed
	}
	if sum != uint64(len(x)) {
		t.Fatalf("groups hold %d rows", sum)
	}
	// The result columns are the columns of the plain call.
	plain, _ := Bulk("saturation_pressure", x)
	for i := range x {
		if !bitsEqual(plain.Outputs[0][i], r.Outputs[0][i]) || plain.Status[i] != r.Status[i] {
			t.Fatalf("row %d differs from Bulk", i)
		}
	}
}

// Scenario: the plain function is unchanged and a call with no statistics gives the same bits.
func TestBulkUnchangedAndStatsWithNoOptionsSameBits(t *testing.T) {
	plain := Bulk
	x := temps(100)
	a, err := plain("saturation_pressure", x)
	if err != nil {
		t.Fatal(err)
	}
	b, err := BulkStats("saturation_pressure", StatsOptions{}, x)
	if err != nil {
		t.Fatal(err)
	}
	for i := range x {
		if !bitsEqual(a.Outputs[0][i], b.Outputs[0][i]) {
			t.Fatalf("row %d", i)
		}
	}
}

// Scenario: the statistics have named fields; NoValues leaves the columns out; one library call.
func TestBulkStatsNamedFieldsNoValuesOneCall(t *testing.T) {
	x := []float64{300, 350, 400}
	before := BulkCalls()
	r, err := BulkStats("saturation_pressure", StatsOptions{Summary: true, NoValues: true}, x)
	if err != nil {
		t.Fatal(err)
	}
	if BulkCalls()-before != 1 {
		t.Fatal("more than one call into the C library")
	}
	if r.Outputs != nil || r.Stats.Summary.Count != 3 || r.Stats.Summary.Failed != 0 {
		t.Fatalf("%+v", r.Stats.Summary)
	}
	lo, _ := SaturationPressure(300)
	hi, _ := SaturationPressure(400)
	s := r.Stats.Summary
	if s.MinRow != 0 || s.MaxRow != 2 || !bitsEqual(s.Min, lo) || !bitsEqual(s.Max, hi) || math.IsNaN(s.StdDev) {
		t.Fatalf("%+v", s)
	}
	if r.Stats.Histogram != nil || r.Stats.Limits != nil || r.Stats.Groups != nil {
		t.Fatal("unasked statistics are present")
	}
}

// Scenario: merge of two parts equals the statistics of the joined input.
func TestBulkStatsMerge(t *testing.T) {
	x := temps(600)
	opts := StatsOptions{Summary: true, Limits: []float64{1}, Histogram: &HistogramSpec{Low: 0, High: 20, Bins: 5}}
	whole, err := BulkStats("saturation_pressure", opts, x)
	if err != nil {
		t.Fatal(err)
	}
	a, _ := BulkStats("saturation_pressure", opts, x[:250])
	o2 := opts
	o2.FirstRow = 250
	b, _ := BulkStats("saturation_pressure", o2, x[250:])
	m, err := StatsMerge(a.Stats, b.Stats)
	if err != nil {
		t.Fatal(err)
	}
	w, s := whole.Stats, m
	if s.Summary.Count != w.Summary.Count || s.Summary.Failed != w.Summary.Failed ||
		!bitsEqual(s.Summary.Min, w.Summary.Min) || !bitsEqual(s.Summary.Max, w.Summary.Max) ||
		s.Summary.MinRow != w.Summary.MinRow || !statsClose(s.Summary.Mean, w.Summary.Mean) || !statsClose(s.Summary.StdDev, w.Summary.StdDev) {
		t.Fatalf("merged %+v, whole %+v", s.Summary, w.Summary)
	}
	if s.Limits[0] != w.Limits[0] || s.Histogram.Below != w.Histogram.Below {
		t.Fatalf("merged limits or histogram differ")
	}
	for k := range w.Histogram.Counts {
		if s.Histogram.Counts[k] != w.Histogram.Counts[k] {
			t.Fatalf("bin %d", k)
		}
	}
	other, _ := BulkStats("saturation_pressure", StatsOptions{Summary: true, Limits: []float64{1, 2}}, x)
	if _, err := StatsMerge(a.Stats, other.Stats); err == nil {
		t.Fatal("different shapes must be refused")
	}
}

// Scenario: all-failed rows and bad options.
func TestBulkStatsAllFailedAndBadOptions(t *testing.T) {
	r, err := BulkStats("saturation_pressure", StatsOptions{Summary: true}, []float64{-1, -2})
	if err != nil {
		t.Fatal(err)
	}
	s := r.Stats.Summary
	if s.Count != 0 || s.Failed != 2 || s.HasMin || !math.IsNaN(s.Mean) {
		t.Fatalf("%+v", s)
	}
	for _, o := range []StatsOptions{
		{Limits: make([]float64, 17)},
		{Histogram: &HistogramSpec{Low: 1, High: 1, Bins: 2}},
		{Groups: []int{64}},
		{Column: -1},
	} {
		if _, err := BulkStats("saturation_pressure", o, []float64{300}); err == nil {
			t.Fatalf("%+v accepted", o)
		}
	}
}
