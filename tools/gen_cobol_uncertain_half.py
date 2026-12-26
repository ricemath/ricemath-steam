"""Write cobol/examples/uncertain_half.cob (first half of the -U entries).

Usage: python3 tools/gen_cobol_uncertain_half.py
The COBOL program checks, for each function, the value bits against the plain call, and
the value, gradient and std_dev against tests/data/uncertain_reference.tsv. It is generated:
do not edit it by hand.
"""

from pathlib import Path

# (C name without prefix, inputs, extra point inputs for finite-difference check, outputs)
FUNCS = [
    ("b23_pressure", 1),
    ("b23_temperature", 1),
    ("dielectric_constant", 2),
    ("quality_ph", 2),
    ("quality_ps", 2),
    ("refractive_index", 3),
    ("region1", 2),
    ("region2", 2),
    ("region2_metastable", 2),
    ("region3", 2),
    ("region3_pt", 2),
    ("region5", 2),
    ("region5_ph", 2),
    ("region5_ps", 2),
    ("region5_thermal_coefficients", 2),
    ("saturated_liquid", 1),
]


def plain_call(name: str, n: int) -> str:
    """Return the COBOL paragraph of the plain call."""
    by_val = "\n".join(f"                BY VALUE RM-IN-VALUE-U ({i + 1})" for i in range(n))
    return f"""       PLAIN-{name.upper().replace("_", "-")}.
           CALL STATIC "rm_steam_{name}"
                USING
{by_val}
                BY REFERENCE PBUF (1)
                BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC."""


def u_call(name: str) -> str:
    """Return the COBOL paragraph of the uncertain call."""
    return f"""       U-{name.upper().replace("_", "-")}.
           CALL STATIC "rm_steam_{name}_propagate"
                USING BY REFERENCE RM-IN-VALUE-U (1)
                BY REFERENCE RM-IN-STD-DEV-U (1)
                BY VALUE CORR-PTR
                BY REFERENCE RM-OUT-VALUE-U (1)
                BY REFERENCE RM-OUT-STD-DEV-U (1)
                BY REFERENCE RM-OUT-NOTE-U (1)
                BY REFERENCE RM-GRAD-U (1)
                BY REFERENCE RM-STEAM-ERROR-DETAIL RETURNING RC."""


def main() -> None:
    """Write the COBOL program."""
    plain_disp = "\n".join(
        f"""              WHEN "{n}"
                 MOVE {k} TO NIN
                 PERFORM PLAIN-{n.upper().replace("_", "-")}"""
        for n, k in FUNCS
    )
    u_disp = "\n".join(
        f"""              WHEN "{n}"
                 PERFORM U-{n.upper().replace("_", "-")}"""
        for n, _ in FUNCS
    )
    paras = "\n\n".join(plain_call(n, k) + "\n\n" + u_call(n) for n, k in FUNCS)
    names = "\n              OR ".join(f'"{n}"' for n, _ in FUNCS)
    template = (Path(__file__).parent / "cobol_uncertain_half.tmpl").read_text()
    out = (
        template.replace("@@PLAIN_DISPATCH@@", plain_disp)
        .replace("@@U_DISPATCH@@", u_disp)
        .replace("@@PARAGRAPHS@@", paras)
        .replace("@@NAMES@@", names)
    )
    root = Path(__file__).parent.parent
    (root / "cobol/examples/uncertain_half.cob").write_text(out)


if __name__ == "__main__":
    main()
