"""One-shot helper: put an Uncertain form line into each function section of docs/pages/functions.md."""
import re
import sys
from pathlib import Path

NONE = "No jump: both sides of every limit are one formula, so no output is unavailable."
DATA = {
    "region1": ("region1_u", "p outside 0 to 100 MPa or t outside 273.15 to 623.15 K", NONE),
    "region2": ("region2_u", "p outside 0 to 100 MPa or t outside 273.15 to 1073.15 K", NONE),
    "region2_metastable": ("region2_metastable_u", "p outside 0.000611657 to 10 MPa or t outside its range at that pressure (the 5 % moisture line to saturation)", NONE),
    "region3": ("region3_u", "rho at or below 0 or t outside 623.15 to 863.15 K", NONE),
    "region5": ("region5_u", "p outside 0 to 50 MPa or t outside 1073.15 to 2273.15 K", NONE),
    "state_pt": ("state_pt_u", "p outside 0 to 100 MPa (0 to 50 MPa above 1073.15 K), t outside 273.15 to 2273.15 K, or within 2 std_dev of the saturation line or of 1073.15 K (a corner)", "Unavailable: an output whose value jumps across the saturation line or across 1073.15 K by more than 1 % of its std_dev has no std_dev, and the other outputs stay normal. Region 3 is an error, as in the plain call."),
    "saturated_liquid": ("saturated_liquid_u", "t outside 273.15 to 623.15 K", NONE),
    "saturated_vapor": ("saturated_vapor_u", "t outside 273.15 to 623.15 K", NONE),
    "saturation_pressure": ("saturation_pressure_u", "t outside 273.15 to 647.096 K", NONE),
    "saturation_temperature": ("saturation_temperature_u", "p outside 0.000611212 to 22.064 MPa", NONE),
    "b23_pressure": ("b23_pressure_u", "t outside 623.15 to 863.15 K", NONE),
    "b23_temperature": ("b23_temperature_u", "p outside 16.5291643 to 100 MPa", NONE),
    "viscosity": ("viscosity_u", "rho below 0 or t outside 273.15 to 1173.15 K", NONE),
    "thermal_conductivity_background": ("thermal_conductivity_background_u", "rho below 0 or t outside 273.15 to 1173.15 K", NONE),
    "thermal_conductivity": ("thermal_conductivity_u", "an input outside the range of `state_pt` and of 1173.15 K, or within 2 std_dev of the saturation line, of 1073.15 K or of a density row of the susceptibility (a corner)", "Unavailable: an output whose value jumps at one of these places by more than 1 % of its std_dev has no std_dev, with the reason."),
    "thermal_conductivity_rho_t": ("thermal_conductivity_rho_t_u", "rho at or below 0, t outside 623.15 to 863.15 K, or within 2 std_dev of a density row of the susceptibility (a corner)", "Unavailable: an output whose value jumps at a density row by more than 1 % of its std_dev has no std_dev, with the reason."),
    "surface_tension": ("surface_tension_u", "t outside 273.15 to 647.096 K", NONE),
    "dielectric_constant": ("dielectric_constant_u", "t outside 238 to 873 K or rho outside 0 to 1300 kg/m³", NONE),
    "refractive_index": ("refractive_index_u", "t outside 261.15 to 773.15 K, rho outside 0 to 1060 kg/m³ or wavelength outside 0.2 to 1.1 um", NONE),
}
PLAIN_ONLY = {
    "region_of": "its result is a region, not a number",
    "b23_pressure_batch": "it works on lists",
    "b23_temperature_batch": "it works on lists",
    "saturation_pressure_batch": "it works on lists",
    "saturation_temperature_batch": "it works on lists",
    "batch_kernel": "it is a helper, not a calculation",
}


def line(name: str) -> str:
    """Return the Uncertain form line of one function."""
    if name in PLAIN_ONLY:
        return f"**Uncertain form:** none. `{name}` takes plain numbers only: {PLAIN_ONLY[name]}.\n\n"
    fn, limits, jump = DATA[name]
    return (
        f"**Uncertain form:** `{fn}` takes each input as `Measured::new(value, std_dev)`, in the order of the plain call, "
        f"and gives the same value with a `std_dev`; `{fn[:-2]}_propagate` also gives the gradient. "
        f"Warning `near_limit`: {limits}. {jump} "
        "See the [guide](../guide/numbers-with-an-uncertainty.md).\n\n"
    )


def main(path: Path) -> None:
    """Insert the line before each How it fits paragraph."""
    text = path.read_text(encoding="utf-8")
    parts = re.split(r"(?m)^(### .*)$", text)
    out = [parts[0]]
    for i in range(1, len(parts), 2):
        name = parts[i][4:].strip()
        body = parts[i + 1]
        if name in DATA or name in PLAIN_ONLY:
            if "**Uncertain form:**" not in body:
                body = body.replace("**How it fits:**", line(name) + "**How it fits:**", 1)
        out += [parts[i], body]
    path.write_text("".join(out), encoding="utf-8")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
