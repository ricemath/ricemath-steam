//! All properties of water or steam with the phase, in one call.
//!
//! The specification is in `spec/whole_task.yaml` and the tests are in `tests/whole_task.rs`.
//!
//! ```text
//! pub fn steam_state<T: Float>(p: T, t: T) -> Result<SteamState<T>, Error>
//! pub fn steam_state_u<T: Float>(p: Measured<T>, t: Measured<T>) -> Result<SteamStateU<T>, UncertainError>
//! ```
//!
//! Method: [`crate::select::region_of`], then [`crate::select::state_pt`] for regions 1, 2 and 5
//! and [`crate::region3::region3_pt`] for region 3 at 647.096 K and above. The other fields call
//! [`crate::region4::saturation_temperature`], [`crate::region4::saturation_pressure`],
//! [`crate::viscosity::viscosity`] and [`crate::conductivity_critical::thermal_conductivity`].

use crate::error::Error;
use crate::float::Float;
use crate::select::Region;
use crate::state::State;
use crate::uncertain::{
    Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, std_dev_of,
};

/// The critical pressure, `MPa` (IAPWS-IF97 constant; citation locator missing).
pub const CRITICAL_PRESSURE: f64 = 22.064;
/// The critical temperature, K (IAPWS-IF97 constant; citation locator missing).
pub const CRITICAL_TEMPERATURE: f64 = 647.096;

/// The phase of a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Phase {
    /// Liquid water.
    Liquid,
    /// Steam.
    Vapor,
    /// Above the critical pressure and the critical temperature.
    Supercritical,
}

/// All properties of a point `(p, t)` in one record.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SteamState<T> {
    /// The phase.
    pub phase: Phase,
    /// The IF97 region.
    pub region: Region,
    /// The thermodynamic state: p, t, rho, v, u, h, s, cp, cv, w.
    pub state: State<T>,
    /// Saturation temperature at `p`, K; `None` above the critical pressure.
    pub saturation_temperature: Option<T>,
    /// Saturation pressure at `t`, `MPa`; `None` at or above the critical temperature.
    pub saturation_pressure: Option<T>,
    /// `t` minus the saturation temperature, K: above 0 is superheat, below 0 is subcooling.
    pub difference_to_saturation: Option<T>,
    /// Dynamic viscosity, Pa s.
    pub viscosity: T,
    /// Thermal conductivity, W/(m K); `None` when it has no value at this point.
    pub thermal_conductivity: Option<T>,
}

fn phase_of(p: f64, t: f64) -> Phase {
    if p > CRITICAL_PRESSURE && t > CRITICAL_TEMPERATURE {
        Phase::Supercritical
    } else if t >= CRITICAL_TEMPERATURE {
        Phase::Vapor
    } else if p > CRITICAL_PRESSURE {
        Phase::Liquid
    } else {
        match crate::region4::saturation_pressure(t) {
            Ok(ps) if p >= ps => Phase::Liquid,
            Ok(_) => Phase::Vapor,
            Err(_) => Phase::Liquid,
        }
    }
}

fn region3_gate(t: f64) -> Result<(), Error> {
    if t < CRITICAL_TEMPERATURE {
        Err(Error::OutOfRange {
            name: "t",
            reason: "region3 below 647.096 K needs the density, use region3",
        })
    } else {
        Ok(())
    }
}

