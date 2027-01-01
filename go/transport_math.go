package steam

import "math"

// The elementary approximations below are adapted from rust-lang/libm 0.2.16
// (MIT), src/math/exp.rs and src/math/pow.rs. The latter is specialized to the
// surface-tension exponent and its positive, normal input range. Matching the
// Rust evaluation order avoids a platform-dependent difference from math.Pow
// and math.Exp. Explicit conversions prevent fused multiply-add operations.
//
// Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
// Permission to use, copy, modify, and distribute this software is freely
// granted, provided that this notice is preserved.

const (
	transportP1 = 1.66666666666666019037e-01
	transportP2 = -2.77777777770155933842e-03
	transportP3 = 6.61375632143793436117e-05
	transportP4 = -1.65339022054652515390e-06
	transportP5 = 4.13813679705723846039e-08
)

func transportPolynomial(x float64) float64 {
	return transportP1 + float64(x*(transportP2+float64(x*(transportP3+float64(x*(transportP4+float64(x*transportP5)))))))
}

// transportExp uses the same range reduction, rational approximation and binary
// scaling as libm::exp. Floating-point exception flags are not part of the API.
func transportExp(x float64) float64 {
	const (
		ln2hi  = 6.93147180369123816490e-01
		ln2lo  = 1.90821492927058770002e-10
		invln2 = 1.44269504088896338700e+00
	)
	hx := uint32(math.Float64bits(x)>>32) & 0x7fffffff
	if hx >= 0x4086232b {
		if math.IsNaN(x) {
			return x
		}
		if x > 709.782712893383973096 {
			return x * 0x1p1023
		}
		if x < -745.13321910194110842 {
			return 0
		}
	}
	var hi, lo float64
	k := 0
	switch {
	case hx > 0x3fd62e42:
		sign := 0
		if math.Signbit(x) {
			sign = 1
		}
		if hx >= 0x3ff0a2b2 {
			half := 0.5
			if sign != 0 {
				half = -0.5
			}
			k = int(float64(invln2*x) + half)
		} else {
			k = 1 - 2*sign
		}
		hi = x - float64(float64(k)*ln2hi)
		lo = float64(k) * ln2lo
		x = hi - lo
	case hx > 0x3e300000:
		hi = x
	default:
		return 1 + x
	}
	xx := x * x
	c := x - float64(xx*transportPolynomial(xx))
	y := 1 + (float64(x*c)/(2-c) - lo + hi)
	return math.Ldexp(y, k)
}

func transportHigh(x float64) float64 {
	return math.Float64frombits(math.Float64bits(x) & 0xffffffff00000000)
}

// surfaceLog computes split log2(x) for the positive tau values reachable from the
// checked surface-tension temperatures. These are normal, below one, and their
// powers are normal, so general pow sign/overflow/subnormal branches are absent.
func surfaceLog(x float64) (float64, float64) {
	const (
		y   = float64(1.256)
		l1  = 5.99999999999994648725e-01
		l2  = 4.28571428578550184252e-01
		l3  = 3.33333329818377432918e-01
		l4  = 2.72728123808534006489e-01
		l5  = 2.30660745775561754067e-01
		l6  = 2.06975017800338417784e-01
		cp  = 9.61796693925975554329e-01
		cpH = 9.61796700954437255859e-01
		cpL = -7.02846165095275826516e-09
	)
	ix := math.Float64bits(x) >> 32
	n := int(ix>>20) - 0x3ff
	j := ix & 0x000fffff
	ix = j | 0x3ff00000
	k := 0
	if j > 0x3988e {
		if j < 0xbb67a {
			k = 1
		} else {
			n++
			ix -= 0x00100000
		}
	}
	ax := math.Float64frombits(ix<<32 | math.Float64bits(x)&0xffffffff)
	bp := [2]float64{1, 1.5}
	dpH := [2]float64{0, 5.84962487220764160156e-01}
	dpL := [2]float64{0, 1.35003920212974897128e-08}
	u := ax - bp[k]
	v := 1 / (ax + bp[k])
	ss := u * v
	sH := transportHigh(ss)
	tH := math.Float64frombits((((ix >> 1) | 0x20000000) + 0x00080000 + (uint64(k) << 18)) << 32)
	tL := ax - (tH - bp[k])
	sL := v * ((u - float64(sH*tH)) - float64(sH*tL))
	s2 := ss * ss
	r := float64(s2*s2) * (l1 + float64(s2*(l2+float64(s2*(l3+float64(s2*(l4+float64(s2*(l5+float64(s2*l6))))))))))
	r += float64(sL * (sH + ss))
	s2 = sH * sH
	tH = transportHigh(3 + s2 + r)
	tL = r - ((tH - 3) - s2)
	u = sH * tH
	v = float64(sL*tH) + float64(tL*ss)
	pH := transportHigh(u + v)
	pL := v - (pH - u)
	zH := cpH * pH
	zL := float64(cpL*pH) + float64(pL*cp) + dpL[k]
	t1 := transportHigh(((zH + zL) + dpH[k]) + float64(n))
	t2 := zL - (((t1 - float64(n)) - dpH[k]) - zH)
	return t1, t2
}

// surfacePower multiplies the split log by the fixed surface-tension exponent.
func surfacePower(x float64) float64 {
	const y = float64(1.256)
	t1, t2 := surfaceLog(x)
	y1 := transportHigh(y)
	pL := float64((y-y1)*t1) + float64(y*t2)
	pH := y1 * t1
	return surfaceExp2(pH, pL)
}

// surfaceExp2 reconstructs the normal power result from its split binary log.
func surfaceExp2(pH, pL float64) float64 {
	const (
		lg2  = 6.93147180559945286227e-01
		lg2H = 6.93147182464599609375e-01
		lg2L = -1.90465429995776804525e-09
	)
	z := pL + pH
	j := math.Float64bits(z) >> 32
	i := j & 0x7fffffff
	k := int(i>>20) - 0x3ff
	n := 0
	if i > 0x3fe00000 {
		ni := j + (0x00100000 >> (k + 1))
		k = int((ni&0x7fffffff)>>20) - 0x3ff
		t := math.Float64frombits((ni & ^(0x000fffff >> k)) << 32)
		mantissa := int(ni&0x000fffff) | 0x00100000
		n = mantissa >> (20 - k)
		if j&0x80000000 != 0 {
			n = -n
		}
		pH -= t
	}
	t := transportHigh(pL + pH)
	u := t * lg2H
	v := float64((pL-(t-pH))*lg2) + float64(t*lg2L)
	z = u + v
	w := v - (z - u)
	t = z * z
	t1 := z - float64(t*transportPolynomial(t))
	r := float64(z*t1)/(t1-2) - (w + float64(z*w))
	z = 1 - (r - z)
	return math.Ldexp(z, n)
}
