package steam

import (
	"fmt"
	"math"
)

// Numeric is the constraint of the uncertainty functions; it is the same set as Float.
type Numeric interface{ Float }

// Measured is one measured number: a value and its standard deviation.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured checks stdDev; the value is checked by the function that receives it.
func NewMeasured[T Numeric](value, stdDev T) (Measured[T], error) {
	if !validStdDev(toF64(stdDev)) {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact is a measured number with standard deviation 0.
func Exact[T Numeric](value T) Measured[T] { return Measured[T]{Value: value} }

func validStdDev(s float64) bool { return !math.IsNaN(s) && !math.IsInf(s, 0) && s >= 0 }

// BadStdDevError reports a negative, infinite or NaN standard deviation.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrInvalidInput.
func (e *BadStdDevError) Is(target error) bool { return target == ErrInvalidInput }

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrInvalidInput }

// UnavailableError reports an output that has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrNoValue.
func (e *UnavailableError) Is(target error) bool { return target == ErrNoValue }

// WarningKind is the kind of a Warning.
type WarningKind int

// NearLimit marks that the value plus or minus 2 standard deviations leaves a range or is near a seam.
const NearLimit WarningKind = iota + 1

// Warning names the input that causes it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String shows "near_limit: <input>".
func (w Warning) String() string { return "near_limit: " + w.Input }

// Uncertain is a result with its standard deviation and an optional warning.
type Uncertain[T Float] struct {
	Value, StdDev T
	Warning       *Warning
}

// String shows "value +/- std_dev" and the warning, if any.
func (u Uncertain[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is one output with its full gradient (also for exact inputs).
// When Err is not nil, Output.Value and Output.StdDev are NaN and Gradient is nil.
type Propagated[T Float] struct {
	Output   Uncertain[T]
	Gradient []T
	Err      error
}

// Input names one input of a formula with its inclusive range.
type Input struct {
	Name   string
	Lo, Hi float64
}

// Eval is one evaluation of a formula: the K output values and the K by N gradients.
type Eval func(x []float64) (values []float64, grads [][]float64, err error)

// Seam is a place where the formula changes. Distance is the signed distance of x from the seam
// (zero on it) with its gradient; Step is the absolute step of each output across the seam,
// computed on the seam at run time (NaN when it cannot be computed).
type Seam struct {
	Input    string
	Distance func(x []float64) (d float64, grad []float64)
	Step     func(x []float64) []float64
}

// Formula is a formula with named inputs, optional seams and an evaluation of each side.
// Side evaluates the formula with the sides of the seams marked in flip exchanged; it is only
// called with at least one flag set. Side may be nil when there are no seams.
type Formula struct {
	Inputs []Input
	Eval   Eval
	Seams  []Seam
	Side   func(x []float64, flip []bool) (values []float64, grads [][]float64, err error)
	// ZeroOK marks the inputs that accept zero (the plain function checks them with a lower limit of 0 inclusive).
	ZeroOK []bool
}

func at(m [][]float64, i, j int) float64 {
	if i < len(m) && j < len(m[i]) {
		return m[i][j]
	}
	return 0
}

// CheckInputs checks the standard deviations and the optional correlation matrix
// (symmetric, unit diagonal, entries in -1..1, positive semidefinite).
func CheckInputs(stdDev []float64, names []string, corr [][]float64) error {
	for i, s := range stdDev {
		if !validStdDev(s) {
			n := ""
			if i < len(names) {
				n = names[i]
			}
			return &BadStdDevError{Input: n}
		}
	}
	if corr == nil {
		return nil
	}
	return checkCorrelation(corr, len(stdDev))
}

func checkCorrelation(corr [][]float64, n int) error {
	if len(corr) != n {
		return &BadCorrelationError{Reason: "has the wrong size"}
	}
	for i := range n {
		if len(corr[i]) != n {
			return &BadCorrelationError{Reason: "has the wrong size"}
		}
		if corr[i][i] != 1 {
			return &BadCorrelationError{Reason: "has a diagonal other than 1"}
		}
		for j := range i {
			a, b := corr[i][j], corr[j][i]
			if math.IsNaN(a) || math.IsInf(a, 0) || math.IsNaN(b) || math.IsInf(b, 0) || a != b || math.Abs(a) > 1 {
				return &BadCorrelationError{Reason: "is not symmetric with entries in -1..1"}
			}
		}
	}
	return checkSemidefinite(corr, n)
}

// checkSemidefinite runs a Cholesky factorisation with a small tolerance (n is small).
func checkSemidefinite(corr [][]float64, n int) error {
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for i := range n {
		for j := 0; j <= i; j++ {
			s := corr[i][j]
			for k := range j {
				s -= l[i][k] * l[j][k]
			}
			d := l[j][j]
			switch {
			case i == j:
				if s < -1e-12 {
					return &BadCorrelationError{Reason: "is not positive semidefinite"}
				}
				if s > 0 {
					l[i][j] = math.Sqrt(s)
				}
			case d > 1e-12:
				l[i][j] = s / d
			case math.Abs(s) > 1e-9:
				return &BadCorrelationError{Reason: "is not positive semidefinite"}
			}
		}
	}
	return nil
}

// StdDevOf is sqrt(sum g[i] g[j] u[i] u[j] r[i][j]); corr nil means the identity.
func StdDevOf(grad, stdDev []float64, corr [][]float64) float64 {
	a := make([]float64, len(grad))
	for i := range grad {
		if i < len(stdDev) {
			a[i] = grad[i] * stdDev[i]
		}
	}
	v := 0.0
	for i, ai := range a {
		v += ai * ai
		if corr != nil {
			for j := range i {
				v += 2 * ai * a[j] * at(corr, i, j)
			}
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

func nearRange(name string, v, sd, lo, hi float64) *Warning {
	if v-2*sd < lo || v+2*sd > hi {
		return &Warning{Kind: NearLimit, Input: name}
	}
	return nil
}

func nanField[T Float](err error) Propagated[T] {
	nan := fromF64[T](math.NaN())
	return Propagated[T]{Output: Uncertain[T]{Value: nan, StdDev: nan}, Err: err}
}

// sideSet is one combination of seam sides with its gradients and steps.
type sideSet struct {
	grads [][]float64
	step  []float64
}

// PropagateAll propagates the inputs through f for every output. A nil corr is the identity.
// An output that has no correct standard deviation has NaN and Err; the call returns an error
// when no output is usable. Plain errors (range, invalid value) are returned as in a plain call.
func PropagateAll[T Numeric](f Formula, in []Measured[T], corr [][]float64) ([]Propagated[T], error) {
	n := len(f.Inputs)
	if len(in) != n {
		return nil, &InvalidInputError{Name: "inputs", Reason: "wrong number of inputs"}
	}
	x, u, names := make([]float64, n), make([]float64, n), make([]string, n)
	for i, m := range in {
		x[i], u[i], names[i] = toF64(m.Value), toF64(m.StdDev), f.Inputs[i].Name
	}
	if err := CheckInputs(u, names, corr); err != nil {
		return nil, err
	}
	var warn *Warning
	for i, m := range in {
		if _, err := check(names[i], m.Value, f.Inputs[i].Lo, f.Inputs[i].Hi, i < len(f.ZeroOK) && f.ZeroOK[i], "outside the range"); err != nil {
			return nil, err
		}
		lo, hi := float64(fromF64[T](f.Inputs[i].Lo)), float64(fromF64[T](f.Inputs[i].Hi))
		if w := nearRange(names[i], x[i], u[i], lo, hi); w != nil && warn == nil {
			warn = w
		}
	}
	vals, grads, err := f.Eval(x)
	if err != nil {
		return nil, err
	}
	sets := f.sides(x, u, corr, &warn)
	out := make([]Propagated[T], len(vals))
	usable := 0
	reason := ""
	for k, v := range vals {
		out[k] = oneOutput[T](k, v, grads[k], sets, u, corr, warn)
		if out[k].Err == nil {
			usable++
		} else if reason == "" {
			reason = out[k].Err.Error()
		}
	}
	if usable == 0 {
		return nil, &UnavailableError{Reason: reason}
	}
	return out, nil
}

// sides evaluates every combination of the seams near the nominal point.
func (f *Formula) sides(x, u []float64, corr [][]float64, warn **Warning) []sideSet {
	var near []int
	if f.Side != nil {
		for s, sm := range f.Seams {
			d, g := sm.Distance(x)
			if sd := StdDevOf(g, u, corr); sd > 0 && math.Abs(d) <= 2*sd {
				near = append(near, s)
			}
		}
	}
	if len(near) == 0 {
		return nil
	}
	if *warn == nil {
		*warn = &Warning{Kind: NearLimit, Input: f.Seams[near[0]].Input}
	}
	steps := make([][]float64, len(near))
	nout := 0
	for i, s := range near {
		steps[i] = f.Seams[s].Step(x)
		nout = max(nout, len(steps[i]))
	}
	var sets []sideSet
	for mask := 1; mask < 1<<len(near); mask++ {
		flip := make([]bool, len(f.Seams))
		for i, s := range near {
			flip[s] = mask&(1<<i) != 0
		}
		_, g, err := f.Side(x, flip)
		set := sideSet{grads: g, step: make([]float64, nout)}
		for i := range near {
			if mask&(1<<i) == 0 {
				continue
			}
			for k := range set.step {
				if k < len(steps[i]) {
					set.step[k] += steps[i][k]
				} else {
					set.step[k] = math.NaN()
				}
			}
		}
		if err != nil {
			set.grads = nil
		}
		sets = append(sets, set)
	}
	return sets
}

func oneOutput[T Float](k int, v float64, g0 []float64, sets []sideSet, u []float64, corr [][]float64, warn *Warning) Propagated[T] {
	grad := append([]float64(nil), g0...)
	if len(sets) > 0 {
		big, step := StdDevOf(g0, u, corr), 0.0
		for _, s := range sets {
			if s.grads == nil || k >= len(s.grads) || k >= len(s.step) || math.IsNaN(s.step[k]) {
				return nanField[T](&UnavailableError{Reason: "the other side of a seam has no value"})
			}
			step = max(step, s.step[k])
			if sd := StdDevOf(s.grads[k], u, corr); sd > big {
				big, grad = sd, append([]float64(nil), s.grads[k]...)
			}
		}
		if step > 0.01*big {
			return nanField[T](&UnavailableError{Reason: "jump at a seam: the output changes by more than 1% of its std_dev"})
		}
		if big > 0 {
			c := (big + step) / big
			for i := range grad {
				grad[i] *= c
			}
		}
	}
	for i := range grad {
		if math.IsNaN(grad[i]) || math.IsInf(grad[i], 0) {
			if i < len(u) && u[i] > 0 {
				return nanField[T](&UnavailableError{Reason: "the slope is not finite at this point"})
			}
			grad[i] = 0
		}
	}
	val, err := value[T](v)
	if err != nil {
		return nanField[T](err)
	}
	g := make([]T, len(grad))
	for i, x := range grad {
		g[i] = fromF64[T](x)
	}
	return Propagated[T]{
		Output:   Uncertain[T]{Value: val, StdDev: fromF64[T](StdDevOf(grad, u, corr)), Warning: warn},
		Gradient: g,
	}
}

// Propagate1 is PropagateAll for a formula with one output; an unusable output is an error.
func Propagate1[T Numeric](f Formula, in []Measured[T], corr [][]float64) (Propagated[T], error) {
	out, err := PropagateAll(f, in, corr)
	if err != nil {
		return Propagated[T]{}, err
	}
	if out[0].Err != nil {
		return Propagated[T]{}, out[0].Err
	}
	return out[0], nil
}
