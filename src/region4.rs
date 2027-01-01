//! Region 4 of IAPWS-IF97: the saturation line of water.
//!
//! The specification is in spec/region4.yaml.
//!
//! Signatures (the `signatures` keys of `spec/region4.yaml` and, for the extra functions,
//! `spec/saturation_slope.yaml`):
//!
//! ```text
//! pub fn saturation_pressure<T: Float>(t: T) -> Result<T, Error>
//! pub fn saturation_temperature<T: Float>(p: T) -> Result<T, Error>
//! pub fn saturation_pressure_slope<T: Float>(t: T) -> Result<T, Error>
//! pub fn saturation_temperature_slope<T: Float>(p: T) -> Result<T, Error>
//! pub fn vaporization_enthalpy<T: Float>(t: T) -> Result<T, Error>
//! ```
//!
//! The saturation equation of IF97 is a quadratic in both `beta = (p / 1 MPa)^(1/4)` and
//! `theta = T / 1 K + n9 / (T / 1 K - n10)`:
//!
//! ```text
//! A beta^2 + B beta + C = 0,  A = theta^2 + n1 theta + n2,  B = n3 theta^2 + n4 theta + n5,
//!                             C = n6 theta^2 + n7 theta + n8
//! ```
//!
//! Method of [`saturation_pressure`]: `theta = t + n9 / (t - n10)`; `A`, `B`, `C` by Horner
//! (`(theta + n1) theta + n2`, ...); `x = 2 C / (-B + sqrt(B^2 - 4 A C))`; `p = (x x)(x x)`.
//! Method of [`saturation_temperature`]: `beta = sqrt(sqrt(p))`; `E = (beta + n3) beta + n6`,
//! `F = (n1 beta + n4) beta + n7`, `G = (n2 beta + n5) beta + n8`;
//! `D = 2 G / (-F - sqrt(F^2 - 4 E G))`; with `b = n10 + D` and `c = n9 + n10 D`,
//! `T = 2 c / (b + sqrt(b^2 - 4 c))` (the root form without cancellation; the release
//! prints the equal form `(b - sqrt(b^2 - 4 c)) / 2`).

use crate::error::{Error, check, value};
use crate::float::Float;

/// The coefficients `n1` to `n10` of the saturation equation (IAPWS-IF97).
pub(crate) const N: [f64; 10] = [
    0.116_705_214_527_67e4,
    -0.724_213_167_032_06e6,
    -0.170_738_469_400_92e2,
    0.120_208_247_024_70e5,
    -0.323_255_503_223_33e7,
    0.149_151_086_135_30e2,
    -0.482_326_573_615_91e4,
    0.405_113_405_420_57e6,
    -0.238_555_575_678_49,
    0.650_175_348_447_98e3,
];

/// The saturation pressure (`MPa`) of water at the temperature `t` (K).
/// Use it to find the pressure at which water boils at a given temperature.
///
/// Range: `273.15 <= t <= 647.096` K (the critical temperature).
///
/// # Usage
///
/// Use this for liquid/vapor equilibrium pressure from `273.15 <= t <= 647.096` K.
/// The result is in `MPa`; use [`saturation_temperature`] when pressure is known.
/// Use [`crate::saturated_liquid`] or [`crate::saturated_vapor`] for a full saturated
/// state up to 623.15 K. Do not pass Celsius or interpret the result as Pa.
/// Both float types compute in `f64`; range bounds are rounded to the input type,
/// including the `f32` critical-temperature bound.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `t` is NaN, infinite or not greater than 0;
/// [`Error::OutOfRange`] when it is outside the range; [`Error::NoValue`] if the
/// rounded result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_steam::saturation_pressure;
/// let p = saturation_pressure(373.15_f64).unwrap();
/// assert!((p - 0.101_418).abs() < 1e-6); // `MPa`
/// ```
///
/// # How it fits
///
/// [`saturation_temperature`] is the inverse. [`crate::saturated_liquid`] and
/// [`crate::saturated_vapor`] use it for the full states. See [Vapor
/// pressure](https://en.wikipedia.org/wiki/Vapor_pressure).
///
/// # See also
///
/// [`saturation_temperature`] inverts the saturation line;
/// [`crate::saturated_liquid`] and [`crate::saturated_vapor`] give the two phase states.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn saturation_pressure<T: Float>(t: T) -> Result<T, Error> {
    let t = check("t", t, 273.15, 647.096, false, "273.15 K <= t <= 647.096 K")?;
    value(pressure(t))
}

