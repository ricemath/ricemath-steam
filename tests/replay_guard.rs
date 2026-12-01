//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds, the route T values and the monotonic runs of the fixtures hold
//! for exact data, for every function of the plan.

mod common;

use std::collections::HashMap;

use ricemath_steam::region1::region1;
use ricemath_steam::region4::{saturation_pressure, saturation_temperature};
use ricemath_steam::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _, _>("saturation_pressure", |a| {
        saturation_pressure(a[0]).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _, _>("saturation_temperature", |a| {
        saturation_temperature(a[0]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_field() {
    common::replay::<f64, _, _>("region1", |a| {
        region1(a[0], a[1]).map(|mut s| {
            s.h = s.u;
            s
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_kind() {
    common::replay::<f64, _, _>("region1", |a| {
        region1(a[0], a[1]).map_err(|e| match e {
            Error::OutOfRange { name, .. } => Error::InvalidInput {
                name,
                reason: "test",
            },
            other => other,
        })
    });
}

/// The release value of route T is checked: an h of region 1 that is right within the oracle
/// bound but moved by 1e-6 kJ/kg at the verification point fails.
#[test]
#[should_panic(expected = "route T")]
fn replay_rejects_a_value_off_the_release_table() {
    common::replay::<f64, _, _>("region1", |a| {
        region1(a[0], a[1]).map(|mut s| {
            if a[0].to_bits() == 3.0_f64.to_bits() && a[1].to_bits() == 300.0_f64.to_bits() {
                s.h += 1e-6;
            }
            s
        })
    });
}

/// A pressure that falls where the oracle rises fails route P (and route O).
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_direction() {
    common::replay::<f64, _, _>("saturation_pressure", |a| {
        saturation_pressure(a[0]).map(|v| 1.0 / v)
    });
}

/// The oracle of one fixture file: the value or the error of each row, by the key and the
/// bits of the arguments.
struct Oracle {
    map: HashMap<(String, Vec<u64>), Result<f64, String>>,
}

fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}

/// The argument names of the error rows.
const NAMES: [&str; 3] = ["p", "rho", "t"];

impl Oracle {
    fn new<T: Float>() -> Self {
        let map = common::rows::<T>()
            .into_iter()
            .map(|r| {
                let v = r.error.clone().map_or(Ok(r.o), Err);
                ((r.key, bits(&r.args)), v)
            })
            .collect();
        Self { map }
    }

    fn get<T: Float>(&self, key: &str, a: &[T]) -> Result<T, Error> {
        let args: Vec<f64> = a.iter().map(|v| v.to_f64()).collect();
        let name_of = |s: &str| NAMES.iter().find(|n| **n == s).copied().unwrap_or("?");
        match self.map.get(&(key.to_string(), bits(&args))) {
            Some(Ok(o)) => Ok(T::from_f64(*o)),
            Some(Err(e)) => {
                if let Some(n) = e.strip_prefix("InvalidInput:") {
                    Err(Error::InvalidInput {
                        name: name_of(n),
                        reason: "fixture",
                    })
                } else if let Some(n) = e.strip_prefix("OutOfRange:") {
                    Err(Error::OutOfRange {
                        name: name_of(n),
                        reason: "fixture",
                    })
                } else {
                    Err(Error::NoValue { reason: "fixture" })
                }
            }
            None => panic!("{key}: no row for {args:?}"),
        }
    }
}

fn helper_accepts_the_oracle<T: Float + common::Value>() -> (usize, usize, usize) {
    let oracle = Oracle::new::<T>();
    let mut keys: Vec<String> = common::rows::<T>().into_iter().map(|r| r.key).collect();
    keys.sort();
    keys.dedup();
    let mut total = (0, 0, 0);
    for key in &keys {
        let (rows, errors, t) =
            common::replay::<T, _, _>(key, |a| oracle.get::<T>(key, a)).counts();
        total = (total.0 + rows, total.1 + errors, total.2 + t);
    }
    assert_eq!(keys.len(), 64);
    total
}

#[test]
fn helper_accepts_the_f64_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f64>(), TOTAL_F64);
}

#[test]
fn helper_accepts_the_f32_oracle() {
    assert_eq!(helper_accepts_the_oracle::<f32>(), TOTAL_F32);
}

const TOTAL_F64: (usize, usize, usize) = (5960, 756, 97);
const TOTAL_F32: (usize, usize, usize) = (5960, 799, 65);
