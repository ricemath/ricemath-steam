I will inspect the plan and existing SIMD kernels before adding ARM64 support.
I will preserve scalar operation order and compare batch results by their bits.
I will add required cross-tool checks and run focused tests, then the project gate.
The packet contains conflicting emulator gate criteria; I will assess the repository rules before changing that behavior.
Added ARM64-aware test dispatch and short lane counts before implementation; started the cross test to prove missing NEON dispatch fails.
Added four NEON formulas with two f64 lanes and two vectors per group; f32 inputs retain exact widening and final rounding.
