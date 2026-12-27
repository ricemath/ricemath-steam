# Python package

## Status

`python/pyrmathsteam` is the Python package over the Rust library. Its PyPI name is `pyrmathsteam`.
The wheel uses the compiled pyo3 module `pyrmathsteam._native_pyo3`: maturin builds it as an abi3
wheel (`cp311-abi3-<platform>`, one wheel for CPython 3.11 and later). The wheel also holds the
ctypes layer and the C library in `pyrmathsteam/_lib/`; `import pyrmathsteam` uses the compiled module,
and falls back to the ctypes layer only when the compiled module is missing (for example a source
checkout on `PYTHONPATH`). Both give the same names, signatures, results and error classes. The
package uses only the Python standard library at runtime. Tests use pytest.

## Install

```sh
pip install pyrmathsteam
```

```python
import pyrmathsteam
```

The package needs Python 3.11 or later.
The wheel has no runtime dependency.
The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows AMD64

`.github/workflows/wheels.yml` builds the wheels with maturin-action.
It runs the replay and the parity tests against each installed wheel.

### Build from source

You need `cargo` and `maturin`. These commands are for Linux.
Start in the repository root.

```sh
cargo build --release --locked -p ricemath-steam-capi
mkdir -p python/pyrmathsteam/_lib
cp target/release/libricemath_steam_capi.so python/pyrmathsteam/_lib/
cd python
maturin build --release --out ../target/wheels
```

On macOS, the library file is `libricemath_steam_capi.dylib`.
On Windows, the library file is `ricemath_steam_capi.dll`.
The wheel step of `tools/gate.sh` builds a wheel and installs it in a new virtual environment.

## ctypes and pyo3 call overhead

Time of one call, best of 5 runs of 200000 calls with `timeit`, CPython 3.14.4 on x86_64 Linux,
release builds, from the installed wheel (`pyrmathsteam._functions` is the ctypes layer):

| Layer | `saturation_pressure(373.15)` (ns) | `region1(3.0, 300.0)` (ns) |
|---|---|---|
| ctypes | 6944 | 19258 |
| pyo3 | 269 | 6497 |

The ctypes layer converts each argument and builds the output and detail structs in Python on
every call; the pyo3 module does this in Rust. The calculation itself is the same Rust code. The
numbers depend on the machine; they show the size of the per-call overhead, not a promise.

## Why ctypes

The standard-library `ctypes` module calls the existing C ABI directly. The ctypes layer contains
no thermodynamic equations and needs no compiled Python extension, so it is the fallback. It uses the same Rust core as C,
with explicit C prototypes and caller-owned output and error detail structs.

## Setup

From the repository root, build the shared C library and run the example:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-steam-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader searches `RICEMATH_STEAM_LIB` first, then `_lib/` next to `_native.py` (the
installed wheel), then `target/release/libricemath_steam_capi.so` on Linux,
`target/release/libricemath_steam_capi.dylib` on macOS, or
`target/release/ricemath_steam_capi.dll` on Windows. To use another build, set
`RICEMATH_STEAM_LIB` to the shared library's path. An explicit path takes precedence over the
other places; a missing file raises `LibraryNotFoundError`. From a checkout, keep `python/` on
`PYTHONPATH` for imports.
The environment variable selects the native library, not the Python package location.

## API

Import with `import pyrmathsteam as steam`. Functions accept positional or keyword arguments
in the listed order. Unsuffixed names use C `double`; `_f32` names use C `float` for inputs and
outputs. Both return Python floats, immutable `State` objects, `Region` values or tuples.
Input ranges and units match the corresponding Rust and [C functions](c-api.md).

The following table names every public export. For each function the two C names correspond
to the two Python names in order. All computational functions can raise `SteamError` subclasses.

