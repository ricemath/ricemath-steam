package steam

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// tsvRows reads the data lines of a table of tests/data in place (comment and header lines skipped).
func tsvRows(t *testing.T, name, header string) [][]string {
	t.Helper()
	raw, err := os.ReadFile(repoPath(t, "tests/data/"+name))
	expect(t, err == nil, name, err)
	var rows [][]string
	for _, l := range strings.Split(string(raw), "\n") {
		if l == "" || strings.HasPrefix(l, "#") || strings.HasPrefix(l, header) {
			continue
		}
		rows = append(rows, strings.Split(l, "\t"))
	}
	return rows
}

func pairsRel(got, want, scale float64) float64 {
	return math.Abs(got-want) / math.Max(math.Abs(want), scale)
}

func pairsNum(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	expect(t, err == nil, s, err)
	return v
}

func isAmbiguous(err error) bool {
	var e *OutOfRangeError
	ok := errors.As(err, &e)
	return ok && strings.HasPrefix(e.Reason, "ambiguous")
}

func pairsSkippable(name string, err error, coldLiquid bool) bool {
	var oe *OutOfRangeError
	if ok := errors.As(err, &oe); ok && name == "hs" && strings.HasPrefix(oe.Reason, "no state") {
		return true
	}
	return coldLiquid && isAmbiguous(err)
}

// Given the reference states of tests/data/state_pairs.tsv, when each state is rebuilt from a pair,
// then p, t (1e-8) and the properties (1e-7) agree, as in tests/state_pairs.rs.
func TestStatePairsReplay(t *testing.T) {
	rows := tsvRows(t, "state_pairs.tsv", "kind")
	expect(t, len(rows) >= 400, len(rows))
	counted := map[string]int{}
	check := func(name string, row []string, st State[float64], err error, coldLiquid bool) {
		p, tk, v, u, h, s := pairsNum(t, row[2]), pairsNum(t, row[3]), pairsNum(t, row[4]), pairsNum(t, row[5]), pairsNum(t, row[6]), pairsNum(t, row[7])
		if err != nil {
			expect(t, pairsSkippable(name, err, coldLiquid), name, row, err)
			return
		}
		pt := math.Max(pairsRel(st.P, p, 0), pairsRel(st.T, tk, 0))
		if coldLiquid && pt > 1e-8 {
			return // another liquid state or the wet state with the same entropy or volume
		}
		rt := 0.461526 * tk
		props := math.Max(math.Max(pairsRel(st.V, v, 0), pairsRel(st.U, u, rt)), math.Max(pairsRel(st.H, h, rt), pairsRel(st.S, s, 0.461526)))
		expect(t, pt <= 1e-8 && props <= 1e-7, name, row, pt, props)
		counted[name]++
	}
	for _, r := range rows {
		p, tk, v, h, s := pairsNum(t, r[2]), pairsNum(t, r[3]), pairsNum(t, r[4]), pairsNum(t, r[6]), pairsNum(t, r[7])
		cold := r[0] != "wet" && r[1] == "1" && tk < 285
		run := func(name string, st State[float64], err error, amb bool) { check(name, r, st, err, amb) }
		if r[0] == "wet" {
			x := pairsNum(t, r[1])
			st, err := StateTx(tk, x)
			run("tx", st, err, false)
			st, err = StatePx(p, x)
			run("px", st, err, false)
		}
		st, err := StateTs(tk, s)
		run("ts", st, err, cold)
		st, err = StateTv(tk, v)
		run("tv", st, err, false)
		st, err = StateTrho(tk, 1/v)
		run("trho", st, err, false)
		st, err = StatePv(p, v)
		run("pv", st, err, cold)
		st, err = StateHs(h, s)
		run("hs", st, err, false)
	}
	for _, name := range []string{"tx", "px", "ts", "tv", "trho", "pv", "hs"} {
		expect(t, counted[name] > 20, name, counted[name])
	}
}

func TestStatePairsEndsTwoPressuresAndInvalid(t *testing.T) {
	l, err := StateTx(400.0, 0)
	sl, slErr := SaturatedLiquid(400.0)
	if slErr != nil {
		t.Fatal(slErr)
	}
	expect(t, err == nil && l == sl, l, err)
	st, err := Region1(2.0, 275.0)
	expect(t, err == nil, err)
	two, err := PressuresTs(275.0, st.S)
	expect(t, err == nil && two.Two && math.Abs(two.P1-2) < 1e-8 && two.P2 > 10, two, err)
	_, err = StateTs(275.0, st.S+1e-9)
	expect(t, err == nil || isAmbiguous(err), err)
	_, err = StatePv(10.0, 0.0)
	expect(t, errorMatches("InvalidInput:v", err), err)
	_, err = StateTx(400.0, 1.5)
	expect(t, errorMatches("OutOfRange:x", err), err)
	_, err = StateTx(math.NaN(), 0.5)
	expect(t, errorMatches("InvalidInput:t", err), err)
	_, err = StatePx(float32(1), float32(0.5))
	expect(t, err == nil, err)
}

