//! Given scalar fixtures, batch lanes preserve bits and errors for both float types.
mod common;

use ricemath_steam::{
    BatchError, Error, Float, b23_pressure, b23_pressure_batch, b23_temperature,
    b23_temperature_batch, batch_kernel, saturation_pressure, saturation_pressure_batch,
    saturation_temperature, saturation_temperature_batch,
};

type Batch<T> = fn(&[T], &mut [Result<T, Error>]) -> Result<(), BatchError>;

trait Bits {
    fn bits(self) -> u64;
}
impl Bits for f64 {
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}

fn check<T: Float + common::Value + Bits>(
    name: &str,
    scalar: fn(T) -> Result<T, Error>,
    batch: Batch<T>,
) {
    // Given every fixture row, when batched, then scalar bits/errors and routes O/T/P agree.
    let report = common::replay::<T, T, _>(name, |a| {
        let mut out = [Err(Error::NoValue {
            reason: "unwritten",
        })];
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
    for count in [0, 1, 63, 64, 65, 200] {
        let lanes: Vec<T> = inputs.iter().copied().cycle().take(count).collect();
        let mut out = vec![
            Err(Error::NoValue {
                reason: "unwritten"
            });
            count
        ];
        assert_eq!(batch(&lanes, &mut out), Ok(()));
        for (&input, result) in lanes.iter().zip(out) {
            same(result, scalar(input));
        }
    }
    // Given one bad lane at each chunk edge, then all other lanes remain correct.
    let valid = inputs.iter().copied().find(|&x| scalar(x).is_ok()).unwrap();
    for bad in [f64::NAN, f64::INFINITY, -1.0, 1.0e6] {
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
        let sentinel = Err(Error::NoValue {
            reason: "unwritten",
        });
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

fn same<T: Float + Bits>(got: Result<T, Error>, want: Result<T, Error>) {
    match (got, want) {
        (Ok(got), Ok(want)) => {
            assert_eq!(got.bits(), want.bits());
        }
        (got, want) => assert_eq!(got, want),
    }
}

#[test]
fn fixture_bits_errors_and_lengths() {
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

#[test]
fn scalar_kernel_is_reported() {
    assert_eq!(batch_kernel(), "scalar");
}
