//! Region 3 of IAPWS-IF97: water near the critical point, by density and temperature.
//!
//! Status: planned. Row `REGION-3-DENSITY-TEMPERATURE` writes this module and its test file
//! `tests/region3.rs`, and sets `status: implemented` in `spec/region3.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the citations and the
//! routes). Units of IF97: p in `MPa`, t in K, rho in kg/m^3 (see `crate::State`).
//!
//! ```text
//! pub fn region3<T: Float>(rho: T, t: T) -> Result<State<T>, Error>
//! ```
//!
//! The result holds the pressure `p` that the equation gives; `rho` and `t` are the arguments.
//!
//! Input rules (checked first, in the order of the signature, with `crate::error::check(name, v,
//! lo, hi, zero_ok, range_text)`, which takes the argument in `T`, rounds the bounds to `T` and
//! returns the `f64` value): `rho`: finite and > 0 (no upper bound); `t`: 623.15 <= t <= 863.15.
//! The boundaries of region 3 (B23, 100 `MPa`) and the two-phase part below the critical temperature
//! are not checked. Results go through `crate::state::from_gibbs` or `crate::error::value` (NaN or
//! infinite gives `Error::NoValue`).
//!
//! Compute in `f64` (convert each argument with `to_f64`) and round the results to `T` only at the
//! end (design point G2 of `PLAN.md`). Keep the order of operations below: the tolerance factors of
//! the fixture rows were measured for it with a float mirror (`tools/oracle/mirror.py`).
//!
//! The Helmholtz function `phi = n1 ln(delta) + sum n delta^I tau^J`, `delta = rho / 322`, `tau =
//! 647.096 / t`. The state is not made by `from_gibbs`; write it in this module:
//!
//! ```text
//! d = crate::series::series(&TABLE, delta, tau)
//! f = n1 * ln(delta) + d.f;  fd = n1 / delta + d.fx;  fdd = d.fxx - n1 / (delta * delta)
//! ft = d.fy;  ftt = d.fyy;  fdt = d.fxy;  rt = R * t;  tt = tau * tau   (R = crate::state::R)
//! b = delta * fd - delta * tau * fdt;   c = 2.0 * delta * fd + delta * delta * fdd
//! p = rho * rt * (delta * fd) / 1000.0;   v = 1.0 / rho
//! u = rt * (tau * ft);   h = rt * (tau * ft + delta * fd);   s = R * (tau * ft - f)
//! cp = R * (b * b / c - tt * ftt);   cv = -(R * (tt * ftt))
//! w = sqrt(1000.0 * rt * (c - b * b / (tt * ftt)))          // sqrt = libm::sqrt
//! ```
//!
//! `n1 = 0.106_580_700_285_13e1`; the terms `(I, J, n)`, sorted by `I` (39 terms):
//!
//! ```text
//! (0, 0, -0.157_328_452_902_39e2),
//! (0, 1, 0.209_443_969_743_07e2),
//! (0, 2, -0.768_677_078_787_16e1),
//! (0, 7, 0.261_859_477_879_54e1),
//! (0, 10, -0.280_807_811_486_20e1),
//! (0, 12, 0.120_533_696_965_17e1),
//! (0, 23, -0.845_668_128_125_02e-2),
//! (1, 2, -0.126_543_154_777_14e1),
//! (1, 6, -0.115_244_078_066_81e1),
//! (1, 15, 0.885_210_439_843_18),
//! (1, 17, -0.642_077_651_816_07),
//! (2, 0, 0.384_934_601_866_71),
//! (2, 2, -0.852_147_088_242_06),
//! (2, 6, 0.489_722_815_418_77e1),
//! (2, 7, -0.305_026_172_569_65e1),
//! (2, 22, 0.394_205_368_791_54e-1),
//! (2, 26, 0.125_584_084_243_08),
//! (3, 0, -0.279_993_296_987_10),
//! (3, 2, 0.138_997_995_694_60e1),
//! (3, 4, -0.201_899_150_235_70e1),
//! (3, 16, -0.821_476_371_739_63e-2),
//! (3, 26, -0.475_960_357_349_23),
//! (4, 0, 0.439_840_744_735_00e-1),
//! (4, 2, -0.444_764_354_287_39),
//! (4, 4, 0.905_720_707_197_33),
//! (4, 26, 0.705_224_500_879_67),
//! (5, 1, 0.107_705_126_263_32),
//! (5, 3, -0.329_136_232_589_54),
//! (5, 26, -0.508_710_620_411_58),
//! (6, 0, -0.221_754_008_730_96e-1),
//! (6, 2, 0.942_607_516_650_92e-1),
//! (6, 26, 0.164_362_784_479_61),
//! (7, 2, -0.135_033_722_413_48e-1),
//! (8, 26, -0.148_343_453_524_72e-1),
//! (9, 2, 0.579_229_536_280_84e-3),
//! (9, 26, 0.323_089_047_037_11e-2),
//! (10, 0, 0.809_648_029_962_15e-4),
//! (10, 1, -0.165_576_797_950_37e-3),
//! (11, 26, -0.449_238_990_618_15e-4),
//! ```
//!
//! The coefficients were typed by the seed author from memory; the generator checks them against
//! the verification values of the release (route T of the fixtures).