// Given tests/data/ionization_reference.tsv, when pKw is computed, then Table 2 agrees to the
// printed digits and the 200 grid points to 1e-12 relative.
func TestIonizationReplay(t *testing.T) {
	var checks, grid int
	for _, r := range tsvRows(t, "ionization_reference.tsv", "# ") {
		tk, rho, want := pairsNum(t, r[1]), pairsNum(t, r[2]), pairsNum(t, r[3])
		got, err := IonizationPkw(tk, rho*1000)
		expect(t, err == nil, r, err)
		switch r[0] {
		case "check":
			checks++
			digits := 0
			if i := strings.Index(r[3], "."); i >= 0 {
				digits = len(r[3]) - i - 1
			}
			expect(t, math.Abs(got-want) <= 0.5*math.Pow(10, -float64(digits)), r, got)
		case "grid":
			grid++
			expect(t, math.Abs(got-want) <= 1e-12*math.Abs(want), r, got)
		}
	}
	expect(t, checks == 6 && grid == 200, checks, grid)
	_, err := IonizationPkw(273.0, 1000.0)
	expect(t, errorMatches("OutOfRange:t", err), err)
	_, err = IonizationPkw(math.NaN(), 1000.0)
	expect(t, errorMatches("InvalidInput:t", err), err)
	_, err = IonizationPkwPt(0.0, 300.0)
	expect(t, err != nil, err)
	_, err = IonizationPkwSaturatedLiquid(700.0)
	expect(t, err != nil, err)
	s, sErr := StatePt(1.0, 350.0)
	if sErr != nil {
		t.Fatal(sErr)
	}
	a, err := IonizationPkwPt(1.0, 350.0)
	b, bErr := IonizationPkw(350.0, s.Rho)
	if bErr != nil {
		t.Fatal(bErr)
	}
	expect(t, err == nil && a == b, a, b)
	h, err := NeutralPh(10.0, 400.0)
	k, kErr := IonizationPkwPt(10.0, 400.0)
	if kErr != nil {
		t.Fatal(kErr)
	}
	expect(t, err == nil && math.Abs(h-k/2) < 1e-15, h, k)
}

// Given a pair of inputs in either order, when the property is asked by name, then it equals the
// direct function (tests/by_name.rs).
func TestPropertyByName(t *testing.T) {
	direct, directErr := StatePt(10.0, 700.0)
	if directErr != nil {
		t.Fatal(directErr)
	}
	v, err := PropertyOf(PropVolume, PropPressure, 10.0, PropTemperature, 700.0)
	expect(t, err == nil && v == direct.V, v, err)
	v, err = PropertyText("D", "T", 700.0, "P", 10.0)
	expect(t, err == nil && v == direct.Rho, v, err)
	v, err = PropertyText("Density", "p", 10.0, "t", 700.0)
	expect(t, err == nil && v == direct.Rho, v, err)
	ts, err := StateFrom(PropTemperature, direct.T, PropEntropy, direct.S)
	expect(t, err == nil && math.Abs(ts.P-10) < 1e-6, ts, err)
	hs, err := StateFrom(PropEnthalpy, direct.H, PropEntropy, direct.S)
	expect(t, err == nil && math.Abs(hs.T-700) < 1e-6, hs, err)
	td, err := StateFrom(PropTemperature, direct.T, PropDensity, direct.Rho)
	expect(t, err == nil && math.Abs(td.P-10) < 1e-6, td, err)
	wet, wetErr := StatePx(1.0, 0.5)
	if wetErr != nil {
		t.Fatal(wetErr)
	}
	pq, err := StateFrom(PropPressure, 1.0, PropQuality, 0.5)
	expect(t, err == nil && pq.T == wet.T && pq.H == wet.H && pq.V == wet.V, pq, err)
	_, err = PropertyOf(PropQuality, PropPressure, 10.0, PropTemperature, 700.0)
	expect(t, errorMatches("NoValue", err), err)
	_, err = PropertyOf(PropViscosity, PropPressure, 1.0, PropQuality, 0.5)
	expect(t, errorMatches("NoValue", err), err)
	_, err = PropertyOf(PropPrandtlNumber, PropPressure, 1.0, PropQuality, 0.5)
	expect(t, errorMatches("NoValue", err), err)
	sigma, err := PropertyOf(PropSurfaceTension, PropPressure, 1.0, PropTemperature, 400.0)
	expect(t, err == nil && sigma > 0, sigma, err)
	_, err = PropertyOf(PropVolume, PropPressure, 1.0, PropPressure, 1.0)
	expect(t, errorMatches("InvalidInput:input", err), err)
	_, err = PropertyText("bogus", "P", 1.0, "T", 400.0)
	expect(t, errorMatches("InvalidInput:output", err), err)
	_, err = PropertyText("T", "P", 1.0, "zz", 400.0)
	expect(t, errorMatches("InvalidInput:input2", err), err)
}
