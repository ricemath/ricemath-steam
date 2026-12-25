"""Write cobol/examples/uncertain_rest.cob (the 15 remaining -U entries).

Usage: python3 tools/gen_cobol_uncertain_rest.py
The COBOL program checks, for each function, the value bits against the plain call, and
the value, gradient and std_dev against tests/data/uncertain_reference.tsv. It is generated:
do not edit it by hand.
"""

from pathlib import Path

from gen_cobol_uncertain_half import plain_call, u_call

# (C name without prefix, number of inputs)
FUNCS = [
    ("saturated_liquid_region3", 1),
    ("saturated_vapor", 1),
    ("saturated_vapor_region3", 1),
    ("saturation_pressure_slope", 1),
    ("saturation_temperature_slope", 1),
    ("state_ph", 2),
    ("state_ps", 2),
    ("state_pt", 2),
    ("thermal_coefficients_pt", 2),
    ("thermal_conductivity", 2),
    ("thermal_conductivity_background", 2),
    ("thermal_conductivity_rho_t", 2),
    ("vaporization_enthalpy", 1),
    ("viscosity", 2),
    ("wet_properties_px", 2),
]

# The reference table calls thermal_conductivity_background by a shorter name.
ALIASES = {"conductivity_background": "thermal_conductivity_background"}


def upper(name: str) -> str:
    """Return the paragraph suffix of a function name."""
    return name.upper().replace("_", "-")


def fold(text: str) -> str:
    """Continue a line longer than 72 columns with a COBOL continuation line."""
    lines = []
    for line in text.split("\n"):
        if len(line) > 72 and "CALL STATIC" in line:
            lines.append(line[:72])
            lines.append("      -    " + '"' + line[72:])
        else:
            lines.append(line)
    return "\n".join(lines)


def main() -> None:
    """Write the COBOL program."""
    count = dict(FUNCS)
    plain_disp = "\n".join(
        f"""              WHEN "{n}"
                 MOVE {count[ALIASES.get(n, n)] if n in ALIASES else count[n]} TO NIN
                 PERFORM PLAIN-{upper(ALIASES.get(n, n))}"""
        for n in [f for f, _ in FUNCS] + list(ALIASES)
    )
    u_disp = "\n".join(
        f"""              WHEN "{n}"
                 PERFORM U-{upper(ALIASES.get(n, n))}"""
        for n in [f for f, _ in FUNCS] + list(ALIASES)
    )
    paras = "\n\n".join(plain_call(n, k) + "\n\n" + u_call(n) for n, k in FUNCS)
    names = "\n              OR ".join(
        f'"{n}"' for n in [f for f, _ in FUNCS] + list(ALIASES)
    )
    template = (Path(__file__).parent / "cobol_uncertain_rest.tmpl").read_text()
    out = (
        template.replace("@@PLAIN_DISPATCH@@", plain_disp)
        .replace("@@U_DISPATCH@@", u_disp)
        .replace("@@PARAGRAPHS@@", paras)
        .replace("@@NAMES@@", names)
    )
    root = Path(__file__).parent.parent
    (root / "cobol/examples/uncertain_rest.cob").write_text(fold(out))


if __name__ == "__main__":
    main()
