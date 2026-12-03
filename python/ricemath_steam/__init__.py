# Copyright (c) 2026 Kevin J. Rice
"""Water and steam properties (IAPWS-IF97): a ctypes package over the C library."""

from ._errors import (
    InvalidInputError,
    NoValueError,
    NullPointerError,
    OutOfRangeError,
    PanicError,
    SteamError,
    UnknownError,
)
from ._functions import FUNCTIONS, Region, State
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_steam_version().decode("ascii")

b23_pressure = FUNCTIONS["b23_pressure"]
b23_pressure_f32 = FUNCTIONS["b23_pressure_f32"]
b23_temperature = FUNCTIONS["b23_temperature"]
b23_temperature_f32 = FUNCTIONS["b23_temperature_f32"]
region1 = FUNCTIONS["region1"]
region1_f32 = FUNCTIONS["region1_f32"]
region2 = FUNCTIONS["region2"]
region2_f32 = FUNCTIONS["region2_f32"]
region3 = FUNCTIONS["region3"]
region3_f32 = FUNCTIONS["region3_f32"]
region3_pt = FUNCTIONS["region3_pt"]
region3_pt_f32 = FUNCTIONS["region3_pt_f32"]
saturated_liquid_region3 = FUNCTIONS["saturated_liquid_region3"]
saturated_liquid_region3_f32 = FUNCTIONS["saturated_liquid_region3_f32"]
saturated_vapor_region3 = FUNCTIONS["saturated_vapor_region3"]
saturated_vapor_region3_f32 = FUNCTIONS["saturated_vapor_region3_f32"]
saturation_pressure = FUNCTIONS["saturation_pressure"]
saturation_pressure_f32 = FUNCTIONS["saturation_pressure_f32"]
saturation_pressure_slope = FUNCTIONS["saturation_pressure_slope"]
saturation_pressure_slope_f32 = FUNCTIONS["saturation_pressure_slope_f32"]
saturation_temperature = FUNCTIONS["saturation_temperature"]
saturation_temperature_f32 = FUNCTIONS["saturation_temperature_f32"]
saturation_temperature_slope = FUNCTIONS["saturation_temperature_slope"]
saturation_temperature_slope_f32 = FUNCTIONS["saturation_temperature_slope_f32"]
thermal_conductivity_background = FUNCTIONS["thermal_conductivity_background"]
thermal_conductivity_background_f32 = FUNCTIONS["thermal_conductivity_background_f32"]
vaporization_enthalpy = FUNCTIONS["vaporization_enthalpy"]
vaporization_enthalpy_f32 = FUNCTIONS["vaporization_enthalpy_f32"]

region5 = FUNCTIONS["region5"]
region5_f32 = FUNCTIONS["region5_f32"]
region5_thermal_coefficients = FUNCTIONS["region5_thermal_coefficients"]
region5_thermal_coefficients_f32 = FUNCTIONS["region5_thermal_coefficients_f32"]
region5_ph = FUNCTIONS["region5_ph"]
region5_ph_f32 = FUNCTIONS["region5_ph_f32"]
region5_ps = FUNCTIONS["region5_ps"]
region5_ps_f32 = FUNCTIONS["region5_ps_f32"]
region_of = FUNCTIONS["region_of"]
region_of_f32 = FUNCTIONS["region_of_f32"]
state_pt = FUNCTIONS["state_pt"]
state_pt_f32 = FUNCTIONS["state_pt_f32"]
saturated_liquid = FUNCTIONS["saturated_liquid"]
saturated_liquid_f32 = FUNCTIONS["saturated_liquid_f32"]
saturated_vapor = FUNCTIONS["saturated_vapor"]
saturated_vapor_f32 = FUNCTIONS["saturated_vapor_f32"]
state_ph = FUNCTIONS["state_ph"]
state_ph_f32 = FUNCTIONS["state_ph_f32"]
state_ps = FUNCTIONS["state_ps"]
state_ps_f32 = FUNCTIONS["state_ps_f32"]
thermal_coefficients_pt = FUNCTIONS["thermal_coefficients_pt"]
thermal_coefficients_pt_f32 = FUNCTIONS["thermal_coefficients_pt_f32"]
quality_ph = FUNCTIONS["quality_ph"]
quality_ph_f32 = FUNCTIONS["quality_ph_f32"]
quality_ps = FUNCTIONS["quality_ps"]
quality_ps_f32 = FUNCTIONS["quality_ps_f32"]
wet_properties_px = FUNCTIONS["wet_properties_px"]
wet_properties_px_f32 = FUNCTIONS["wet_properties_px_f32"]
surface_tension = FUNCTIONS["surface_tension"]
surface_tension_f32 = FUNCTIONS["surface_tension_f32"]
viscosity = FUNCTIONS["viscosity"]
viscosity_f32 = FUNCTIONS["viscosity_f32"]

__all__ = [
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "OutOfRangeError",
    "PanicError",
    "Region",
    "State",
    "SteamError",
    "UnknownError",
    "__version__",
    "b23_pressure",
    "b23_pressure_f32",
    "b23_temperature",
    "b23_temperature_f32",
    "quality_ph",
    "quality_ph_f32",
    "quality_ps",
    "quality_ps_f32",
    "region1",
    "region1_f32",
    "region2",
    "region2_f32",
    "region3",
    "region3_f32",
    "region3_pt",
    "region3_pt_f32",
    "region5",
    "region5_f32",
    "region5_ph",
    "region5_ph_f32",
    "region5_ps",
    "region5_ps_f32",
    "region5_thermal_coefficients",
    "region5_thermal_coefficients_f32",
    "region_of",
    "region_of_f32",
    "saturated_liquid",
    "saturated_liquid_f32",
    "saturated_liquid_region3",
    "saturated_liquid_region3_f32",
    "saturated_vapor",
    "saturated_vapor_f32",
    "saturated_vapor_region3",
    "saturated_vapor_region3_f32",
    "saturation_pressure",
    "saturation_pressure_f32",
    "saturation_pressure_slope",
    "saturation_pressure_slope_f32",
    "saturation_temperature",
    "saturation_temperature_f32",
    "saturation_temperature_slope",
    "saturation_temperature_slope_f32",
    "state_ph",
    "state_ph_f32",
    "state_ps",
    "state_ps_f32",
    "state_pt",
    "state_pt_f32",
    "surface_tension",
    "surface_tension_f32",
    "thermal_coefficients_pt",
    "thermal_coefficients_pt_f32",
    "thermal_conductivity_background",
    "thermal_conductivity_background_f32",
    "vaporization_enthalpy",
    "vaporization_enthalpy_f32",
    "viscosity",
    "viscosity_f32",
    "wet_properties_px",
    "wet_properties_px_f32",
]
