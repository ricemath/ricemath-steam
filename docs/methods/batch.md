# Methods of src/batch.rs

What each public function calculates and what the code does. Sources are in docs/bibliography/.

## batch_kernel

Definition: returns the name of the routine that the batch functions use: "scalar", "avx2" or "neon". Vector kernels need the feature `simd`; without it the answer is "scalar". No equation and no error.

## force_scalar_kernel

Definition: a test hook. `true` makes the batch functions use the scalar routine; `false` restores the run-time choice. The results do not change. No equation and no error.
