//! Compare single-precision outputs with the rounded plain C result.
use ricemath_steam::Float;
use ricemath_steam_capi::{RmSteamState, RmSteamWholeState};

pub(crate) trait Values {
    fn bits(&self) -> Vec<u32>;
}
impl Values for f64 {
    fn bits(&self) -> Vec<u32> {
        vec![<f32 as Float>::from_f64(*self).to_bits()]
    }
}
impl Values for f32 {
    fn bits(&self) -> Vec<u32> {
        vec![self.to_bits()]
    }
}
impl Values for i32 {
    fn bits(&self) -> Vec<u32> {
        vec![u32::from_ne_bytes(self.to_ne_bytes())]
    }
}
impl<T: Values, const N: usize> Values for [T; N] {
    fn bits(&self) -> Vec<u32> {
        self.iter().flat_map(Values::bits).collect()
    }
}
impl<T: Values> Values for RmSteamState<T> {
    fn bits(&self) -> Vec<u32> {
        [
            &self.p, &self.t, &self.rho, &self.v, &self.u, &self.h, &self.s, &self.cp, &self.cv,
            &self.w,
        ]
        .into_iter()
        .flat_map(Values::bits)
        .collect()
    }
}
impl<T: Values> Values for RmSteamWholeState<T> {
    fn bits(&self) -> Vec<u32> {
        let mut bits = self.state.bits();
        for value in [
            &self.saturation_temperature,
            &self.saturation_pressure,
            &self.difference_to_saturation,
            &self.viscosity,
            &self.thermal_conductivity,
        ] {
            bits.extend(value.bits());
        }
        for flag in [
            self.phase,
            self.region,
            self.has_saturation_temperature,
            self.has_saturation_pressure,
            self.has_difference_to_saturation,
            self.has_thermal_conductivity,
        ] {
            bits.extend(flag.bits());
        }
        bits
    }
}

pub(crate) fn rounded_whole(mut value: RmSteamWholeState<f64>) -> RmSteamWholeState<f64> {
    // The existing whole-state API subtracts after rounding the saturation temperature to T.
    let temperature = <f32 as Float>::from_f64(value.state.t);
    let saturation = <f32 as Float>::from_f64(value.saturation_temperature);
    value.difference_to_saturation = f64::from(temperature - saturation);
    value
}