/// The saturation pressure (`MPa`) at `t` (K) without the input check (crate-internal).
pub(crate) fn pressure(t: f64) -> f64 {
    let [n1, n2, n3, n4, n5, n6, n7, n8, n9, n10] = N;
    let th = t + n9 / (t - n10);
    let a = (th + n1) * th + n2;
    let b = (n3 * th + n4) * th + n5;
    let c = (n6 * th + n7) * th + n8;
    let x = 2.0 * c / (-b + libm::sqrt(b * b - 4.0 * a * c));
    let x2 = x * x;
    x2 * x2
}

/// The saturation pressure slope (`MPa/K`) at temperature `t` (K).
/// Use it to find how fast the boiling pressure rises with temperature.
///
/// Range: `273.15 <= t <= 647.096` K.
///
/// # Usage
///
/// Use this for `dp/dT` along the saturation line; pass kelvin, and read `MPa/K`.
/// Use [`saturation_pressure`] for the pressure itself.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] or [`Error::OutOfRange`] for invalid `t`, or
/// [`Error::NoValue`] when the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_pressure_slope;
/// assert!(saturation_pressure_slope(373.15_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`saturation_temperature_slope`] is the reciprocal. The slope is tied to the heat of
/// vaporization by the [Clausius-Clapeyron
/// relation](https://en.wikipedia.org/wiki/Clausius%E2%80%93Clapeyron_relation).
/// [`saturation_pressure`] gives the pressure itself.
///
/// # See also
///
/// [`saturation_temperature_slope`] gives the reciprocal slope from pressure;
/// [`saturation_pressure`] gives the pressure.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn saturation_pressure_slope<T: Float>(t: T) -> Result<T, Error> {
    let t = check("t", t, 273.15, 647.096, false, "273.15 K <= t <= 647.096 K")?;
    if t > DD_SLOPE_ABOVE {
        return value(pressure_slope(t));
    }
    let [n1, n2, n3, n4, n5, n6, n7, _, n9, n10] = N;
    let th = t + n9 / (t - n10);
    let thp = 1.0 - n9 / ((t - n10) * (t - n10));
    let a = (th + n1) * th + n2;
    let b = (n3 * th + n4) * th + n5;
    let ap = (2.0 * th + n1) * thp;
    let bp = (2.0 * n3 * th + n4) * thp;
    let cp = (2.0 * n6 * th + n7) * thp;
    let beta = libm::sqrt(libm::sqrt(pressure(t)));
    let betap = -(ap * beta * beta + bp * beta + cp) / (2.0 * a * beta + b);
    value(4.0 * beta * beta * beta * betap)
}

/// Above this temperature (K) the slope uses [`pressure_slope`]: there the plain `f64` form
/// loses about 40 eps (SVERIF F6). Below it the plain form meets the bound, and its bits are
/// the ones that the package tests pin.
const DD_SLOPE_ABOVE: f64 = 595.0;

