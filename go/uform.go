package steam

import "math"

// This file holds the shared parts of the U and Propagate forms of the plain functions.

// measuredOf pairs values and standard deviations; the slices must have the same length.
func measuredOf[T Numeric](value, stdDev []T, n int) ([]Measured[T], error) {
	if len(value) != n || len(stdDev) != n {
		return nil, &InvalidInputError{Name: "inputs", Reason: "wrong number of inputs"}
	}
	in := make([]Measured[T], n)
	for i := range value {
		in[i] = Measured[T]{Value: value[i], StdDev: stdDev[i]}
	}
	return in, nil
}

// propagateOne checks the std_dev, runs the plain function for its error, and propagates.
func propagateOne[T Numeric](f *Formula, plain func() error, value, stdDev []T, corr [][]float64) (Propagated[T], error) {
	in, err := measuredOf(value, stdDev, len(f.Inputs))
	if err != nil {
		return Propagated[T]{}, err
	}
	u, names := make([]float64, len(in)), make([]string, len(in))
	for i, m := range in {
		u[i], names[i] = toF64(m.StdDev), f.Inputs[i].Name
	}
	if err := CheckInputs(u, names, corr); err != nil {
		return Propagated[T]{}, err
	}
	if err := plain(); err != nil {
		return Propagated[T]{}, err
	}
	return Propagate1(*f, in, corr)
}

// uncertainOf is the output of a Propagate1 result, or the error.
func uncertainOf[T Float](p Propagated[T], err error) (Uncertain[T], error) {
	if err != nil {
		return Uncertain[T]{}, err
	}
	return p.Output, nil
}

// lift1 evaluates a function of one input with its slope.
func lift1(f func(x float64) (float64, float64)) Eval {
	return func(x []float64) ([]float64, [][]float64, error) {
		v, g := f(x[0])
		return []float64{v}, [][]float64{{g}}, nil
	}
}

// Dual is a value with its partial derivatives (forward mode); a comparison never uses it.
type Dual struct {
	V float64
	D []float64
}

// DualConst is a constant with n partial derivatives.
func DualConst(v float64, n int) Dual { return Dual{V: v, D: make([]float64, n)} }

// DualVar is input i of n with value v.
func DualVar(v float64, i, n int) Dual {
	d := DualConst(v, n)
	d.D[i] = 1
	return d
}

func (a Dual) lin(b Dual, v, fa, fb float64) Dual {
	d := make([]float64, len(a.D))
	for i := range d {
		d[i] = fa*a.D[i] + fb*b.D[i]
	}
	return Dual{V: v, D: d}
}

// Add returns a+b.
func (a Dual) Add(b Dual) Dual { return a.lin(b, a.V+b.V, 1, 1) }

// Sub returns a-b.
func (a Dual) Sub(b Dual) Dual { return a.lin(b, a.V-b.V, 1, -1) }

// Mul returns a*b.
func (a Dual) Mul(b Dual) Dual { return a.lin(b, a.V*b.V, b.V, a.V) }

// Div returns a/b.
func (a Dual) Div(b Dual) Dual { return a.lin(b, a.V/b.V, 1/b.V, -a.V/(b.V*b.V)) }

// Scale returns k*a.
func (a Dual) Scale(k float64) Dual { return a.lin(a, k*a.V, k, 0) }

// Shift returns a+k.
func (a Dual) Shift(k float64) Dual { return a.lin(a, a.V+k, 1, 0) }

// Sqrt returns the square root (the caller keeps V > 0).
func (a Dual) Sqrt() Dual {
	r := math.Sqrt(a.V)
	return a.lin(a, r, 0.5/r, 0)
}

// Pow returns a^e for a constant exponent (the caller keeps V >= 0).
func (a Dual) Pow(e float64) Dual {
	k := 0.0
	if e != 0 {
		k = e * math.Pow(a.V, e-1)
	}
	return a.lin(a, math.Pow(a.V, e), k, 0)
}

// Exp returns e^a.
func (a Dual) Exp() Dual {
	r := math.Exp(a.V)
	return a.lin(a, r, r, 0)
}

// Log returns the natural logarithm (the caller keeps V > 0).
func (a Dual) Log() Dual { return a.lin(a, math.Log(a.V), 1/a.V, 0) }

// ptrTo returns the address of a copy of v, so that a large value can be passed by pointer.
func ptrTo[V any](v V) *V { return &v }
