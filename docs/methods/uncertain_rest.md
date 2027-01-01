# Remaining forms with uncertainty

## Independent inputs

Derivation: expand each scalar output at the nominal input to first order:
`delta f = sum_i (df/dx_i) delta x_i`. Independence makes the cross terms
in its variance zero, so `s_f^2 = sum_i (df/dx_i s_i)^2`.
The implementation accumulates these terms with `libm::hypot`.

For each non-exact input, two central difference widths and separate left and
right estimates must agree. Richardson extrapolation removes the leading
quadratic error. A one-sided estimate is used only at a domain edge.
Nonfinite or inconsistent slopes give an unavailable result. Exact inputs
are not varied. A two-standard-deviation domain excursion gives NearLimit.

The nominal call is evaluated independently in the original input type, so
its value retains the plain result bits, including f32 rounding. State fields
use the same rule separately; a field undefined in a wet mixture remains
unavailable. The marginal deviations do not encode correlations between fields.

Precision: slopes and deviations are evaluated in f64 and rounded once to the
output type. This is first-order propagation, intended for small deviations
within one smooth physical phase, not a nonlinear confidence interval.

The examples are executable rustdoc on every form in `uncertain_rest`.