| Python name | C function or representation | Inputs | Result |
|---|---|---|---|
| `b23_pressure`, `b23_pressure_f32` | `rm_steam_b23_pressure`, `rm_steam_b23_pressure_f32` | t (K) | float (MPa) |
| `b23_temperature`, `b23_temperature_f32` | `rm_steam_b23_temperature`, `rm_steam_b23_temperature_f32` | p (MPa) | float (K) |
| `thermal_conductivity_background`, `thermal_conductivity_background_f32` | `rm_steam_thermal_conductivity_background`, `rm_steam_thermal_conductivity_background_f32` | rho (kg/m³), t (K) | float (W/(m K)), without critical enhancement |
| `region1`, `region1_f32` | `rm_steam_region1`, `rm_steam_region1_f32` | p, t | State |
| `region2`, `region2_f32` | `rm_steam_region2`, `rm_steam_region2_f32` | p, t | State |
| `region3`, `region3_f32` | `rm_steam_region3`, `rm_steam_region3_f32` | rho, t | State |
| `region2_metastable`, `region2_metastable_f32` | `rm_steam_region2_metastable`, `rm_steam_region2_metastable_f32` | p, t | State |
| `dielectric_constant`, `dielectric_constant_f32` | `rm_steam_dielectric_constant`, `rm_steam_dielectric_constant_f32` | t, rho | float |
| `call_batch`, `call_array` | `rm_steam_call_batch`, `rm_steam_call_batch_stats`, `rm_steam_function_id` | function name, input columns, optional statistics keywords | arrays and status, or `Statistics` |
| `Statistics`, `Summary` | `rm_steam_stats_merge`, `rm_steam_summary_merge` | the statistics of a bulk call | named fields and `merge` |
| `refractive_index`, `refractive_index_f32` | `rm_steam_refractive_index`, `rm_steam_refractive_index_f32` | t, rho, wavelength | float |
| `thermal_conductivity_rho_t`, `thermal_conductivity_rho_t_f32` | `rm_steam_thermal_conductivity_rho_t`, `rm_steam_thermal_conductivity_rho_t_f32` | rho, t | float |
| `state_px`, `state_px_f32` | `rm_steam_state_px`, `rm_steam_state_px_f32` | p (MPa), x | State |
| `state_tx`, `state_tx_f32` | `rm_steam_state_tx`, `rm_steam_state_tx_f32` | t (K), x | State |
| `state_tv`, `state_tv_f32` | `rm_steam_state_tv`, `rm_steam_state_tv_f32` | t (K), v (m³/kg) | State |
| `state_trho`, `state_trho_f32` | `rm_steam_state_trho`, `rm_steam_state_trho_f32` | t (K), rho (kg/m³) | State |
| `state_pv`, `state_pv_f32` | `rm_steam_state_pv`, `rm_steam_state_pv_f32` | p (MPa), v (m³/kg) | State |
| `state_hs`, `state_hs_f32` | `rm_steam_state_hs`, `rm_steam_state_hs_f32` | h (kJ/kg), s (kJ/(kg K)) | State |
| `state_ts`, `state_ts_f32` | `rm_steam_state_ts`, `rm_steam_state_ts_f32` | t (K), s (kJ/(kg K)) | State; error `ambiguous` carries both pressures in `expected_value` and `found_value` |
| `pressures_ts`, `pressures_ts_f32` | `rm_steam_pressures_ts`, `rm_steam_pressures_ts_f32` | t (K), s | tuple of one or two pressures (MPa) |
| `ionization_pkw`, `ionization_pkw_f32` | `rm_steam_ionization_pkw`, `rm_steam_ionization_pkw_f32` | t (K), rho (kg/m³) | float (pKw) |
| `ionization_pkw_pt`, `ionization_pkw_pt_f32` | `rm_steam_ionization_pkw_pt`, `rm_steam_ionization_pkw_pt_f32` | p (MPa), t (K) | float (pKw) |
| `ionization_pkw_saturated_liquid`, `ionization_pkw_saturated_liquid_f32` | `rm_steam_ionization_pkw_saturated_liquid`, `rm_steam_ionization_pkw_saturated_liquid_f32` | t (K) | float (pKw) |
| `neutral_ph`, `neutral_ph_f32` | `rm_steam_neutral_ph`, `rm_steam_neutral_ph_f32` | p (MPa), t (K) | float (pH) |
| `steam_state`, `steam_state_f32` | `rm_steam_steam_state`, `rm_steam_steam_state_f32` | p (MPa), t (K) | `SteamState`: phase, region, state, saturation values, viscosity, conductivity; an absent field is `None` |
| `property_code`, `property_code_f32` | `rm_steam_property`, `rm_steam_property_f32` | output code, input1 code, value1, input2 code, value2 | float (SI units of the crate) |
| `property_text`, `property_text_f32` | `rm_steam_property_text`, `rm_steam_property_text_f32` | output name, input1 name, value1, input2 name, value2 | float (names as text, for example `"D"`, `"P"`, `"T"`) |
| `region5`, `region5_f32` | `rm_steam_region5`, `rm_steam_region5_f32` | p, t | State |
| `saturation_pressure`, `saturation_pressure_f32` | `rm_steam_saturation_pressure`, `rm_steam_saturation_pressure_f32` | t | float (MPa) |
| `saturation_temperature`, `saturation_temperature_f32` | `rm_steam_saturation_temperature`, `rm_steam_saturation_temperature_f32` | p | float (K) |
| `saturation_pressure_slope`, `saturation_pressure_slope_f32` | `rm_steam_saturation_pressure_slope`, `rm_steam_saturation_pressure_slope_f32` | t | float (MPa/K) |
| `saturation_temperature_slope`, `saturation_temperature_slope_f32` | `rm_steam_saturation_temperature_slope`, `rm_steam_saturation_temperature_slope_f32` | p | float (K/MPa) |
| `vaporization_enthalpy`, `vaporization_enthalpy_f32` | `rm_steam_vaporization_enthalpy`, `rm_steam_vaporization_enthalpy_f32` | t | float (kJ/kg) |
| `region3_pt`, `region3_pt_f32` | `rm_steam_region3_pt`, `rm_steam_region3_pt_f32` | p, t | State |
| `saturated_liquid_region3`, `saturated_liquid_region3_f32` | `rm_steam_saturated_liquid_region3`, `rm_steam_saturated_liquid_region3_f32` | t | State |
| `saturated_vapor_region3`, `saturated_vapor_region3_f32` | `rm_steam_saturated_vapor_region3`, `rm_steam_saturated_vapor_region3_f32` | t | State |
| `region5_thermal_coefficients`, `region5_thermal_coefficients_f32` | `rm_steam_region5_thermal_coefficients`, `rm_steam_region5_thermal_coefficients_f32` | p, t | tuple (alpha, kappa, mu) |
| `region5_ph`, `region5_ph_f32` | `rm_steam_region5_ph`, `rm_steam_region5_ph_f32` | p, h | State |
| `region5_ps`, `region5_ps_f32` | `rm_steam_region5_ps`, `rm_steam_region5_ps_f32` | p, s | State |
| `region_of`, `region_of_f32` | `rm_steam_region_of`, `rm_steam_region_of_f32` | p, t | Region |
| `state_pt`, `state_pt_f32` | `rm_steam_state_pt`, `rm_steam_state_pt_f32` | p, t | State |
| `saturated_liquid`, `saturated_liquid_f32` | `rm_steam_saturated_liquid`, `rm_steam_saturated_liquid_f32` | t | State |
| `saturated_vapor`, `saturated_vapor_f32` | `rm_steam_saturated_vapor`, `rm_steam_saturated_vapor_f32` | t | State |
| `state_ph`, `state_ph_f32` | `rm_steam_state_ph`, `rm_steam_state_ph_f32` | p, h | State |
| `state_ps`, `state_ps_f32` | `rm_steam_state_ps`, `rm_steam_state_ps_f32` | p, s | State |
| `thermal_coefficients_pt`, `thermal_coefficients_pt_f32` | `rm_steam_thermal_coefficients_pt`, `rm_steam_thermal_coefficients_pt_f32` | p, t | tuple (alpha, kappa, mu) |
| `quality_ph`, `quality_ph_f32` | `rm_steam_quality_ph`, `rm_steam_quality_ph_f32` | p, h | float (vapor mass fraction) |
| `quality_ps`, `quality_ps_f32` | `rm_steam_quality_ps`, `rm_steam_quality_ps_f32` | p, s | float (vapor mass fraction) |
| `wet_properties_px`, `wet_properties_px_f32` | `rm_steam_wet_properties_px`, `rm_steam_wet_properties_px_f32` | p, x | tuple (v, u, h, s) |
| `surface_tension`, `surface_tension_f32` | `rm_steam_surface_tension`, `rm_steam_surface_tension_f32` | t | float (N/m) |
| `viscosity`, `viscosity_f32` | `rm_steam_viscosity`, `rm_steam_viscosity_f32` | rho, t | float (Pa s), industrial form |
| `State` | `rm_steam_state`, `rm_steam_state_f32` | — | frozen dataclass of ten Python floats |
| `SteamState` | `rm_steam_whole_state`, `rm_steam_whole_state_f32` | — | frozen dataclass, the record of `steam_state` |
| `Phase` | C phase code | — | IntEnum: LIQUID=1, VAPOR=2, SUPERCRITICAL=3 |
| `Region` | C region code | — | IntEnum: LIQUID=1, STEAM=2, DENSE_FLUID=3, HIGH_TEMPERATURE_STEAM=5 |
| `SteamError` | nonzero C status and `rm_steam_error_detail` | — | base exception with fields below |
| `InvalidInputError` | kind 1: invalid_input | — | SteamError and ValueError |
| `OutOfRangeError` | kind 2: out_of_range | — | SteamError and ValueError |
| `NoValueError` | kind 3: no_value | — | SteamError and ArithmeticError |
| `NullPointerError` | kind 4: null_pointer | — | SteamError |
| `PanicError` | kind 5: panic | — | SteamError |
| `UnknownError` | kind 6 or unrecognized kind | — | SteamError |
| `LibraryNotFoundError` | library loader | — | OSError subclass raised during import |
| `__version__` | `rm_steam_version` | — | str: native library version |