/// The pressure slope in double-double arithmetic (crate-internal, no input check).
///
/// Near the critical point the discriminant `B^2 - 4 A C` and the numerator
/// `A' beta^2 + B' beta + C'` cancel; in plain `f64` the rounding of the decimal
/// coefficients and of the arithmetic then gives about 40 eps. Here each coefficient is the
/// decimal value to about 106 bits (see [`Dd::decimal`]), `beta` is the root of the quadratic
/// itself, and `2 A beta + B = -sqrt(B^2 - 4 A C)` is the divisor.
pub(crate) fn pressure_slope(t: f64) -> f64 {
    let [n1, n2, n3, n4, n5, n6, n7, n8, n9, n10] = N.map(Dd::decimal);
    let one = Dd(1.0, 0.0);
    let two = Dd(2.0, 0.0);
    let t = Dd(t, 0.0);
    let d = t.sub(n10);
    let th = t.add(n9.div(d));
    let thp = one.sub(n9.div(d.mul(d)));
    let a = th.add(n1).mul(th).add(n2);
    let b = n3.mul(th).add(n4).mul(th).add(n5);
    let c = n6.mul(th).add(n7).mul(th).add(n8);
    let root = b.mul(b).sub(Dd(4.0, 0.0).mul(a).mul(c)).sqrt();
    let beta = two.mul(c).div(root.sub(b));
    let ap = two.mul(th).add(n1);
    let bp = two.mul(n3).mul(th).add(n4);
    let cp = two.mul(n6).mul(th).add(n7);
    let num = ap.mul(beta).add(bp).mul(beta).add(cp);
    let beta3 = beta.mul(beta).mul(beta);
    Dd(4.0, 0.0).mul(beta3).mul(num).mul(thp).div(root).0
}

/// A double-double number `hi + lo` with `|lo| <= ulp(hi) / 2`.
#[derive(Clone, Copy)]
struct Dd(f64, f64);

impl Dd {
    /// The 14-digit decimal coefficient that `x` rounds: `M / 10^k` with the integer `M`
    /// (exact in `f64`) recovered from `x`, and the residual of `x` taken exactly by `fma`.
    fn decimal(x: f64) -> Self {
        let mut scale = 1.0;
        while libm::fabs(x) * scale < 1e13 {
            scale *= 10.0;
        }
        let m = libm::round(x * scale);
        let rest = libm::fma(-x, scale, m);
        Self::fast(x, rest / scale)
    }

    /// `a + b` for `|a| >= |b|`, normalized.
    fn fast(a: f64, b: f64) -> Self {
        let s = a + b;
        Self(s, b - (s - a))
    }

    fn add(self, y: Self) -> Self {
        let s = self.0 + y.0;
        let v = s - self.0;
        let e = (self.0 - (s - v)) + (y.0 - v);
        Self::fast(s, e + self.1 + y.1)
    }

    fn sub(self, y: Self) -> Self {
        self.add(Self(-y.0, -y.1))
    }

    fn mul(self, y: Self) -> Self {
        let p = self.0 * y.0;
        let e = libm::fma(self.0, y.0, -p);
        Self::fast(p, e + (self.0 * y.1 + self.1 * y.0))
    }

    fn div(self, y: Self) -> Self {
        let q1 = self.0 / y.0;
        let r = self.sub(y.mul(Self(q1, 0.0)));
        let q2 = r.0 / y.0;
        let r = r.sub(y.mul(Self(q2, 0.0)));
        Self::fast(q1, q2).add(Self(r.0 / y.0, 0.0))
    }

    fn sqrt(self) -> Self {
        let s = libm::sqrt(self.0);
        let r = self.sub(Self(s, 0.0).mul(Self(s, 0.0)));
        Self::fast(s, r.0 / (2.0 * s))
    }
}

