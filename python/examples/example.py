# Copyright (c) 2026 Kevin J. Rice
"""Print the same results and formats as the C library example."""

import sys

import ricemath_steam as steam

state = steam.state_pt(3, 300)
sys.stdout.write(
    f"state_pt(3, 300): code 0 rho {state.rho:.15g} h {state.h:.15g} "
    f"s {state.s:.15g} w {state.w:.15g}\n"
)
region = steam.region_of(3, 300)
sys.stdout.write(f"region_of(3, 300): code 0 region {int(region)}\n")
pressure = steam.saturation_pressure(373.15)
sys.stdout.write(f"saturation_pressure(373.15): code 0 {pressure:.15g} MPa\n")
vapor = steam.saturated_vapor(373.15)
sys.stdout.write(f"saturated_vapor(373.15): code 0 h {vapor.h:.15g} kJ/kg\n")
viscosity = steam.viscosity(1000, 300)
sys.stdout.write(f"viscosity(1000, 300): code 0 {viscosity:.15g} Pa s\n")
single = steam.region1_f32(3, 300)
sys.stdout.write(f"region1_f32(3, 300): code 0 h {single.h:.6g} kJ/kg\n")
try:
    steam.state_pt(50, 700)
except steam.SteamError as error:
    sys.stdout.write(
        f"state_pt(50, 700): code {error.status} kind {error.kind_name} "
        f"argument {error.position} field {error.name}\n"
    )