Units: p in MPa, t in K, rho in kg/m³, h and u in kJ/kg, s in kJ/(kg K), and x is
dimensionless. `State` fields are `p`, `t`, `rho`, `v` (m³/kg), `u`, `h`, `s`,
`cp` and `cv` (kJ/(kg K)), and `w` (m/s), in that order. Thermal coefficient tuples contain
expansion alpha (1/K), isothermal compressibility kappa (1/MPa), and Joule–Thomson mu (K/MPa).

`SteamError` fields are `status` (the full C code), `kind` (integer), `kind_name` (string),
`name` (core argument name), `reason` (text), and `position` (zero-based C argument position,
or None if unnamed). Optional detail fields `expected`, `found`, `index`, `expected_value`,
and `found_value` are None unless their C detail set bit is present. Present steam errors set
none of these bits. Catch `SteamError` for any native failure, or a subclass for a particular kind.

## Bulk call

`call_batch` and `call_array` make one call into the library for a whole column of rows and let go
of the interpreter lock. See the guide [bulk-data.md](guide/bulk-data.md). The keywords `summary=True`,
`limits=[...]`, `histogram=(low, high, bins)`, `groups=...` and `values=False` make the library record
statistics in the same call; they come back as a `Statistics` with named fields and `merge`.

## Threads