/// The saturation temperature slope (`K/MPa`) at pressure `p` (`MPa`).
/// Use it to find how fast the boiling temperature rises with pressure.
///
/// Range: `0.000611212 <= p <= 22.064` `MPa`.
///
/// # Usage
///
/// Use this for `dT/dp` along the saturation line; pass `MPa`, not Pa, and read `K/MPa`.
/// Use [`saturation_temperature`] for the temperature itself.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`], [`Error::OutOfRange`], or [`Error::NoValue`].
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::saturation_temperature_slope;
/// assert!(saturation_temperature_slope(0.1_f64).unwrap() > 0.0);
/// ```
///
/// # How it fits
///
/// [`saturation_pressure_slope`] is the reciprocal. [`saturation_temperature`] gives the
/// temperature itself. See [Boiling point](https://en.wikipedia.org/wiki/Boiling_point).
///
/// # See also
///
/// [`saturation_pressure_slope`] gives the reciprocal slope from temperature;
/// [`saturation_temperature`] gives the temperature.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn saturation_temperature_slope<T: Float>(p: T) -> Result<T, Error> {
    let p = check(
        "p",
        p,
        0.000_611_212,
        22.064,
        false,
        "0.000611212 MPa <= p <= 22.064 MPa",
    )?;
    let t = saturation_temperature(p)?;
    value(1.0 / saturation_pressure_slope(t)?)
}

/// The enthalpy of vaporization (`kJ/kg`) at temperature `t` (K).
/// Use it to find the heat that turns one kilogram of boiling liquid into steam.
///
/// Range: `273.15 <= t <= 623.15` K.
///
/// # Usage
///
/// Use this for the vapor enthalpy minus the liquid enthalpy at saturation; pass kelvin.
/// The upper limit is 623.15 K, not the critical temperature.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`], [`Error::OutOfRange`], or [`Error::NoValue`].
///
/// # Examples
///
/// ```
/// use ricemath_steam::region4::vaporization_enthalpy;
/// assert!(vaporization_enthalpy(373.15_f64).unwrap() > 2000.0);
/// ```
///
/// # How it fits
///
/// It is the gap between the enthalpies of [`crate::saturated_vapor`] and
/// [`crate::saturated_liquid`]. See [Enthalpy of
/// vaporization](https://en.wikipedia.org/wiki/Enthalpy_of_vaporization).
///
/// # See also
///
/// [`crate::saturated_liquid`] and [`crate::saturated_vapor`] give the two phase states.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn vaporization_enthalpy<T: Float>(t: T) -> Result<T, Error> {
    let t = check("t", t, 273.15, 623.15, false, "273.15 K <= t <= 623.15 K")?;
    let p = pressure(t);
    // Both enthalpies stay in f64; the difference is rounded to `T` once.
    let vapor = crate::region2::eval::<f64>(p, t)?;
    let liquid = crate::region1::eval::<f64>(p, t)?;
    value(vapor.h - liquid.h)
}

/// The saturation temperature (K) of water at the pressure `p` (`MPa`).
/// Use it to find the temperature at which water boils at a given pressure.
///
/// Range: `0.000611212 <= p <= 22.064` `MPa` (from the pressure at 273.15 K to the critical
/// pressure).
///
/// # Usage
///
/// Use this for liquid/vapor equilibrium temperature from
/// `0.000611212 <= p <= 22.064` `MPa`; the result is in K.
/// Use [`saturation_pressure`] when temperature is known. Do not pass Pa or expect Celsius.
/// For full saturated states, pass the temperature to [`crate::saturated_liquid`] or
/// [`crate::saturated_vapor`], whose upper limit is 623.15 K.
/// Both float types compute in `f64`; bounds and final results are rounded to the type.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `p` is NaN, infinite or not greater than 0;
/// [`Error::OutOfRange`] when it is outside the range; [`Error::NoValue`] if the
/// rounded result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_steam::saturation_temperature;
/// let t = saturation_temperature(0.1_f64).unwrap();
/// assert!((t - 372.755_919).abs() < 1e-6); // K
/// ```
///
/// # How it fits
///
/// [`saturation_pressure`] is the inverse, and [`crate::saturated_liquid`] and
/// [`crate::saturated_vapor`] give the full states at that temperature. See [Boiling
/// point](https://en.wikipedia.org/wiki/Boiling_point).
///
/// # See also
///
/// [`saturation_pressure`] inverts the saturation line;
/// [`crate::saturated_liquid`] and [`crate::saturated_vapor`] give the two phase states.
///
/// # f32 rule
///
/// Computes in `f64` and rounds once: the arguments go to `f64` exactly, the method runs in
/// `f64`, and each result is rounded to `T` once at the end (design point G2 of `PLAN.md`).
pub fn saturation_temperature<T: Float>(p: T) -> Result<T, Error> {
    let p = check(
        "p",
        p,
        0.000_611_212,
        22.064,
        false,
        "0.000611212 MPa <= p <= 22.064 MPa",
    )?;
    let [n1, n2, n3, n4, n5, n6, n7, n8, n9, n10] = N;
    let beta = libm::sqrt(libm::sqrt(p));
    let e = (beta + n3) * beta + n6;
    let f = (n1 * beta + n4) * beta + n7;
    let g = (n2 * beta + n5) * beta + n8;
    let d = 2.0 * g / (-f - libm::sqrt(f * f - 4.0 * e * g));
    let big = n10 + d;
    let small = n9 + n10 * d;
    value(2.0 * small / (big + libm::sqrt(big * big - 4.0 * small)))
}