/// All properties of water or steam at pressure `p` (`MPa`, absolute) and temperature `t` (K).
/// Use it to get a whole answer in one record, so that you need not join small functions.
///
/// Phase: above the critical point in both `p` and `t` it is `Supercritical`; `t` at or above
/// 647.096 K otherwise is `Vapor`; `p` above 22.064 `MPa` otherwise is `Liquid`; below both it is
/// `Liquid` when `p` is at or above the saturation pressure at `t`, else `Vapor`. On the
/// saturation line the liquid side wins, as in [`crate::select::state_pt`]; use
/// [`crate::select::saturated_vapor`], [`crate::state_pairs::state_px`] and
/// [`crate::state_pairs::state_tx`] for wet steam.
///
/// Range: the range of [`crate::select::state_pt`] and `t <= 1173.15` K (the limit of the viscosity);
/// region 3 below 647.096 K is not supported.
///
/// # Usage
///
/// Pass `p` in `MPa` (not bar or Pa) and `t` in K (not degC). Units of the record: `rho` kg/m^3,
/// `h` kJ/kg, `viscosity` Pa s, `thermal_conductivity` W/(m K).
///
/// # Errors
///
/// The errors of [`crate::select::state_pt`]. [`Error::OutOfRange`] with a reason that names
/// `region3` for region 3 below 647.096 K (it needs the density).
///
/// # Examples
///
/// ```
/// use ricemath_steam::whole_task::{Phase, steam_state};
/// let s = steam_state(1.0_f64, 300.0).unwrap();
/// assert_eq!(s.phase, Phase::Liquid);
/// assert!((s.state.rho - 996.960_320_342).abs() < 1e-6);
/// ```
///
/// # How it fits
///
/// It calls the public functions of the crate and writes no formula a second time.
///
/// # See also
///
/// [`crate::select::state_pt`], [`steam_state_u`].
///
/// # f32 rule
///
/// Each part follows its own function: computes in `f64` and rounds once.
pub fn steam_state<T: Float>(p: T, t: T) -> Result<SteamState<T>, Error> {
    let region = crate::select::region_of(p, t)?;
    let state = match region {
        Region::Three => {
            region3_gate(t.to_f64())?;
            crate::region3::region3_pt(p, t)?
        }
        _ => crate::select::state_pt(p, t)?,
    };
    let (pf, tf) = (p.to_f64(), t.to_f64());
    let saturation_temperature = if pf > CRITICAL_PRESSURE {
        None
    } else {
        crate::region4::saturation_temperature(p).ok()
    };
    let saturation_pressure = if tf >= CRITICAL_TEMPERATURE {
        None
    } else {
        crate::region4::saturation_pressure(t).ok()
    };
    let difference_to_saturation = saturation_temperature.map(|ts| T::from_f64(tf - ts.to_f64()));
    Ok(SteamState {
        phase: phase_of(pf, tf),
        region,
        state,
        saturation_temperature,
        saturation_pressure,
        difference_to_saturation,
        viscosity: crate::viscosity::viscosity(state.rho, state.t)?,
        thermal_conductivity: crate::conductivity_critical::thermal_conductivity(p, t).ok(),
    })
}

/// The record of [`steam_state_u`]: each number with its standard deviation.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct SteamStateU<T> {
    /// The phase of the nominal point.
    pub phase: Phase,
    /// The region of the nominal point.
    pub region: Region,
    /// The state fields.
    pub state: crate::steam_u::UncertainState<T>,
    /// Saturation temperature at `p`, K.
    pub saturation_temperature: Option<Field<T>>,
    /// Saturation pressure at `t`, `MPa`.
    pub saturation_pressure: Option<Field<T>>,
    /// `t` minus the saturation temperature, K.
    pub difference_to_saturation: Option<Field<T>>,
    /// Viscosity, Pa s, with the derivative through the density.
    pub viscosity: Field<T>,
    /// Thermal conductivity, W/(m K).
    pub thermal_conductivity: Option<Field<T>>,
}

fn field<T>(r: Result<Uncertain<T>, UncertainError>) -> Field<T> {
    r.map_err(|e| match e {
        UncertainError::Unavailable(u) => u,
        _ => Unavailable {
            reason: "the value has no derivative at this point",
        },
    })
}