The C library has no state. Each Python call creates its own output and detail struct.
`ctypes.CDLL` releases the interpreter lock during a C call, so independent calls can execute
concurrently. `python/tests/test_threads.py` uses `ThreadPoolExecutor(max_workers=8)` to run
every native replay input four times, including errors and both precisions. It checks each
result against serial bits, and each error against its serial class, status and name, in under 20 s.

## Equal bits

The package delegates computation to the C library and retains its result bits. The core computes
in f64 for both precisions, then rounds outputs once for f32. Python widens C float outputs exactly
to Python floats. f32 inputs are rounded by ctypes before the call. Equal bits refer to matching
inputs, precision and native library build, not identical values between f32 and f64 calculations.

`python/tests/test_replay.py` reads R lines from `RICEMATH_STEAM_RESULTS`, generated by the native
Rust fixture runner. It compares all state fields, tuples, scalar values, status codes and error
names. The gate creates this file and runs pytest against the release library. To run locally:

```sh
mkdir -p target/python
cargo run --offline --locked -j 2 --quiet -p ricemath-steam-wasm --example fixture_results > target/python/fixture_results.tsv
RICEMATH_STEAM_RESULTS="$PWD/target/python/fixture_results.tsv" PYTHONPATH=python python3 -m pytest -q python/tests
```

## Measured inputs

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

Plain calls do not change. A measured value (an object with `nominal` and `std_dev`) may stand in for a number under the same function name. The result then has a `nominal` and a `std_dev` for each output. The variance is the sum of `g[i] * g[j] * u[i] * u[j] * r[i][j]`, with the identity as the default correlation matrix. Near an input limit, a corner or a jump the call gives the result with a `near_limit` warning. See the [package page](../python/README.md#measured-inputs).

## Example

Run `python/examples/example.py` with the setup above. It prints the same lines and numeric
formats as `capi/examples/example.c`, including the f32 result and a caught out-of-range error.
`python/tests/test_example.py` runs the example in a subprocess and compares its complete output
with this block and the [C example block](c-api.md#example). It also checks every `__all__` name
against the API table.

<!-- expected output of python/examples/example.py -->
```text
state_pt(3, 300): code 0 rho 997.852940098482 h 115.331273021438 s 0.392294792402624 w 1507.73920966903
region_of(3, 300): code 0 region 1
saturation_pressure(373.15): code 0 0.10141797792131 MPa
saturated_vapor(373.15): code 0 h 2675.57202922083 kJ/kg
viscosity(1000, 300): code 0 0.000853131452479611 Pa s
region1_f32(3, 300): code 0 h 115.331 kJ/kg
state_pt(50, 700): code 258 kind out_of_range argument 0 field p
```
