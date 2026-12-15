//! Given scalar fixtures, batch lanes preserve bits and errors for both float types.
mod common;

const UNWRITTEN: Error = Error::NoValue {
    reason: "unwritten",
};

use ricemath_steam::{
    BatchError, Error, Float, b23_pressure, b23_pressure_batch, b23_temperature,
    b23_temperature_batch, batch_kernel, saturation_pressure, saturation_pressure_batch,
    saturation_temperature, saturation_temperature_batch,
};

type Batch<T> = fn(&[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

fn check<T: Float + common::Value>(name: &str, scalar: fn(T) -> Result<T, Error>, batch: Batch<T>) {
    // Given every fixture row, when batched, then scalar bits/errors and routes O/T/P agree.
    let report = common::replay::<T, T, _>(name, |a| {
        let mut out = [Err(UNWRITTEN)];
        assert_eq!(batch(a, &mut out), Ok(()));
        same(out[0], scalar(a[0]));
        out[0]
    });
    assert!(report.counts().0 > 0);
    let rows = common::rows::<T>();
    let inputs: Vec<T> = rows
        .iter()
        .filter(|r| r.key == name)
        .map(|r| T::from_f64(r.args[0]))
        .collect();
    for count in [0, 1, 2, 3, 4, 5, 63, 64, 65, 200] {
        let lanes: Vec<T> = inputs.iter().copied().cycle().take(count).collect();
        let mut out = vec![Err(UNWRITTEN); count];
        assert_eq!(batch(&lanes, &mut out), Ok(()));
        for (&input, result) in lanes.iter().zip(out) {
            same(result, scalar(input));
        }
    }
    // Given a grid of valid inputs, when batched, then every lane has scalar bits.
    let (lo, hi) = inputs
        .iter()
        .copied()
        .filter(|&x| scalar(x).is_ok())
        .map(Float::to_f64)
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x), hi.max(x))
        });
    let grid: Vec<T> = (0..257)
        .map(|i| T::from_f64(lo + (hi - lo) * f64::from(i) / 256.0))
        .collect();
    let mut out = vec![Err(UNWRITTEN); grid.len()];
    assert_eq!(batch(&grid, &mut out), Ok(()));
    for (&input, result) in grid.iter().zip(out) {
        same(result, scalar(input));
    }
    // Given one bad lane at each chunk edge, then all other lanes remain correct.
    let valid = inputs.iter().copied().find(|&x| scalar(x).is_ok()).unwrap();
    for bad in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -0.0,
        0.0,
        -1.0,
        1.0e6,
    ] {
        for index in [0, 63, 64, 199] {
            let mut lanes = vec![valid; 200];
            lanes[index] = T::from_f64(bad);
            let mut out = vec![Ok(valid); 200];
            assert_eq!(batch(&lanes, &mut out), Ok(()));
            for (&input, result) in lanes.iter().zip(out) {
                same(result, scalar(input));
            }
        }
    }
    // Given shorter or longer output, when called, then no lane is written.
    for (input_len, output_len) in [(0, 1), (1, 0), (64, 63), (64, 65), (200, 199)] {
        let lanes = vec![valid; input_len];
        let sentinel = Err(UNWRITTEN);
        let mut out = vec![sentinel; output_len];
        assert_eq!(
            batch(&lanes, &mut out),
            Err(BatchError::LengthMismatch {
                input: input_len,
                output: output_len,
            })
        );
        assert!(out.iter().all(|&v| v == sentinel));
    }
}

fn same<T: Float>(got: Result<T, Error>, want: Result<T, Error>) {
    // Successful outputs are finite; exact f32 widening preserves every bit distinction.
    assert_eq!(
        got.map(|x| x.to_f64().to_bits()),
        want.map(|x| x.to_f64().to_bits()),
    );
}

fn run_all() {
    macro_rules! run {
        ($($scalar:ident => $batch:ident),+ $(,)?) => {$({
            check::<f64>(stringify!($scalar), $scalar, $batch);
            check::<f32>(stringify!($scalar), $scalar, $batch);
        })+};
    }
    run!(b23_pressure => b23_pressure_batch, b23_temperature => b23_temperature_batch,
        saturation_pressure => saturation_pressure_batch,
        saturation_temperature => saturation_temperature_batch);
}

#[cfg(not(feature = "simd"))]
#[test]
fn fixture_bits_errors_and_lengths() {
    assert_eq!(batch_kernel(), "scalar");
    run_all();
}

// Given the feature, when the kernel is forced scalar or left to the run-time check, then the
// same cases pass with the scalar bits. One test, because the hook is a process-wide switch.
#[cfg(feature = "simd")]
#[test]
fn fixture_bits_errors_and_lengths_both_kernels() {
    ricemath_steam::batch::force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    run_all();
    ricemath_steam::batch::force_scalar_kernel(false);
    #[cfg(all(target_arch = "x86_64", feature = "std"))]
    let expected = if std::arch::is_x86_feature_detected!("avx2") {
        "avx2"
    } else {
        "scalar"
    };
    #[cfg(target_arch = "aarch64")]
    let expected = "neon";
    #[cfg(not(any(target_arch = "aarch64", all(target_arch = "x86_64", feature = "std"))))]
    let expected = "scalar";
    assert_eq!(batch_kernel(), expected);
    run_all();
}
