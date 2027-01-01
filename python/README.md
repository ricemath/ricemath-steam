# pyrmathsteam

**Languages:** [Rust](https://github.com/ricemath/ricemath-steam/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-steam/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-steam/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-steam/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-steam/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-steam/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-steam/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-steam/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-steam/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-steam/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-steam/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-steam/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-steam/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-steam/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-steam/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-steam/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-steam/blob/main/cobol/README.md)

`pyrmathsteam` calculates the properties of water and steam in Python.
It is for engineers and scientists.
It uses the IAPWS-IF97 standard and the IAPWS releases for viscosity, thermal conductivity and surface tension.
You do not need to know Rust to use it.

## Install

```sh
pip install pyrmathsteam
```

- The package needs Python 3.11 or later.
- It has no other Python package to install.
- It has wheels (ready-made packages) for Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).

Read the [install guide](https://github.com/ricemath/ricemath-steam/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-steam/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-steam/blob/main/docs/python-notes.md) for more detail.

Try it in a notebook: [Open the first-steps notebook in Colab](https://colab.research.google.com/github/ricemath/ricemath-steam/blob/main/notebooks/first_steps.ipynb).

Import the package like this:

```python
import pyrmathsteam as steam
```

## Quick start

This program asks for the state of liquid water at 3 MPa and 300 K. It also finds a boiling temperature.

```python
import pyrmathsteam as steam

water = steam.state_pt(3.0, 300.0)  # pressure in MPa, temperature in K
print(f"density: {water.rho:.3f} kg/m^3")
print(f"enthalpy: {water.h:.3f} kJ/kg")
print(f"region: {steam.region_of(3.0, 300.0).name}")
print(f"boiling temperature at 1 MPa: {steam.saturation_temperature(1.0):.3f} K")
```

It prints this:

```text
density: 997.853 kg/m^3
enthalpy: 115.331 kJ/kg
region: LIQUID
boiling temperature at 1 MPa: 453.036 K
```

This program gives a pressure that is too large. The library raises an error, and the program catches it.

```python
import pyrmathsteam as steam

try:
    steam.state_pt(200.0, 300.0)
except steam.OutOfRangeError as error:
    print(f"out of range: {error.name}")
    print(f"found: {error.found_value}")
```

It prints this:

```text
out of range: p
found: None
```

### Bulk call for a whole column

`call_batch(function, inputs, outputs, status)` runs a function on a whole column of rows with one
call into the library. It works on `array.array` and other buffers, and needs no other package.
`call_array(function, inputs)` takes lists, NumPy arrays and pandas columns; it needs the extra
`pip install "pyrmathsteam[numpy]"` and raises an `ImportError` that names the extra without it. A
bad row gives NaN and a status that is not 0. In one test a loop of plain calls took about 7000 ns
for each row and one bulk call about 100 ns for each row. See the guide
[bulk-data.md](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/bulk-data.md).

Bulk statistics: the keywords `summary=True`, `limits`, `histogram`, `groups`, `values=False` and `first_row` of `call_array` and `call_batch` give statistics of the results in the same call (see `call_batch_stats` in Rust). They describe the results of the formula, not how well the inputs are known; a failed row is counted and left out; a percentile from a histogram is a range between two bin edges.

## Functions

Each function also has an `_f32` form, for example `state_pt_f32`. It takes and gives single precision numbers. Its inputs, limits and errors are the same.
The units are: pressure in MPa, temperature in K, density in kg/m³, enthalpy and internal energy in kJ/kg, entropy in kJ/(kg K).

- **States from pressure and temperature:** [`state_pt`](#state_pt), [`region_of`](#region_of), [`region1`](#region1), [`region2`](#region2), [`region3`](#region3), [`region3_pt`](#region3_pt), [`region5`](#region5), [`thermal_coefficients_pt`](#thermal_coefficients_pt), [`region5_thermal_coefficients`](#region5_thermal_coefficients)
- **States from pressure and enthalpy or entropy:** [`state_ph`](#state_ph), [`state_ps`](#state_ps), [`region5_ph`](#region5_ph), [`region5_ps`](#region5_ps), [`quality_ph`](#quality_ph), [`quality_ps`](#quality_ps), [`wet_properties_px`](#wet_properties_px)
- **Saturation line and region boundary:** [`saturation_pressure`](#saturation_pressure), [`saturation_temperature`](#saturation_temperature), [`saturation_pressure_slope`](#saturation_pressure_slope), [`saturation_temperature_slope`](#saturation_temperature_slope), [`vaporization_enthalpy`](#vaporization_enthalpy), [`saturated_liquid`](#saturated_liquid), [`saturated_vapor`](#saturated_vapor), [`saturated_liquid_region3`](#saturated_liquid_region3), [`saturated_vapor_region3`](#saturated_vapor_region3), [`b23_pressure`](#b23_pressure), [`b23_temperature`](#b23_temperature)
- **Viscosity, heat conduction and surface tension:** [`viscosity`](#viscosity), [`thermal_conductivity_background`](#thermal_conductivity_background), [`surface_tension`](#surface_tension)

### `state_pt`

- **In plain words:** Tells you the state of water when you know only pressure and temperature. You do not need to know the zone first.
- **Call:** `steam.state_pt(p: float, t: float) -> State`. The single precision form is `steam.state_pt_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 |
  | `t` | `float` | K | temperature | from 273.15 to 2273.15 (p at most 50 when t is above 1073.15) |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `OutOfRangeError`: the point is in region 3, which needs the density. Call `region3` or `region3_pt`.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_pt(3.0, 300.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 997.8529 kg/m^3
h = 115.3313 kJ/kg
s = 0.3923 kJ/(kg K)
```

- **Method:** Finds the zone with `region_of`, then calls the function of that zone.

A `State` is a frozen dataclass. It has these fields (all floats):

| Field | Meaning | Unit |
|---|---|---|
| `p` | pressure | MPa |
| `t` | temperature | K |
| `rho` | density | kg/m³ |
| `v` | specific volume | m³/kg |
| `u` | internal energy | kJ/kg |
| `h` | enthalpy | kJ/kg |
| `s` | entropy | kJ/(kg K) |
| `cp` | heat capacity at constant pressure | kJ/(kg K) |
| `cv` | heat capacity at constant volume | kJ/(kg K) |
| `w` | speed of sound | m/s |

### `region_of`

- **In plain words:** Tells you which IF97 zone holds a point, when you know its pressure and temperature. You need it to pick the right equation.
- **Call:** `steam.region_of(p: float, t: float) -> Region`. The single precision form is `steam.region_of_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 |
  | `t` | `float` | K | temperature | from 273.15 to 2273.15 |

- **Result:** A `Region`. It is an `IntEnum` with these members: `LIQUID` (1), `STEAM` (2), `DENSE_FLUID` (3) and `HIGH_TEMPERATURE_STEAM` (5).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
- **Example:**

```python
import pyrmathsteam as steam

r = steam.region_of(3.0, 300.0)
print(f"{r.name} ({int(r)})")
```

```text
LIQUID (1)
```

- **Method:** Compares the point with the saturation line, the B23 boundary and the temperature limits.

### `region1`

- **In plain words:** Tells you the full state of liquid water, when you know its pressure and temperature. You need it when you know that the water is liquid.
- **Call:** `steam.region1(p: float, t: float) -> State`. The single precision form is `steam.region1_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 |
  | `t` | `float` | K | temperature | from 273.15 to 623.15 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.region1(3.0, 300.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 997.8529 kg/m^3
h = 115.3313 kJ/kg
s = 0.3923 kJ/(kg K)
```

- **Method:** Evaluates the IF97 region 1 equation and its derivatives. The function does not check that the water is liquid.

### `region2`

- **In plain words:** Tells you the full state of steam, when you know its pressure and temperature. You need it when you know that the water is steam.
- **Call:** `steam.region2(p: float, t: float) -> State`. The single precision form is `steam.region2_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 |
  | `t` | `float` | K | temperature | from 273.15 to 1073.15 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.region2(1.0, 600.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 3.6872 kg/m^3
h = 3108.9768 kJ/kg
s = 7.2224 kJ/(kg K)
```

- **Method:** Evaluates the IF97 region 2 equation and its derivatives. The function does not check that the water is steam.

### `region3`

- **In plain words:** Tells you the full state of dense water near the critical point, when you know its density and temperature. You need density here, because pressure alone does not give one answer in this zone.
- **Call:** `steam.region3(rho: float, t: float) -> State`. The single precision form is `steam.region3_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `float` | kg/m³ | density | more than 0 |
  | `t` | `float` | K | temperature | from 623.15 to 863.15 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt). Its `p` is the pressure that the equation gives.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.region3(500.0, 650.0)
print(f"p = {s.p:.4f} MPa")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
p = 25.5837 MPa
h = 1863.4302 kJ/kg
s = 4.0543 kJ/(kg K)
```

- **Method:** Evaluates the IF97 region 3 equation and its derivatives.

### `region3_pt`

- **In plain words:** Tells you the state of dense water above the critical temperature, when you know its pressure and temperature. You need it because `region3` asks for the density.
- **Call:** `steam.region3_pt(p: float, t: float) -> State`. The single precision form is `steam.region3_pt_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 |
  | `t` | `float` | K | temperature | from 647.096 to 863.15; p must be at least `b23_pressure(t)` |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.region3_pt(30.0, 650.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 549.5806 kg/m^3
h = 1808.4778 kJ/kg
s = 3.9569 kJ/(kg K)
```

- **Method:** Finds the density that gives the pressure, by a search on the region 3 equation, then evaluates the state.

### `region5`

- **In plain words:** Tells you the full state of very hot steam, when you know its pressure and temperature. You need it for gas above 1073.15 K.
- **Call:** `steam.region5(p: float, t: float) -> State`. The single precision form is `steam.region5_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 50 |
  | `t` | `float` | K | temperature | from 1073.15 to 2273.15 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.region5(0.5, 1500.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 0.7223 kg/m^3
h = 5219.7686 kJ/kg
s = 9.6541 kJ/(kg K)
```

- **Method:** Evaluates the IF97 region 5 equation and its derivatives.

### `thermal_coefficients_pt`

- **In plain words:** Tells you how water reacts to a change of temperature or pressure, when you know its pressure and temperature. You need it to see how much the water expands when it heats.
- **Call:** `steam.thermal_coefficients_pt(p: float, t: float) -> tuple[float, float, float]`. The single precision form is `steam.thermal_coefficients_pt_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 |
  | `t` | `float` | K | temperature | from 273.15 to 1073.15; regions 1 and 2 only |

- **Result:** A tuple of three floats: the expansion coefficient `alpha` (1/K), the compressibility `kappa` (1/MPa) and the Joule–Thomson coefficient `mu` (K/MPa).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

alpha, kappa, mu = steam.thermal_coefficients_pt(3.0, 300.0)
print(f"alpha = {alpha:.6g} 1/K")
print(f"kappa = {kappa:.6g} 1/MPa")
print(f"mu = {mu:.6g} K/MPa")
```

```text
alpha = 0.000277355 1/K
kappa = 0.000446382 1/MPa
mu = -0.220169 K/MPa
```

- **Method:** Calculates the three values from the derivatives of the Gibbs equation of the zone.

### `region5_thermal_coefficients`

- **In plain words:** Tells you how very hot steam reacts to a change of temperature or pressure, when you know its pressure and temperature.
- **Call:** `steam.region5_thermal_coefficients(p: float, t: float) -> tuple[float, float, float]`. The single precision form is `steam.region5_thermal_coefficients_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 50 |
  | `t` | `float` | K | temperature | from 1073.15 to 2273.15 |

- **Result:** A tuple of three floats: `alpha` (1/K), `kappa` (1/MPa) and `mu` (K/MPa).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

alpha, kappa, mu = steam.region5_thermal_coefficients(0.5, 1500.0)
print(f"alpha = {alpha:.6g} 1/K")
print(f"kappa = {kappa:.6g} 1/MPa")
print(f"mu = {mu:.6g} K/MPa")
```

```text
alpha = 0.000667539 1/K
kappa = 2.00004 1/MPa
mu = 0.692515 K/MPa
```

- **Method:** Calculates the three values from the derivatives of the region 5 Gibbs equation.

### `state_ph`

- **In plain words:** Tells you the state of liquid water or steam, when you know its pressure and its enthalpy (heat content). You need it when you know the energy of the water, not its temperature.
- **Call:** `steam.state_ph(p: float, h: float) -> State`. The single precision form is `steam.state_ph_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 |
  | `h` | `float` | kJ/kg | enthalpy | finite; the point must be in region 1 or 2, not wet and not region 3 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_ph(3.0, 500.0)
print(f"t = {s.t:.4f} K")
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
t = 391.7920 K
rho = 945.5890 kg/m^3
s = 1.5106 kJ/(kg K)
```

- **Method:** Searches the temperature by bisection on the forward IF97 equations, then returns the state.

### `state_ps`

- **In plain words:** Tells you the state of liquid water or steam, when you know its pressure and its entropy. You need it for turbine and pump work, where entropy stays constant.
- **Call:** `steam.state_ps(p: float, s: float) -> State`. The single precision form is `steam.state_ps_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 |
  | `s` | `float` | kJ/(kg K) | entropy | finite; the point must be in region 1 or 2, not wet and not region 3 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_ps(3.0, 1.0)
print(f"t = {s.t:.4f} K")
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
```

```text
t = 347.0087 K
rho = 976.8138 kg/m^3
h = 311.5866 kJ/kg
```

- **Method:** Searches the temperature by bisection on the forward IF97 equations, then returns the state.

### `region5_ph`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and enthalpy.
- **Call:** `steam.region5_ph(p: float, h: float) -> State`. The single precision form is `steam.region5_ph_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 50 |
  | `h` | `float` | kJ/kg | enthalpy | finite; between the values at 1073.15 K and 2273.15 K |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.region5_ph(0.5, 5000.0)
print(f"t = {s.t:.4f} K")
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
t = 1415.2159 K
rho = 0.7656 kg/m^3
s = 9.5033 kJ/(kg K)
```

- **Method:** Searches the temperature by bisection on the region 5 equation.

### `region5_ps`

- **In plain words:** Tells you the state of very hot steam, when you know its pressure and entropy.
- **Call:** `steam.region5_ps(p: float, s: float) -> State`. The single precision form is `steam.region5_ps_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 50 |
  | `s` | `float` | kJ/(kg K) | entropy | finite; between the values at 1073.15 K and 2273.15 K |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.region5_ps(0.5, 9.0)
print(f"t = {s.t:.4f} K")
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
```

```text
t = 1155.6855 K
rho = 0.9380 kg/m^3
h = 4354.5325 kJ/kg
```

- **Method:** Searches the temperature by bisection on the region 5 equation.

### `quality_ph`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and enthalpy. The answer is a fraction from 0 (all liquid) to 1 (all vapor).
- **Call:** `steam.quality_ph(p: float, h: float) -> float`. The single precision form is `steam.quality_ph_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | from 0.000611212 to 22.064 |
  | `h` | `float` | kJ/kg | enthalpy | finite; between the saturated liquid and vapor values at `p` |

- **Result:** A float with no unit: the vapor mass fraction.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.quality_ph(1.0, 1500.0)
print(f"x = {v:.6g} (fraction)")
```

```text
x = 0.366017 (fraction)
```

- **Method:** Compares the enthalpy with the saturated liquid and vapor enthalpy at the pressure.

### `quality_ps`

- **In plain words:** Tells you how much of wet steam is vapor, when you know its pressure and entropy. The answer is a fraction from 0 (all liquid) to 1 (all vapor).
- **Call:** `steam.quality_ps(p: float, s: float) -> float`. The single precision form is `steam.quality_ps_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | from 0.000611212 to 22.064 |
  | `s` | `float` | kJ/(kg K) | entropy | finite; between the saturated liquid and vapor values at `p` |

- **Result:** A float with no unit: the vapor mass fraction.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.quality_ps(1.0, 4.0)
print(f"x = {v:.6g} (fraction)")
```

```text
x = 0.418655 (fraction)
```

- **Method:** Compares the entropy with the saturated liquid and vapor entropy at the pressure.

### `wet_properties_px`

- **In plain words:** Tells you the volume, energy, enthalpy and entropy of wet steam, when you know its pressure and vapor fraction.
- **Call:** `steam.wet_properties_px(p: float, x: float) -> tuple[float, float, float, float]`. The single precision form is `steam.wet_properties_px_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | from 0.000611212 to 16.529 (saturation up to 623.15 K) |
  | `x` | `float` | (none) | vapor mass fraction | from 0 to 1 |

- **Result:** A tuple of four floats: `v` (m³/kg), `u` (kJ/kg), `h` (kJ/kg) and `s` (kJ/(kg K)).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v, u, h, s = steam.wet_properties_px(1.0, 0.5)
print(f"v = {v:.6g} m^3/kg")
print(f"u = {u:.6g} kJ/kg")
print(f"h = {h:.6g} kJ/kg")
print(f"s = {s:.6g} kJ/(kg K)")
```

```text
v = 0.0977381 m^3/kg
u = 1672.16 kJ/kg
h = 1769.9 kJ/kg
s = 4.36171 kJ/(kg K)
```

- **Method:** Mixes the region 1 and region 2 states at the saturation temperature, in the ratio of the vapor fraction.

### `saturation_pressure`

- **In plain words:** Tells you at which pressure water boils, when you know the temperature. You need it to know if water at a given temperature is liquid or steam.
- **Call:** `steam.saturation_pressure(t: float) -> float`. The single precision form is `steam.saturation_pressure_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 273.15 to 647.096 |

- **Result:** A float: the saturation pressure in MPa.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.saturation_pressure(453.0)
print(f"p = {v:.6g} MPa")
```

```text
p = 0.99918 MPa
```

- **Method:** Evaluates the IF97 saturation equation.

### `saturation_temperature`

- **In plain words:** Tells you at which temperature water boils, when you know the pressure. You need it to set a boiler or to find the steam temperature.
- **Call:** `steam.saturation_temperature(p: float) -> float`. The single precision form is `steam.saturation_temperature_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | from 0.000611212 to 22.064 |

- **Result:** A float: the saturation temperature in K.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.saturation_temperature(1.0)
print(f"t = {v:.6g} K")
```

```text
t = 453.036 K
```

- **Method:** Solves the IF97 saturation equation for the temperature.

### `saturation_pressure_slope`

- **In plain words:** Tells you how fast the boiling pressure grows with temperature, when you know the temperature.
- **Call:** `steam.saturation_pressure_slope(t: float) -> float`. The single precision form is `steam.saturation_pressure_slope_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 273.15 to 647.096 |

- **Result:** A float: the slope in MPa/K.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.saturation_pressure_slope(453.0)
print(f"dp/dt = {v:.6g} MPa/K")
```

```text
dp/dt = 0.0229972 MPa/K
```

- **Method:** Takes the implicit derivative of the IF97 saturation equation.

### `saturation_temperature_slope`

- **In plain words:** Tells you how fast the boiling temperature grows with pressure, when you know the pressure.
- **Call:** `steam.saturation_temperature_slope(p: float) -> float`. The single precision form is `steam.saturation_temperature_slope_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | from 0.000611212 to 22.064 |

- **Result:** A float: the slope in K/MPa.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.saturation_temperature_slope(1.0)
print(f"dt/dp = {v:.6g} K/MPa")
```

```text
dt/dp = 43.4554 K/MPa
```

- **Method:** Takes the implicit derivative of the IF97 saturation equation.

### `vaporization_enthalpy`

- **In plain words:** Tells you how much heat turns one kilogram of boiling water into steam, when you know the temperature.
- **Call:** `steam.vaporization_enthalpy(t: float) -> float`. The single precision form is `steam.vaporization_enthalpy_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 273.15 to 623.15 |

- **Result:** A float: the enthalpy of vaporization in kJ/kg.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.vaporization_enthalpy(453.0)
print(f"h_fg = {v:.6g} kJ/kg")
```

```text
h_fg = 2014.56 kJ/kg
```

- **Method:** Subtracts the enthalpy of the saturated liquid from that of the saturated vapor.

### `saturated_liquid`

- **In plain words:** Tells you the state of liquid water at its boiling point, when you know the temperature. You need it for the liquid side of a boiling or condensing process.
- **Call:** `steam.saturated_liquid(t: float) -> State`. The single precision form is `steam.saturated_liquid_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 273.15 to 623.15 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.saturated_liquid(453.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 887.1655 kg/m^3
h = 762.5255 kJ/kg
s = 2.1381 kJ/(kg K)
```

- **Method:** Finds the saturation pressure, then evaluates the liquid equation at that point.

### `saturated_vapor`

- **In plain words:** Tells you the state of steam at its boiling point, when you know the temperature. You need it for the steam side of a boiling or condensing process.
- **Call:** `steam.saturated_vapor(t: float) -> State`. The single precision form is `steam.saturated_vapor_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 273.15 to 623.15 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.saturated_vapor(453.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 5.1414 kg/m^3
h = 2777.0884 kJ/kg
s = 6.5853 kJ/(kg K)
```

- **Method:** Finds the saturation pressure, then evaluates the steam equation at that point.

### `saturated_liquid_region3`

- **In plain words:** Tells you the state of liquid water at its boiling point near the critical point, when you know the temperature. Use it above 623.15 K.
- **Call:** `steam.saturated_liquid_region3(t: float) -> State`. The single precision form is `steam.saturated_liquid_region3_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 623.15 to 647.0 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.saturated_liquid_region3(630.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 544.3284 kg/m^3
h = 1730.6910 kJ/kg
s = 3.8697 kJ/(kg K)
```

- **Method:** Finds the density of the liquid root of the region 3 equation at the saturation pressure.

### `saturated_vapor_region3`

- **In plain words:** Tells you the state of steam at its boiling point near the critical point, when you know the temperature. Use it above 623.15 K.
- **Call:** `steam.saturated_vapor_region3(t: float) -> State`. The single precision form is `steam.saturated_vapor_region3_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 623.15 to 647.0 |

- **Result:** A `State`. Its fields are listed in the section of [`state_pt`](#state_pt).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.saturated_vapor_region3(630.0)
print(f"rho = {s.rho:.4f} kg/m^3")
print(f"h = {s.h:.4f} kJ/kg")
print(f"s = {s.s:.4f} kJ/(kg K)")
```

```text
rho = 132.8945 kg/m^3
h = 2510.7816 kJ/kg
s = 5.1079 kJ/(kg K)
```

- **Method:** Finds the density of the vapor root of the region 3 equation at the saturation pressure.

### `b23_pressure`

- **In plain words:** Tells you the pressure on the line between steam and dense water, when you know the temperature. You need it to see which side of the line a point is on.
- **Call:** `steam.b23_pressure(t: float) -> float`. The single precision form is `steam.b23_pressure_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 623.15 to 863.15 |

- **Result:** A float: the pressure in MPa.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.b23_pressure(700.0)
print(f"p = {v:.6g} MPa")
```

```text
p = 30.4772 MPa
```

- **Method:** Evaluates the IF97 B23 equation.

### `b23_temperature`

- **In plain words:** Tells you the temperature on the line between steam and dense water, when you know the pressure. You need it to see which side of the line a point is on.
- **Call:** `steam.b23_temperature(p: float) -> float`. The single precision form is `steam.b23_temperature_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | from 16.5291643 to 100 |

- **Result:** A float: the temperature in K.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.b23_temperature(30.0)
print(f"t = {v:.6g} K")
```

```text
t = 698.15 K
```

- **Method:** Evaluates the inverse of the IF97 B23 equation.

### `viscosity`

- **In plain words:** Tells you how thick the water or steam is, when you know its density and temperature. You need it to calculate how fast water flows in a pipe.
- **Call:** `steam.viscosity(rho: float, t: float) -> float`. The single precision form is `steam.viscosity_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `float` | kg/m³ | density | 0 or more |
  | `t` | `float` | K | temperature | from 273.15 to 1173.15 |

- **Result:** A float: the dynamic viscosity in Pa s.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.viscosity(998.0, 300.0)
print(f"mu = {v:.6g} Pa s")
```

```text
mu = 0.000853466 Pa s
```

- **Method:** Evaluates the IAPWS 2008 viscosity equation (industrial form).

### `thermal_conductivity_background`

- **In plain words:** Tells you how well water or steam carries heat, when you know its density and temperature. You need it to size a heat exchanger. The value leaves out the extra effect near the critical point.
- **Call:** `steam.thermal_conductivity_background(rho: float, t: float) -> float`. The single precision form is `steam.thermal_conductivity_background_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rho` | `float` | kg/m³ | density | 0 or more |
  | `t` | `float` | K | temperature | from 273.15 to 1173.15 |

- **Result:** A float: the thermal conductivity in W/(m K), without the critical enhancement.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
  - `NoValueError` (an `ArithmeticError`): the result is not a finite number. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.thermal_conductivity_background(998.0, 300.0)
print(f"k = {v:.6g} W/(m K)")
```

```text
k = 0.6113 W/(m K)
```

- **Method:** Evaluates the IAPWS conductivity equation without the critical enhancement.

### `surface_tension`

- **In plain words:** Tells you how strongly the surface of liquid water pulls, when you know the temperature. You need it for drops, bubbles and sprays.
- **Call:** `steam.surface_tension(t: float) -> float`. The single precision form is `steam.surface_tension_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | from 273.15 to 647.096 |

- **Result:** A float: the surface tension in N/m.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. Pass a finite number above 0.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits. Pass a value inside the limits of the table.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.surface_tension(373.15)
print(f"sigma = {v:.6g} N/m")
```

```text
sigma = 0.0589119 N/m
```

- **Method:** Evaluates the IAPWS surface tension equation.

### `thermal_conductivity_rho_t`

- **In plain words:** The same value as `thermal_conductivity`, when you know density and temperature in the region near the critical point (region 3).
- **Call:** `steam.thermal_conductivity_rho_t(rho: float, t: float)`. The single precision form is `steam.thermal_conductivity_rho_t_f32`.
- **Inputs:** rho: kg/m^3, density, 0 or more; t: K, temperature, 623.15 to 863.15.
- **Result:** the thermal conductivity in W/(m K).
- **Errors:** `InvalidInputError` for NaN, infinite or negative input; `OutOfRangeError` for input outside its limits.
- **Method:** Evaluates the IAPWS R15-11 industrial equation with the critical enhancement.
- **Example:** `print(f"{steam.thermal_conductivity_rho_t(500.0, 700.0):.9f}")` prints `0.390463789` (the field `rho` for a state).

### `region2_metastable`

- **In plain words:** Gives the state of metastable steam (steam that is cooler than its saturation temperature).
- **Call:** `steam.region2_metastable(p: float, t: float)`. The single precision form is `steam.region2_metastable_f32`.
- **Inputs:** p: MPa, pressure; t: K, temperature, inside the metastable region.
- **Result:** a state with p, t, rho, v, u, h, s, cp, cv and w.
- **Errors:** `InvalidInputError` for NaN, infinite or negative input; `OutOfRangeError` for input outside its limits.
- **Method:** IAPWS R7-97(2012), section 6.2, equations (18), (19). The 5% boundary uses equilibrium enthalpy at the given pressure. Use `state_pt` for equilibrium states. Other language bindings are separate work.
- **Example:** `print(f"{steam.region2_metastable(1.0, 450.0).rho:.9f}")` prints `5.194358883` (the field `rho` for a state).

### `dielectric_constant`

- **In plain words:** Tells you how strongly water responds to a static electric field, compared with a vacuum.
- **Call:** `steam.dielectric_constant(t: float, rho: float)`. The single precision form is `steam.dielectric_constant_f32`.
- **Inputs:** t: K, temperature, 238 to 873; rho: kg/m^3, density, 0 to 1300.
- **Result:** the dielectric constant (no unit).
- **Errors:** `InvalidInputError` for NaN, infinite or negative input; `OutOfRangeError` for input outside its limits.
- **Method:** Evaluates the IAPWS R8-97 correlation factor and dielectric equation. Both `f32` and `f64` inputs are evaluated in `f64` and rounded once to the input type. It supports `no_std` and allocates nothing.
- **Example:** `print(f"{steam.dielectric_constant(300.0, 997.0):.9f}")` prints `77.784061626` (the field `rho` for a state).

### `refractive_index`

- **In plain words:** Tells you how much light slows down in water or steam, compared with a vacuum.
- **Call:** `steam.refractive_index(t: float, rho: float, wavelength: float)`. The single precision form is `steam.refractive_index_f32`.
- **Inputs:** t: K, 261.15 to 773.15; rho: kg/m^3, 0 to 1060; wavelength: um, 0.2 to 1.1.
- **Result:** the refractive index (no unit).
- **Errors:** `InvalidInputError` for NaN, infinite or negative input; `OutOfRangeError` for input outside its limits.
- **Method:** Evaluates the IAPWS R9-97 Lorentz-Lorenz equation. Both `f32` and `f64` inputs are evaluated in `f64` and rounded once to the input type. It supports `no_std` and allocates nothing.
- **Example:** `print(f"{steam.refractive_index(293.15, 998.0, 0.589):.9f}")` prints `1.333290917` (the field `rho` for a state).

### `state_px`

- **In plain words:** Gives the state of wet steam with a known pressure and quality.
- **Call:** `steam.state_px(p: float, x: float) -> State`. The single precision form is `steam.state_px_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | 0.000611212 to 22.064 |
  | `x` | `float` | none | vapor fraction | 0 to 1 |

- **Result:** A `State`.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_px(1.0, 0.5)
print(f"t = {s.t:.6g} K")
```

```text
t = 453.036 K
```

- **Method:** Gets the saturation temperature at p, then mixes the saturated liquid and vapor.

### `state_tx`

- **In plain words:** Gives the state of wet steam with a known temperature and quality.
- **Call:** `steam.state_tx(t: float, x: float) -> State`. The single precision form is `steam.state_tx_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | 273.15 to 647.096 |
  | `x` | `float` | none | vapor fraction | 0 to 1 |

- **Result:** A `State`.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_tx(400.0, 0.5)
print(f"p = {s.p:.6g} MPa")
```

```text
p = 0.245753 MPa
```

- **Method:** Gets the saturation pressure at t, then mixes the saturated liquid and vapor.

### `state_tv`

- **In plain words:** Gives the state from temperature and specific volume.
- **Call:** `steam.state_tv(t: float, v: float) -> State`. The single precision form is `steam.state_tv_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | valid for the regions of the crate |
  | `v` | `float` | m^3/kg | specific volume | positive |

- **Result:** A `State`.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_tv(500.0, 0.3)
print(f"p = {s.p:.6g} MPa")
```

```text
p = 0.744541 MPa
```

- **Method:** Solves for the pressure by iteration on the forward equations.

### `state_trho`

- **In plain words:** Gives the state from temperature and density.
- **Call:** `steam.state_trho(t: float, rho: float) -> State`. The single precision form is `steam.state_trho_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | valid for the regions of the crate |
  | `rho` | `float` | kg/m^3 | density | positive |

- **Result:** A `State`.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_trho(700.0, 50.0)
print(f"p = {s.p:.6g} MPa")
```

```text
p = 13.3558 MPa
```

- **Method:** Same as `state_tv` with v = 1 / rho.

### `state_pv`

- **In plain words:** Gives the state from pressure and specific volume.
- **Call:** `steam.state_pv(p: float, v: float) -> State`. The single precision form is `steam.state_pv_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | positive |
  | `v` | `float` | m^3/kg | specific volume | positive |

- **Result:** A `State`.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_pv(1.0, 0.5)
print(f"t = {s.t:.6g} K")
```

```text
t = 1085.23 K
```

- **Method:** Solves for the temperature by iteration on the forward equations.

### `state_hs`

- **In plain words:** Gives the state from enthalpy and entropy.
- **Call:** `steam.state_hs(h: float, s: float) -> State`. The single precision form is `steam.state_hs_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `h` | `float` | kJ/kg | enthalpy | inside the supported regions |
  | `s` | `float` | kJ/(kg K) | entropy | inside the supported regions |

- **Result:** A `State`.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_hs(3000.0, 7.0)
print(f"p = {s.p:.6g} MPa")
```

```text
p = 1.07547 MPa
```

- **Method:** Solves for pressure by iteration on the forward equations.

### `state_ts`

- **In plain words:** Gives the state from temperature and entropy. When two pressures have the same entropy, the call raises `OutOfRangeError` with the reason `ambiguous`, and the two pressures are in `expected_value` and `found_value` of the error.
- **Call:** `steam.state_ts(t: float, s: float) -> State`. The single precision form is `steam.state_ts_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | valid for the regions of the crate |
  | `s` | `float` | kJ/(kg K) | entropy | inside the supported regions |

- **Result:** A `State`.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.state_ts(500.0, 7.0)
print(f"p = {s.p:.6g} MPa")
```

```text
p = 0.713891 MPa
```

- **Method:** Solves for the pressure by iteration; `pressures_ts` gives all roots.

### `pressures_ts`

- **In plain words:** Gives the one or two pressures (MPa) at temperature and entropy.
- **Call:** `steam.pressures_ts(t: float, s: float) -> tuple[float, ...]`. The single precision form is `steam.pressures_ts_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | valid for the regions of the crate |
  | `s` | `float` | kJ/(kg K) | entropy | inside the supported regions |

- **Result:** A tuple of one or two floats (MPa).
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.pressures_ts(275.0, steam.region1(2.0, 275.0).s)
print(f"p1 = {v[0]:.6g} MPa")
```

```text
p1 = 2 MPa
```

- **Method:** Scans for sign changes of the entropy and refines each root.

### `ionization_pkw`

- **In plain words:** Gives pKw, the ionization constant of water (IAPWS R11-24).
- **Call:** `steam.ionization_pkw(t: float, rho: float) -> float`. The single precision form is `steam.ionization_pkw_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | 273.15 to 1273.15 |
  | `rho` | `float` | kg/m^3 | density | 0 to 1690 |

- **Result:** A float.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.ionization_pkw(300.0, 1000.0)
print(f"pKw = {v:.6f}")
```

```text
pKw = 13.906672
```

- **Method:** Evaluates Equations 2 to 4 of the release.

### `ionization_pkw_pt`

- **In plain words:** Gives pKw from pressure and temperature.
- **Call:** `steam.ionization_pkw_pt(p: float, t: float) -> float`. The single precision form is `steam.ionization_pkw_pt_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | above 0 to 1000 |
  | `t` | `float` | K | temperature | 273.15 to 1273.15 |

- **Result:** A float.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.ionization_pkw_pt(0.1, 298.15)
print(f"pKw = {v:.6f}")
```

```text
pKw = 13.994352
```

- **Method:** Gets the density with `state_pt`, then `ionization_pkw`.

### `ionization_pkw_saturated_liquid`

- **In plain words:** Gives pKw of saturated liquid water.
- **Call:** `steam.ionization_pkw_saturated_liquid(t: float) -> float`. The single precision form is `steam.ionization_pkw_saturated_liquid_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t` | `float` | K | temperature | 273.15 to 647.096 |

- **Result:** A float.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.ionization_pkw_saturated_liquid(298.15)
print(f"pKw = {v:.6f}")
```

```text
pKw = 13.994693
```

- **Method:** Gets the saturated liquid density, then `ionization_pkw`.

### `neutral_ph`

- **In plain words:** Gives the pH of neutral water, pKw / 2.
- **Call:** `steam.neutral_ph(p: float, t: float) -> float`. The single precision form is `steam.neutral_ph_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | as `ionization_pkw_pt` |
  | `t` | `float` | K | temperature | as `ionization_pkw_pt` |

- **Result:** A float.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.neutral_ph(0.1, 298.15)
print(f"pH = {v:.6f}")
```

```text
pH = 6.997176
```

- **Method:** Half of `ionization_pkw_pt`.

### `steam_state`

- **In plain words:** Gives all properties of water or steam at a pressure and a temperature, with the phase, in one record. You do not need to join small functions.
- **Call:** `steam.steam_state(p: float, t: float) -> SteamState`; keyword arguments `p=` and `t=` work. The single precision form is `steam.steam_state_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | MPa | pressure | more than 0 and at most 100 (at most 50 when `t` is above 1073.15) |
  | `t` | `float` | K | temperature | from 273.15 to 1173.15 |

  The inputs are plain numbers. A caller with measured inputs uses `state_pt_u`, `saturation_temperature_u` and the other `_u` functions.

- **Result:** A frozen `SteamState` with `phase` (`Phase.LIQUID`, `Phase.VAPOR` or `Phase.SUPERCRITICAL`), `region` (`Region`), `state` (`State`), `saturation_temperature` (K), `saturation_pressure` (MPa), `difference_to_saturation` (K; above 0 is superheat), `viscosity` (Pa s) and `thermal_conductivity` (W/(m K)). A field that has no value at the point is `None`.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN, infinite or not more than 0. The `name` field names the argument. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or the point is in region 3 below 647.096 K (it needs the density). Change the input.
- **Example:**

```python
import pyrmathsteam as steam

s = steam.steam_state(p=1.0, t=300.0)
print(s.phase.name, s.region.name, f"{s.state.rho:.6f}", f"{s.saturation_temperature:.6f}")
```

```text
LIQUID LIQUID 996.960320 453.035632
```

- **Method:** Calls the C function `rm_steam_steam_state`: the region, then the state function of the region, then the saturation, viscosity and conductivity functions.

### `property_code`

- **In plain words:** Gives any property from any supported pair of inputs, by integer code (0 temperature, 1 pressure, 2 enthalpy, 3 entropy, 4 volume, 5 density, 6 internal energy, 7 cp, 8 cv, 9 speed of sound, 10 quality, 11 viscosity, 12 thermal conductivity, 13 surface tension, 14 Prandtl).
- **Call:** `steam.property_code(output: int, input1: int, value1: float, input2: int, value2: float) -> float`. The single precision form is `steam.property_code_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `output` | `int` | code | property wanted | 0 to 14 |
  | `input1` | `int` | code | first input property | 0 to 14 |
  | `value1` | `float` | unit of the property | first input value | as the function |
  | `input2` | `int` | code | second input property | 0 to 14 |
  | `value2` | `float` | unit of the property | second input value | as the function |

- **Result:** A float.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.property_code(5, 1, 10.0, 0, 700.0)
print(f"rho = {v:.6f} kg/m^3")
```

```text
rho = 35.350700 kg/m^3
```

- **Method:** Picks the pair function and reads the field.

### `property_text`

- **In plain words:** Gives the same call as `property`, with the names as text (case free; `T`, `P`, `H`, `S`, `D`, `U`, `Q`, `C`, `O`, `A`, `V`, `L`, `I` or the full names).
- **Call:** `steam.property_text(output: str, input1: str, value1: float, input2: str, value2: float) -> float`. The single precision form is `steam.property_text_f32`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `output` | `str` | text | property name | for example `D`, `density` |
  | `input1` | `str` | text | first input name | for example `P` |
  | `value1` | `float` | unit of the property | first input value | as the function |
  | `input2` | `str` | text | second input name | for example `T` |
  | `value2` | `float` | unit of the property | second input value | as the function |

- **Result:** A float.
- **Errors:**
  - `InvalidInputError` (a `ValueError`): an input is NaN or not valid for the function. Pass a finite number.
  - `OutOfRangeError` (a `ValueError`): an input is outside its limits, or two states have the value (the reason says `ambiguous`). Change the input.
  - `NoValueError` (an `ArithmeticError`): the numeric method gives no value. Move the input away from the edge of its range.
- **Example:**

```python
import pyrmathsteam as steam

v = steam.property_text("D", "P", 10.0, "T", 700.0)
print(f"rho = {v:.6f} kg/m^3")
```

```text
rho = 35.350700 kg/m^3
```

- **Method:** Same as `property`; an unknown name raises `InvalidInputError`.

## Measured inputs

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-steam/blob/main/docs/guide/numbers-with-an-uncertainty.md) says when to use this, what `std_dev` means and how a warning looks.

Plain calls do not change. A call with plain numbers has the same type and the same result bits as before, and the package does not load any uncertainty code for it.

You can also pass a measured value in place of a number, under the same function name. A measured value is any object with the attributes `nominal` and `std_dev`. The call then gives a result that has a `nominal` and a `std_dev` for each output. No extra package is needed.

```python
import pyrmathsteam as steam


class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal = nominal
        self.std_dev = std_dev


plain = steam.state_pt(3.0, 300.0)
measured = steam.state_pt(Measured(3.0, 0.01), Measured(300.0, 0.5))
print(plain.rho)
print(measured.rho.nominal, measured.rho.std_dev)
```

The variance of an output is the sum of `g[i] * g[j] * u[i] * u[j] * r[i][j]` over all pairs of inputs. Here `g` is the gradient, `u` the standard deviation and `r` the correlation. Without other information the correlation matrix is the identity. A temperature difference has the unit of a difference. If one measured value is used in two calls, the values of the two results are correlated, and the difference of the results has the standard deviation of the combined derivative.

When a nominal value is inside its range but its interval of two standard deviations is not, the call gives the full result and a `NearLimitWarning` with the kind `near_limit`. The same holds near a corner or a jump of the formulas. When a nominal value is outside its range, the call raises the same error as a plain call. An output that cannot be given is `None`, and the reason is in `unavailable`.

## Errors

All calculation errors are subclasses of `SteamError`. Catch it to catch them all:

```python
import pyrmathsteam as steam

try:
    steam.state_pt(3.0, float("nan"))
except steam.InvalidInputError as error:
    print(f"{error.kind_name}: argument {error.name}, position {error.position}")
except steam.SteamError as error:
    print(f"other error: {error.reason}")
```

It prints this:

```text
invalid_input: argument t, position 1
```

- `InvalidInputError` (also a `ValueError`): the input is not valid, for example NaN.
- `OutOfRangeError` (also a `ValueError`): the input is outside the range of the function.
- `NoValueError` (also an `ArithmeticError`): the calculation gives no value.
- `NullPointerError`: the C library got a null pointer.
- `PanicError`: the library had an internal error.
- `UnknownError`: the error kind is not known.
- `LibraryNotFoundError` (an `OSError`): the package cannot find its C library when you import it.

A `SteamError` has these attributes: `status`, `kind`, `kind_name`, `name` (the name of the argument at fault), `reason` and `position`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`. These can be `None`.

## Number types

Use the same name for each kind of scalar input. With all Python `float` inputs, the
function uses double precision and keeps the same results as before. With `int` or
`fractions.Fraction` inputs it uses the ratio form: a nonintegral ratio is rounded once
before calculation. An integral value must fit in a double exactly; `2**53 + 1` raises
`ValueError`. Beside a `float`, exact inputs are converted with the same integer check.
`bool` is refused with `TypeError`. `Fraction(1, 0)` raises `ZeroDivisionError` before a call.

If all real inputs are `numpy.float32`, the function uses single precision. NumPy is
optional: the package does not import it until a caller asks for an array operation.
Mixed single and double inputs use double precision. The existing `_f32` names still
work. Inputs beyond the finite single range raise an error in those calls.

```python
from fractions import Fraction
import pyrmathsteam as steam

print(f"float: {steam.b23_pressure(700.0):.6f}")
print(f"integer: {steam.b23_pressure(700):.6f}")
print(f"ratio: {steam.b23_pressure(Fraction(1400, 2)):.6f}")
print(f"single: {steam.b23_pressure_f32(700.0):.6f}")
```

```text
float: 30.477197
integer: 30.477197
ratio: 30.477197
single: 30.477196
```

With NumPy installed, `steam.b23_pressure(numpy.float32(700))` gives
`30.477195739746094`, the same result as the single call above.
The current scalar equations all give rounded results as Python `float` values,
`State` or `SteamState` records, tuples, or a `Region` classification. None has an exact
result form; an exact result, when provided by an equation, would be a `Fraction`.

The input buffers of `call_batch` and `call_array` keep their declared float precision;
they do not carry ratio objects. Statistics and nested buffers keep their existing form.
The following Rust entry points have no separate Python scalar forms:

- `b23_pressure_batch`, `b23_temperature_batch`, `saturation_pressure_batch` and
  `saturation_temperature_batch`: batch input buffers use the existing bulk calls.
- `state_from`: no standalone state selector; use `property_code` or `property_text`
  for named input pairs. Their real values accept all the scalar forms above.
- `thermal_conductivity`: no standalone pressure/temperature binding; use
  `property_code(12, 1, p, 0, t)`, which accepts the scalar forms above.

How the package finds and calls its library is in the [Python document](https://github.com/ricemath/ricemath-steam/blob/main/docs/python.md).

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-steam/blob/main/docs/validation-report.json) measures the Rust core, which does the calculations.
It records 5,960 property rows for each of double and single precision.
It compares the results with an independent calculation at 60 digits, and with the check values that IAPWS prints.
Its `worst` value is |result − reference| / (epsilon × scale). This is a count of rounding steps, not a relative error.
The report covers only its own test points.
It does not measure these 15 functions: `region3_pt`, `saturated_liquid_region3`, `saturated_vapor_region3`,
`saturation_pressure_slope`, `saturation_temperature_slope`, `vaporization_enthalpy`,
`region5_thermal_coefficients`, `region5_ph`, `region5_ps`, `state_ph`, `state_ps`,
`thermal_coefficients_pt`, `quality_ph`, `quality_ps` and `wet_properties_px`.
Other tests of the Rust core check these functions.
Region 3 near the critical point is ill-conditioned: a small change of the input gives a large change of the result.

The batch functions and `batch_kernel` are in the Rust library only.
Not in this language: b23_pressure_batch, b23_temperature_batch, saturation_pressure_batch, saturation_temperature_batch, batch_kernel, thermal_conductivity
Not in this language yet: `thermal_conductivity`.


## Release notes

- **0.1.2** (2026-12-14): new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1** (2026-12-13): the first release of `pyrmathsteam` on PyPI. It wraps the C library of the project.

The [full change log](https://github.com/ricemath/ricemath-steam/blob/main/CHANGELOG.md) has the rest.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-steam/issues).

**Where the package is available:**

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | wheels (`cp311-abi3`) | on PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64, ppc64le) | source package | build from the source |
| Free-threaded Python (3.14t) | wheels without abi3 | built by the workflow |

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-steam/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
