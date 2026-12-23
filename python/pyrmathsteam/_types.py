# Copyright (c) 2026 Kevin J. Rice
"""Result classes and the function table, shared by the ctypes layer and the pyo3 module.

This module loads no library, so the pyo3 module can use it when the C library is absent.
"""

import dataclasses
import enum


class LibraryNotFoundError(OSError):
    """The C library is in none of the three places that `load` searches."""


@dataclasses.dataclass(frozen=True)
class State:
    """A state: pressure, temperature, density, volume, energies, entropy, heats, sound speed."""

    p: float
    t: float
    rho: float
    v: float
    u: float
    h: float
    s: float
    cp: float
    cv: float
    w: float


class Region(enum.IntEnum):
    """Region codes of the C library."""

    LIQUID = 1
    STEAM = 2
    DENSE_FLUID = 3
    HIGH_TEMPERATURE_STEAM = 5


# (name, parameter names in C order); each name also exists with the suffix `_f32`.
TABLE = (
    ("b23_pressure", ("t",)),
    ("b23_temperature", ("p",)),
    ("thermal_conductivity_background", ("rho", "t")),
    ("region1", ("p", "t")),
    ("region2", ("p", "t")),
    ("saturation_pressure", ("t",)),
    ("saturation_pressure_slope", ("t",)),
    ("saturation_temperature_slope", ("p",)),
    ("vaporization_enthalpy", ("t",)),
    ("saturation_temperature", ("p",)),
    ("region3", ("rho", "t")),
    ("region3_pt", ("p", "t")),
    ("saturated_liquid_region3", ("t",)),
    ("saturated_vapor_region3", ("t",)),
    ("region5", ("p", "t")),
    ("region5_thermal_coefficients", ("p", "t")),
    ("region5_ph", ("p", "h")),
    ("region5_ps", ("p", "s")),
    ("region_of", ("p", "t")),
    ("state_pt", ("p", "t")),
    ("saturated_liquid", ("t",)),
    ("saturated_vapor", ("t",)),
    ("state_ph", ("p", "h")),
    ("state_ps", ("p", "s")),
    ("thermal_coefficients_pt", ("p", "t")),
    ("quality_ph", ("p", "h")),
    ("quality_ps", ("p", "s")),
    ("wet_properties_px", ("p", "x")),
    ("surface_tension", ("t",)),
    ("viscosity", ("rho", "t")),
    ("thermal_conductivity_rho_t", ("rho", "t")),
    ("region2_metastable", ("p", "t")),
    ("dielectric_constant", ("t", "rho")),
    ("refractive_index", ("t", "rho", "wavelength")),
)

# The public function names, in the order of `TABLE`: each name, then its `_f32` twin.
NAMES = tuple(name + suffix for name, _ in TABLE for suffix in ("", "_f32"))
