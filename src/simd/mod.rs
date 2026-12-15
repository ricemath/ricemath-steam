//! Run-time kernel choice. Every kernel gives the bits of the scalar functions.

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "x86_64")]
mod x86_64;

use core::sync::atomic::{AtomicBool, Ordering};

/// The batch function that a kernel evaluates.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Op {
    B23Pressure,
    B23Temperature,
    SaturationPressure,
    SaturationTemperature,
}

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Forces the scalar kernel (test hook).
pub(crate) fn force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::Relaxed);
}

/// True when the AVX2 kernel is available and not forced off.
pub(crate) fn avx2() -> bool {
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    {
        !FORCE_SCALAR.load(Ordering::Relaxed) && std::is_x86_feature_detected!("avx2")
    }
    #[cfg(not(all(target_arch = "x86_64", feature = "std")))]
    {
        false
    }
}

/// True when the NEON kernel is available and not forced off.
pub(crate) fn neon() -> bool {
    cfg!(target_arch = "aarch64") && !FORCE_SCALAR.load(Ordering::Relaxed)
}

/// Raw `f64` formulas of four inputs, without checks; `None` for scalar dispatch.
pub(crate) fn eval4(op: Op, x: [f64; 4]) -> Option<[f64; 4]> {
    #[cfg(target_arch = "x86_64")]
    if avx2() {
        return Some(x86_64::eval4(op, x));
    }
    #[cfg(target_arch = "aarch64")]
    if neon() {
        return Some(aarch64::eval4(op, x));
    }
    let _ = (op, x);
    None
}