fn viscosity_u<T: Float>(
    region: Region,
    p: Measured<T>,
    t: Measured<T>,
) -> Result<Field<T>, UncertainError> {
    let v = [p.value(), t.value()];
    let u = [p.std_dev(), t.std_dev()];
    let fields = if region == Region::Three {
        crate::region3::region3_pt_propagate(&v, &u, None)?
    } else {
        crate::select::state_pt_propagate(&v, &u, None)?
    };
    let [_, _, rho, ..] = fields;
    let rho: Propagated<T, 2> = match rho {
        Ok(r) => r,
        Err(e) => return Ok(Err(e)),
    };
    let nominal = crate::viscosity::viscosity(rho.output.value, t.value())?;
    let dv = crate::viscosity::viscosity_propagate(
        &[rho.output.value, t.value()],
        &[T::from_f64(0.0), T::from_f64(0.0)],
        None,
    )?;
    let (d_rho, d_t) = (dv.gradient[0].to_f64(), dv.gradient[1].to_f64());
    let grad = [
        d_rho * rho.gradient[0].to_f64(),
        d_rho * rho.gradient[1].to_f64() + d_t,
    ];
    let sd = [u[0].to_f64(), u[1].to_f64()];
    Ok(Ok(Uncertain {
        value: nominal,
        std_dev: T::from_f64(std_dev_of(&grad, &sd, None)),
        warning: rho.output.warning,
    }))
}

/// [`steam_state`] for inputs with a standard deviation.
/// Use it when `p` or `t` is a measured value.
///
/// The state fields come from [`crate::select::state_pt_u`] (region 3: [`crate::region3::region3_pt_u`]),
/// the saturation values from their `_u` forms. The viscosity uses the derivative of the density
/// with respect to `p` and `t`, not an independent density. Phase and region come from the
/// nominal point. A field with no derivative is `Unavailable` with the reason.
///
/// # Usage
///
/// Same units as [`steam_state`]. `p` in `MPa`, `t` in K.
///
/// # Errors
///
/// [`UncertainError::Plain`] for the errors of [`steam_state`]; [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_steam::uncertain::Measured;
/// use ricemath_steam::whole_task::steam_state_u;
/// let s = steam_state_u(Measured::new(1.0_f64, 0.001)?, Measured::new(300.0, 0.1)?)?;
/// assert!(s.viscosity.is_ok_and(|v| v.std_dev > 0.0));
/// # Ok::<(), ricemath_steam::uncertain::UncertainError>(())
/// ```
///
/// # See also
///
/// [`steam_state`].
///
/// # f32 rule
///
/// Computes in `f64` and rounds once.
pub fn steam_state_u<T: Float>(
    p: Measured<T>,
    t: Measured<T>,
) -> Result<SteamStateU<T>, UncertainError> {
    let plain = steam_state(p.value(), t.value())?;
    let state = if plain.region == Region::Three {
        crate::region3::region3_pt_u(p, t)?
    } else {
        crate::select::state_pt_u(p, t)?
    };
    let sat_t = if plain.saturation_temperature.is_some() {
        Some(field(crate::region4::saturation_temperature_u(p)))
    } else {
        None
    };
    let sat_p = if plain.saturation_pressure.is_some() {
        Some(field(crate::region4::saturation_pressure_u(t)))
    } else {
        None
    };
    let difference = sat_t.as_ref().map(|st| match st {
        Ok(a) => {
            let (x, y) = (a.std_dev.to_f64(), t.std_dev().to_f64());
            Ok(Uncertain {
                value: T::from_f64(t.value().to_f64() - a.value.to_f64()),
                std_dev: T::from_f64(libm::sqrt(x * x + y * y)),
                warning: a.warning,
            })
        }
        Err(e) => Err(*e),
    });
    let conductivity = plain
        .thermal_conductivity
        .map(|_| field(crate::conductivity_critical::thermal_conductivity_u(p, t)));
    Ok(SteamStateU {
        phase: plain.phase,
        region: plain.region,
        state,
        saturation_temperature: sat_t,
        saturation_pressure: sat_p,
        difference_to_saturation: difference,
        viscosity: viscosity_u(plain.region, p, t)?,
        thermal_conductivity: conductivity,
    })
}

#[rustfmt::skip]
#[path = "generated/whole_task.rs"]
mod forms;
pub use forms::*;
