# First steps with pyrmathsteam

`pyrmathsteam` calculates the properties of water and steam in Python. It uses the IAPWS-IF97 standard and the IAPWS releases for viscosity, thermal conductivity and surface tension.

Pressure is in MPa and temperature is in K. Do not use Pa or degrees Celsius.

---

Install the package. This needs Python 3.11 or later.

```python
%pip install -q pyrmathsteam==0.1.2
```

---

## Task 1: the state of water at a pressure and a temperature

Ask for liquid water at 3 MPa and 300 K. `state_pt` gives the density in kg/m³ and the enthalpy in kJ/kg. `region_of` tells which IF97 region applies.

```python
import pyrmathsteam as steam

water = steam.state_pt(3.0, 300.0)  # MPa, K
print(f"density: {water.rho:.3f} kg/m^3")
print(f"enthalpy: {water.h:.3f} kJ/kg")
print(f"region: {steam.region_of(3.0, 300.0).name}")
```

---

## Task 2: the boiling temperature

Water at 1 MPa boils at one temperature. `saturation_temperature` takes the pressure in MPa and gives kelvin. `saturation_pressure` goes the other way.

```python
boiling = steam.saturation_temperature(1.0)  # MPa -> K
print(f"boiling temperature at 1 MPa: {boiling:.3f} K")
print(f"pressure at 500 K: {steam.saturation_pressure(500.0):.6f} MPa")
```

---

## Task 3: viscosity, thermal conductivity and surface tension

These functions need the density of the water. Take it from the state of Task 1. The viscosity is in Pa s, the thermal conductivity is in W/(m K) and the surface tension is in N/m.

```python
mu = steam.viscosity(water.rho, water.t)
lam = steam.thermal_conductivity_background(water.rho, water.t)
sigma = steam.surface_tension(300.0)
print(f"viscosity: {mu:.4e} Pa s")
print(f"thermal conductivity (background part): {lam:.4f} W/(m K)")
print(f"surface tension: {sigma:.5f} N/m")
```

---

## A result with an uncertainty

A measured input has a spread. Give it as an object with the attributes `nominal` and `std_dev`. The unit of `std_dev` is the unit of the input. For a temperature it is a difference in kelvin. The library also adds and scales these objects, so the small class below has these operations. The result then has a `nominal` and a `std_dev` too.

```python
import math


class Measured:
    def __init__(self, nominal, std_dev, terms=None):
        self.nominal = nominal
        self.terms = {id(self): std_dev} if terms is None else terms
        self.std_dev = math.sqrt(sum(v * v for v in self.terms.values()))

    def _mix(self, other, sign):
        if not isinstance(other, Measured):
            other = Measured(other, 0.0, {})
        keys = {*self.terms, *other.terms}
        terms = {k: self.terms.get(k, 0.0) + sign * other.terms.get(k, 0.0) for k in keys}
        return Measured(self.nominal + sign * other.nominal, 0.0, terms)

    def __add__(self, other):
        return self._mix(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other):
        return self._mix(other, -1.0)

    def __rmul__(self, factor):
        return Measured(factor * self.nominal, 0.0, {k: factor * v for k, v in self.terms.items()})


measured = steam.state_pt(Measured(3.0, 0.01), Measured(300.0, 0.5))
print(f"density: {measured.rho.nominal:.3f} kg/m^3, std_dev {measured.rho.std_dev:.4f} kg/m^3")
```

---

## An error and how to read it

A pressure of 200 MPa is too large. The library raises an error. The error names the argument and the kind of fault. All calculation errors are subclasses of `SteamError`.

```python
try:
    steam.state_pt(200.0, 300.0)
except steam.OutOfRangeError as error:
    print(f"out of range: argument {error.name}")
```

---

## A table of values

Use a loop to make a table. Here is the boiling temperature at four pressures.

```python
print("p (MPa)   T boil (K)")
for p in (0.1, 0.5, 1.0, 2.0):
    print(f"{p:7.1f}   {steam.saturation_temperature(p):10.3f}")
```

---

## An exercise

Find the boiling temperature at 2 MPa in degrees Celsius. Do the exercise first. The answer is in the next cell.

```python
t_boil = steam.saturation_temperature(2.0) - 273.15
print(f"answer: {t_boil:.2f} degrees Celsius")
```

---

A picture is shown only when matplotlib is installed. The next cell draws the saturation pressure from 300 K to 600 K. It prints nothing.

```python
try:
    import matplotlib.pyplot as plt
except ImportError:
    plt = None
if plt is not None:
    temps = [300.0 + 10.0 * i for i in range(31)]
    plt.plot(temps, [steam.saturation_pressure(t) for t in temps])
    plt.xlabel("temperature (K)")
    plt.ylabel("saturation pressure (MPa)")
    plt.close()
```

---

## More

- The page of [state_pt](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md#state_pt) lists the inputs, the units and the errors.
- The [Python page](https://github.com/ricemath/ricemath-steam/blob/main/python/README.md) lists every function.
- The source is at [github.com/ricemath/ricemath-steam](https://github.com/ricemath/ricemath-steam).
