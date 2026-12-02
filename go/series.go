package steam

// term represents n*x^i*y^j; tables are sorted by i.
type (
	term struct {
		i, j int
		n    float64
	}
	derivs struct{ f, fx, fxx, fy, fyy, fxy float64 }
)

func powi(x float64, n int) float64 {
	base, e, acc := x, uint(n), 1.
	if n < 0 {
		e = uint(-(n + 1)) + 1
	}
	for e > 0 {
		if e&1 == 1 {
			acc *= base
		}
		base *= base
		e >>= 1
	}
	if n < 0 {
		return 1 / acc
	}
	return acc
}

func sums(terms []term, y float64) (s0, s1, s2 float64) {
	for _, t := range terms {
		j, n := t.j, t.n
		s0 = s0 + float64(n*powi(y, j))
		if j != 0 {
			s1 = s1 + float64(float64(n*float64(j))*powi(y, j-1))
			if j != 1 {
				s2 = s2 + float64(float64(n*float64(j*(j-1)))*powi(y, j-2))
			}
		}
	}
	return s0, s1, s2
}

// series uses reverse Horner groups in x and ordered sums in y, matching G4.
func series(table []term, x, y float64) derivs {
	var a0, a1, a2, b0, b1, c0 float64
	prev := 0
	for end := len(table); end > 0; {
		start := end - 1
		i := table[start].i
		for start > 0 && table[start-1].i == i {
			start--
		}
		s0, s1, s2 := sums(table[start:end], y)
		if end != len(table) {
			k := powi(x, prev-i)
			a0, a1, a2, b0, b1, c0 = a0*k, a1*k, a2*k, b0*k, b1*k, c0*k
		}
		a0, b0, c0 = a0+s0, b0+s1, c0+s2
		a1 = a1 + float64(float64(i)*s0)
		b1 = b1 + float64(float64(i)*s1)
		a2 = a2 + float64(float64(i*(i-1))*s0)
		prev, end = i, start
	}
	p0, p1, p2 := powi(x, prev), powi(x, prev-1), powi(x, prev-2)
	return derivs{a0 * p0, a1 * p1, a2 * p2, b0 * p0, c0 * p0, b1 * p1}
}
