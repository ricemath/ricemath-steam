#!/usr/bin/env python3
"""Write the generated uncertain forms of fortran/src/ricemath_steam.f90 (between the GENERATED markers)
and the dispatch of fortran/test/uncertain_more.f90. Run: python3 tools/fortran/gen_uncertain.py"""
import pathlib
import re

ROOT = pathlib.Path(__file__).resolve().parents[2]
SRC = ROOT / "fortran/src/ricemath_steam.f90"
TEST = ROOT / "fortran/test/uncertain_more.f90"

# name: (input names, number of outputs, scalar output)
SPEC = {
    "b23_pressure": (["t"], 1), "b23_temperature": (["p"], 1),
    "dielectric_constant": (["t", "rho"], 1), "refractive_index": (["t", "rho", "wavelength"], 1),
    "quality_ph": (["p", "h"], 1), "quality_ps": (["p", "s"], 1),
    "region1": (["p", "t"], 10), "region2": (["p", "t"], 10), "region3": (["rho", "t"], 10),
    "region2_metastable": (["p", "t"], 10), "region3_pt": (["p", "t"], 10),
    "region5": (["p", "t"], 10), "region5_ph": (["p", "h"], 10), "region5_ps": (["p", "s"], 10),
    "region5_thermal_coefficients": (["p", "t"], 3),
    "saturated_liquid": (["t"], 10), "saturated_liquid_region3": (["t"], 10),
    "saturated_vapor": (["t"], 10), "saturated_vapor_region3": (["t"], 10),
    "saturation_pressure_slope": (["t"], 1), "saturation_temperature_slope": (["p"], 1),
    "state_ph": (["p", "h"], 10), "state_ps": (["p", "s"], 10), "state_pt": (["p", "t"], 10),
    "thermal_coefficients_pt": (["p", "t"], 3),
    "thermal_conductivity": (["p", "t"], 1),
    "thermal_conductivity_background": (["rho", "t"], 1), "thermal_conductivity_rho_t": (["rho", "t"], 1),
    "vaporization_enthalpy": (["t"], 1), "viscosity": (["rho", "t"], 1),
    "wet_properties_px": (["p", "x"], 4),
}
NAMES = list(SPEC)


def c_interfaces():
    out = ["  ! BEGIN GENERATED c_interfaces (tools/fortran/gen_uncertain.py)", "  interface"]
    for n in NAMES:
        out += [
            f"    function c_{n}_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &",
            f'         out_grad, detail) bind(c, name="rm_steam_{n}_propagate") result(status)',
            "      import",
            "      real(c_double), intent(in) :: value(*), std_dev(*)",
            "      type(c_ptr), value :: corr",
            "      real(c_double), intent(out) :: out_value(*), out_std_dev(*), out_grad(*)",
            "      integer(c_int32_t), intent(out) :: out_note(*)",
            "      type(rm_steam_error_detail), intent(inout) :: detail",
            "      integer(c_int32_t) :: status",
            f"    end function c_{n}_propagate",
        ]
    out += ["  end interface"]
    for n in NAMES:
        out += [f"  interface rm_steam_{n}", f"    module procedure rm_steam_{n}_u", "  end interface"]
    out += ["  ! END GENERATED c_interfaces"]
    return out


def functions():
    out = ["  ! BEGIN GENERATED functions (tools/fortran/gen_uncertain.py)"]
    for k, n in enumerate(NAMES):
        ins, m = SPEC[n]
        args = ", ".join(ins)
        names = ", ".join(f'"{i}"' for i in ins)
        out += [
            "",
            f"  !> {n} with uncertain inputs (plain: rm_steam_{n}); out has {m} element(s).",
            f"  function rm_steam_{n}_u({args}, out, detail, corr) result(status)",
            f"    type(measured), intent(in) :: {args}",
        ]
        if m == 1:
            out += ["    type(measured_out), intent(out) :: out", "    type(measured_out) :: tmp(1)"]
        else:
            out += ["    type(measured_out), intent(out) :: out(:)"]
        out += [
            "    type(rm_steam_error_detail), intent(inout) :: detail",
            "    real(c_double), intent(in), optional :: corr(:,:)",
            "    integer(c_int32_t) :: status",
        ]
        if m == 1:
            out += [
                f"    status = propagate_n({k + 1}, 1, [character(len=8) :: {names}], [{args}], tmp, detail, corr)",
                "    if (status == 0) out = tmp(1)",
            ]
        else:
            out += [f"    status = propagate_n({k + 1}, {m}, [character(len=8) :: {names}], [{args}], out, detail, corr)"]
        out += [f"  end function rm_steam_{n}_u"]
    out += ["", "  function call_propagate(which, v, u, cp, ov, ou, note, g, detail) result(status)",
            "    integer, intent(in) :: which",
            "    real(c_double), intent(in) :: v(:), u(:)",
            "    type(c_ptr), intent(in) :: cp",
            "    real(c_double), intent(out) :: ov(10), ou(10), g(30)",
            "    integer(c_int32_t), intent(out) :: note(10)",
            "    type(rm_steam_error_detail), intent(inout) :: detail",
            "    integer(c_int32_t) :: status",
            "    select case (which)"]
    for k, n in enumerate(NAMES):
        out += [f"    case ({k + 1})", f"      status = c_{n}_propagate(v, u, cp, ov, ou, note, g, detail)"]
    out += ["    case default", "      status = RM_STEAM_INVALID_INPUT", "    end select",
            "  end function call_propagate", "  ! END GENERATED functions"]
    return out


def patch(text, tag, lines, anchor_before):
    block = "\n".join(lines) + "\n"
    pat = re.compile(rf"  ! BEGIN GENERATED {tag}.*?  ! END GENERATED {tag}\n", re.S)
    if pat.search(text):
        return pat.sub(lambda _m: block, text)
    i = text.index(anchor_before)
    return text[:i] + block + text[i:]


def test_dispatch():
    out = []
    for n in NAMES:
        ins, m = SPEC[n]
        out.append(f'    case ("{n}")')
        a = ", ".join(f"x({i + 1})" for i in range(len(ins)))
        if m == 1:
            out.append(f"      status = rm_steam_{n}({a}, res(1), detail)")
        else:
            out.append(f"      status = rm_steam_{n}({a}, res({'1:' + str(m)}), detail)")
    return out


def main():
    text = SRC.read_text()
    text = patch(text, "c_interfaces", c_interfaces(), "\ncontains\n")
    text = patch(text, "functions", functions(), "\n  !> The text of the note of an output")
    SRC.write_text(text)
    print("wrote", SRC)
    print("\n".join(test_dispatch()[:0]))


if __name__ == "__main__":
    main()