pub use crate::region_u::{
    saturation_pressure_propagate, saturation_pressure_slope_propagate,
    saturation_pressure_slope_u, saturation_pressure_u, saturation_temperature_propagate,
    saturation_temperature_slope_propagate, saturation_temperature_slope_u,
    saturation_temperature_u, vaporization_enthalpy_propagate, vaporization_enthalpy_u,
};

#[rustfmt::skip]
#[path = "generated/region4.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{DD_SLOPE_ABOVE, Dd, pressure_slope, saturation_pressure_slope};
    use crate::error::Error;
    use core::num::TryFromIntError;

    fn two_pow(k: i32) -> f64 {
        libm::ldexp(1.0, k)
    }

    fn bits(x: Dd) -> (u64, u64) {
        (x.0.to_bits(), x.1.to_bits())
    }

    /// `add` keeps a small addend and both low parts exactly.
    #[test]
    fn dd_add_keeps_low_parts() {
        let one = Dd(1.0, 0.0);
        let small = Dd(two_pow(-70), 0.0);
        assert_eq!(
            bits(one.add(small)),
            (1.0_f64.to_bits(), two_pow(-70).to_bits())
        );
        let a = Dd(1.0, two_pow(-60));
        let want = two_pow(-60) + two_pow(-70);
        assert_eq!(bits(a.add(small)), (1.0_f64.to_bits(), want.to_bits()));
        let b = Dd(3.0, two_pow(-60));
        let c = Dd(5.0, two_pow(-61));
        let want = 3.0 * two_pow(-61);
        assert_eq!(bits(b.add(c)), (8.0_f64.to_bits(), want.to_bits()));
    }

    /// `sub` subtracts the low part of its argument.
    #[test]
    fn dd_sub_negates_the_low_part() {
        let r = Dd(1.0, 0.0).sub(Dd(0.5, two_pow(-60)));
        assert_eq!(bits(r), (0.5_f64.to_bits(), (-two_pow(-60)).to_bits()));
    }

    /// `mul` gives the exact product when it fits in 106 bits.
    #[test]
    fn dd_mul_is_exact_for_short_products() {
        // (1 + 2^-30)^2 = 1 + 2^-29 + 2^-60.
        let a = Dd(1.0 + two_pow(-30), 0.0);
        assert_eq!(
            bits(a.mul(a)),
            ((1.0 + two_pow(-29)).to_bits(), two_pow(-60).to_bits())
        );
        // (3 + 2^-60)(5 + 2^-61) = 15 + 13 * 2^-61 + 2^-121; the last term is below half an ulp.
        let b = Dd(3.0, two_pow(-60)).mul(Dd(5.0, two_pow(-61)));
        assert_eq!(
            bits(b),
            (15.0_f64.to_bits(), (13.0 * two_pow(-61)).to_bits())
        );
    }

    /// `div` of 1 by 3: `3 q = 1 - 2^-54` for `q = fl(1/3)`, so `1/3 = q + q 2^-54` exactly
    /// in two parts.
    #[test]
    fn dd_div_one_third() {
        let q = 1.0_f64 / 3.0;
        let r = Dd(1.0, 0.0).div(Dd(3.0, 0.0));
        assert_eq!(bits(r), (q.to_bits(), (q * two_pow(-54)).to_bits()));
    }

    /// `div` then `mul` returns the dividend to double-double accuracy.
    #[test]
    fn dd_div_round_trip() {
        for (n, d) in [
            (1.0, 7.0),
            (2.0, 3.0),
            (10.0, 9.0),
            (1.0, 10.0),
            (647.096, 22.064),
        ] {
            let q = Dd(n, 0.0).div(Dd(d, 0.0));
            let back = q.mul(Dd(d, 0.0)).sub(Dd(n, 0.0));
            assert!(back.0.abs() <= n * two_pow(-100), "{n}/{d}: {}", back.0);
        }
    }

    /// `sqrt(2)` squared is 2 to double-double accuracy.
    #[test]
    fn dd_sqrt_squares_back() {
        for x in [2.0, 3.0, 0.5, 647.096] {
            let s = Dd(x, 0.0).sqrt();
            let back = s.mul(s).sub(Dd(x, 0.0));
            assert!(back.0.abs() <= x * two_pow(-100), "{x}: {}", back.0);
        }
    }

    /// `decimal(N / 10^k)` times `10^k` is the integer `N` to double-double accuracy.
    #[test]
    fn dd_decimal_recovers_the_decimal() {
        for (x, n, scale) in [
            (9876.54321, 987_654_321.0, 1e5),
            (647.096, 647_096.0, 1e3),
            (0.1, 1.0, 10.0),
            (22.064, 22_064.0, 1e3),
            (-12345.6789, -123_456_789.0, 1e4),
            (98765.4321, 987_654_321.0, 1e4),
            // Exact in `f64`, but `x * 1e13` is not, so a scale past 14 digits leaves a residual.
            (123_456_789_012.5, 1_234_567_890_125.0, 10.0),
        ] {
            let back = Dd::decimal(x).mul(Dd(scale, 0.0)).sub(Dd(n, 0.0));
            assert!(back.0.abs() <= n.abs() * 1e-24, "{x}: {}", back.0);
        }
    }

    /// The scale search of `decimal` stops when `|x| * scale` reaches `1e13` exactly. For
    /// `1e-9` it does so at `10^22`, the last exact power of ten, and the low part is then the
    /// correctly rounded `10^-9 - x`. One more step uses an inexact scale and loses it.
    #[test]
    fn dd_decimal_stops_when_the_scaled_value_equals_the_limit() -> Result<(), TryFromIntError> {
        let x: f64 = 1e-9;
        assert_eq!((x * 1e22).to_bits(), 1e13_f64.to_bits());
        // `x` is `m * 2^-82`, so `(10^-9 - x) * 10^9 * 2^82` is an exact integer.
        assert_eq!(x.to_bits() >> 52, 1023 - 30);
        let m = (x.to_bits() & ((1 << 52) - 1)) | (1 << 52);
        let diff = (1_i128 << 82) - i128::from(m) * 1_000_000_000;
        let low = f64::from(i32::try_from(diff)?) / 1e9 * two_pow(-82);
        assert_eq!(bits(Dd::decimal(x)), (x.to_bits(), low.to_bits()));
        Ok(())
    }

    /// At exactly 595 K the slope uses the `f64` path, not the double-double path.
    #[test]
    fn slope_at_the_path_limit() -> Result<(), Error> {
        let below: f64 = saturation_pressure_slope(DD_SLOPE_ABOVE)?;
        let dd = pressure_slope(DD_SLOPE_ABOVE);
        assert_ne!(below.to_bits(), dd.to_bits());
        Ok(())
    }
}
