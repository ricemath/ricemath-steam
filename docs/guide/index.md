# Water and steam calculation guides

Find Rust functions for water and steam properties with IAPWS-IF97 and the IAPWS transport and surface correlations, using pressure (MPa), temperature (K) and density (kg/m³).

## What you can compute

These pages follow the task groups in the [README](../../README.md).

- [Compute water and steam states from pressure and temperature](water-steam-state-from-pressure-temperature.md): Get enthalpy, entropy, density, heat capacities and speed of sound with automatic region selection.
- [Compute saturation pressure, boiling temperature and saturated states](saturation-pressure-and-boiling-temperature.md): Follow the liquid–vapor saturation line and choose a saturated phase.
- [Compute dense water states from density and temperature](water-state-from-density-temperature.md): Evaluate the IF97 region 3 Helmholtz equation when density is known.
- [Find an IF97 region and the B23 boundary](if97-region-and-b23-boundary.md): Classify a pressure–temperature pair or locate the regions 2–3 boundary.
- [Compute water viscosity, thermal conductivity and surface tension](water-viscosity-conductivity-surface-tension.md): Use the industrial viscosity, background conductivity and water–vapor surface tension correlations.
- [Run one function on a whole column of data](bulk-data.md): Make one call for many rows in Rust, C and Python, with failed rows, chunks and threads.

## Numbers with an uncertainty

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Use a measured value with its standard deviation and get a result with a standard deviation. The plain calls do not change.

## Which function do I need?

| Question or search terms | Public function | Guide |
|---|---|---|
| What are water or steam enthalpy, entropy, density, specific volume, internal energy, heat capacities or speed of sound at a known pressure and temperature? | `state_pt` | [Pressure and temperature states](water-steam-state-from-pressure-temperature.md) |
| I already know the IF97 region: liquid water, steam / vapor, or high-temperature steam. | `region1`, `region2`, `region5` | [Direct region equations](water-steam-state-from-pressure-temperature.md) |
| What is the vapor pressure / saturation pressure at this temperature? | `saturation_pressure` | [Saturation pressure](saturation-pressure-and-boiling-temperature.md) |
| What is the boiling point / saturation temperature at this pressure? | `saturation_temperature` | [Boiling temperature](saturation-pressure-and-boiling-temperature.md) |
| What are the saturated liquid and saturated vapor / vapour properties? | `saturated_liquid`, `saturated_vapor` | [Choose a saturated phase](saturation-pressure-and-boiling-temperature.md) |
| I know dense water density and temperature; how do I get pressure and enthalpy? Why does `state_pt` reject region 3? | `region3` | [Density and temperature states](water-state-from-density-temperature.md) |
| Which IF97 region contains my state? Where is the dense-water / vapor B23 boundary? | `region_of`, `b23_pressure`, `b23_temperature` | [IF97 regions and B23](if97-region-and-b23-boundary.md) |
| What is water or steam dynamic viscosity / mu in Pa s? | `viscosity` | [IAPWS 2008 industrial viscosity](water-viscosity-conductivity-surface-tension.md) |
| What is background thermal conductivity / lambda in W/(m K), without critical enhancement? | `thermal_conductivity_background` | [IAPWS 2011 background conductivity](water-viscosity-conductivity-surface-tension.md) |
| What is water–vapor surface tension / sigma in N/m? | `surface_tension` | [IAPWS R1-76(2014) surface tension](water-viscosity-conductivity-surface-tension.md) |

For units, errors, float types and validation, see the [README function index](../../README.md#find-a-function-and-its-units) and [validation report](../validation-report.json).
Each task page gives input ranges, limitations and a runnable example in [the Rust tests](../../tests/doc_examples.rs).
