"""Write the Swift wrapper files and the function table of the Swift page from the C headers.

Run `python3 -I tools/gen_swift.py` to write the files. Run it with `--check` to fail when a
written file differs from the text that the headers give.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_steam.h", "ricemath_steam_bulk.h", "ricemath_steam_uncertain.h")
SOURCES = ROOT / "swift/Sources/RiceMathSteam"
PAGE = ROOT / "swift/README.md"
EXCUSES = ROOT / "swift/not-in-this-package.tsv"
FUNCTIONS_PAGE = ROOT / "docs/pages/functions.md"
START = "<!-- swift-functions:start -->"
END = "<!-- swift-functions:end -->"
BANNER = "// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.\n\n"
HAND_WRAPPED = {
    "version", "note_text", "function_id", "function_count", "function_shape", "call_batch",
}
SUFFIXES = ("_propagate_f32", "_propagate", "_f32_u", "_u", "_f32")
STATE_FIELDS = ("p", "t", "rho", "v", "u", "h", "s", "cp", "cv", "w")
STATE_TEXT = (
    "`State`: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), "
    "cp kJ/(kg K), cv kJ/(kg K), w m/s"
)
IN_TYPES = {
    "double": "Double", "float": "Float", "int32_t": "Int32", "const char *": "String",
    "rm_measured": "Measured", "rm_measured_f32": "MeasuredF32",
}
OUT_SCALAR = {
    "double *": ("Double", "0", "out"),
    "float *": ("Float", "0", "out"),
    "int32_t *": ("Region", "0", "try makeRegion(out)"),
    "rm_steam_state *": ("State", "rm_steam_state()", "State(out)"),
    "rm_steam_state_f32 *": ("StateF32", "rm_steam_state_f32()", "StateF32(out)"),
    "rm_steam_whole_state *": ("WholeState", "rm_steam_whole_state()", "try WholeState(out)"),
    "rm_steam_whole_state_f32 *": (
        "WholeStateF32", "rm_steam_whole_state_f32()", "try WholeStateF32(out)"),
    "rm_measured_out *": ("MeasuredResult", "rm_measured_out()", "MeasuredResult(out)"),
    "rm_measured_out_f32 *": (
        "MeasuredResultF32", "rm_measured_out_f32()", "MeasuredResultF32(out)"),
    "rm_steam_state_measured *": (
        "UncertainState", "rm_steam_state_measured()", "UncertainState(out)"),
    "rm_steam_state_measured_f32 *": (
        "UncertainStateF32", "rm_steam_state_measured_f32()", "UncertainStateF32(out)"),
}
ARRAY_ELEMENT = {
    "double": ("Double", "0", "{}"),
    "float": ("Float", "0", "{}"),
    "rm_measured_out": ("MeasuredResult", "rm_measured_out()", "MeasuredResult({})"),
    "rm_measured_out_f32": (
        "MeasuredResultF32", "rm_measured_out_f32()", "MeasuredResultF32({})"),
}
INPUT_UNITS = {
    "p": "p MPa", "t": "t K", "rho": "rho kg/m³", "h": "h kJ/kg", "s": "s kJ/(kg K)",
    "v": "v m³/kg", "x": "x no unit", "wavelength": "wavelength µm",
    "output": "output property code or name", "input1": "first input property",
    "input2": "second input property", "value1": "first value, unit of its property",
    "value2": "second value, unit of its property",
}
RESULT_UNITS = {
    "saturation_pressure": "MPa", "saturation_temperature": "K", "b23_pressure": "MPa",
    "b23_temperature": "K", "surface_tension": "N/m", "viscosity": "Pa s",
    "thermal_conductivity_background": "W/(m K)", "thermal_conductivity": "W/(m K)",
    "thermal_conductivity_rho_t": "W/(m K)", "dielectric_constant": "no unit",
    "refractive_index": "no unit", "region_of": "`Region` (no unit)",
    "saturation_pressure_slope": "MPa/K", "saturation_temperature_slope": "K/MPa",
    "vaporization_enthalpy": "kJ/kg", "quality_ph": "no unit", "quality_ps": "no unit",
    "region5_thermal_coefficients": "[alpha 1/K, kappa 1/MPa, mu K/MPa]",
    "thermal_coefficients_pt": "[alpha 1/K, kappa 1/MPa, mu K/MPa]",
    "wet_properties_px": "[v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K)]",
    "ionization_pkw": "no unit", "ionization_pkw_pt": "no unit",
    "ionization_pkw_saturated_liquid": "no unit", "neutral_ph": "no unit",
    "pressures_ts": "[pressure MPa, second pressure MPa or NaN]",
    "property": "the property asked, in its own unit", "property_text": "as `property`",
    "steam_state": "`WholeState`: phase, region, `State` and the saturation values",
}


PHASE_ENUM = (
    "/// The phase of water.\npublic enum Phase: Int32, Sendable {\n"
    "    case liquid = 1\n    case vapor = 2\n    case supercritical = 3\n}\n"
)
PHASE_FUNCTION = (
    "func makePhase(_ code: Int32) throws -> Phase {\n"
    "    guard let value = Phase(rawValue: code) else {\n"
    '        throw SteamError(kind: .unknownError, field: "", reason: "unknown phase code",\n'
    "                         argumentPosition: nil)\n    }\n    return value\n}\n"
)


@dataclass(frozen=True)
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    length: int = 0


@dataclass(frozen=True)
class Func:
    """One C function without the prefix `rm_steam_`."""

    name: str
    params: tuple[Param, ...]

    @property
    def inputs(self) -> list[Param]:
        """Return the parameters that are not an output and not the detail."""
        return [p for p in self.params if p.name not in {"out", "detail"}]

    @property
    def out(self) -> Param | None:
        """Return the output parameter, or None."""
        return next((p for p in self.params if p.name == "out"), None)

    @property
    def has_detail(self) -> bool:
        """Return True when the function has an error detail parameter."""
        return any(p.name == "detail" for p in self.params)


def parse_param(text: str) -> Param:
    """Parse one parameter of a C declaration."""
    array = re.match(r"^(.+?)\s*\(\*(\w+)\)\[(\d+)\]$", text)
    if array:
        return Param(array.group(1).strip(), array.group(2), int(array.group(3)))
    plain = re.match(r"^(.*?)(\w+)$", text)
    if plain is None:
        message = "gen_swift: cannot read the parameter: " + text
        raise SystemExit(message)
    return Param(plain.group(1).strip(), plain.group(2))


def parse_header(text: str) -> list[Func]:
    """Return the functions that a header declares."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    found = []
    pattern = re.compile(r"(?:int32_t|const char \*)\s*rm_steam_(\w+)\s*\((.*?)\);", re.DOTALL)
    for m in pattern.finditer(text):
        parts = [x.strip() for x in m.group(2).split(",")]
        params = tuple(parse_param(x) for x in parts if x and x != "void")
        found.append(Func(m.group(1), params))
    return found


def all_functions() -> list[Func]:
    """Return the functions of the three headers, in header order."""
    result: list[Func] = []
    for header in HEADERS:
        result += parse_header((ROOT / "capi/include" / header).read_text(encoding="utf-8"))
    return result


def stem(name: str) -> str:
    """Return the name of a function without the suffixes of its other forms."""
    for suffix in SUFFIXES:
        if name.endswith(suffix):
            return name[: -len(suffix)]
    return name


def camel(name: str) -> str:
    """Return a snake case name in lower camel case."""
    first, *rest = name.split("_")
    return first + "".join(x.capitalize() for x in rest)


def category(func: Func) -> str:
    """Return plain, measured, propagate, hand or none for a function."""
    if func.name.endswith(("_ratio", "_i64")):
        return "none"
    if func.name in HAND_WRAPPED:
        return "hand"
    if func.name.endswith(("_propagate", "_propagate_f32")):
        return "propagate"
    if not func.has_detail or func.out is None:
        return "none"
    return "measured" if func.name.endswith("_u") else "plain"


def swift_out(out: Param) -> tuple[str, str, str]:
    """Return the Swift type, the zero value and the result expression of an output."""
    if out.length == 0:
        return OUT_SCALAR[out.ctype]
    base = out.ctype.removesuffix(" ")
    element, zero, wrap = ARRAY_ELEMENT[base]
    n = out.length
    start = "(" + ", ".join([zero] * n) + ")"
    items = ", ".join(wrap.format(f"out.{i}") for i in range(n))
    return "[" + element + "]", start, "[" + items + "]"


def call_argument(param: Param) -> str:
    """Return the Swift expression that passes an input to the C call."""
    if param.ctype in {"rm_measured", "rm_measured_f32"}:
        return f"{param.ctype}(value: {param.name}.value, std_dev: {param.name}.stdDev)"
    if param.ctype == "const char *":
        return "c_" + param.name
    return param.name


def declared_type(out: Param) -> str:
    """Return the Swift type of the variable that receives an output."""
    base = out.ctype.removesuffix(" *").removesuffix(" ")
    swift = IN_TYPES.get(base, base)
    return f"({', '.join([swift] * out.length)})" if out.length else swift


def swift_function(func: Func) -> str:
    """Return the Swift text of one plain or measured wrapper."""
    out = func.out
    if out is None:
        message = "gen_swift: no output in " + func.name
        raise SystemExit(message)
    result, zero, expression = swift_out(out)
    declared = declared_type(out)
    name = camel(stem(func.name))
    inputs = func.inputs
    signature = ", ".join(f"_ {p.name}: {IN_TYPES[p.ctype]}" for p in inputs)
    arguments = ", ".join([*map(call_argument, inputs), "&out", "&detail"])
    body = [
        f"        var out: {declared} = {zero}",
        "        var detail = rm_steam_error_detail()",
        f"        let status = rm_steam_{func.name}({arguments})",
        "        try check(status, detail)",
        f"        return {expression}",
    ]
    strings = [p for p in inputs if p.ctype == "const char *"]
    if strings:
        body = nest_strings(body, strings, result)
    text = [f"    public static func {name}({signature}) throws -> {result} {{", *body, "    }"]
    return "\n".join(text) + "\n"


def nest_strings(body: list[str], strings: list[Param], result: str) -> list[str]:
    """Wrap body lines so that each text input is a C text during the call."""
    lines = []
    for depth, param in enumerate(strings):
        pad = "        " + "    " * depth
        lines.append(
            f"{pad}return try {param.name}.withCString "
            f"{{ (c_{param.name}: UnsafePointer<CChar>) throws -> {result} in"
        )
    shift = "    " * len(strings)
    lines += [shift + x if x.strip() else x for x in body]
    lines += ["        " + "    " * d + "}" for d in reversed(range(len(strings)))]
    return lines


def wrappers_file(funcs: list[Func], kind: str) -> str:
    """Return a wrapper file for the plain or the measured functions."""
    chosen = [f for f in funcs if category(f) == kind]
    body = "\n".join(swift_function(f) for f in chosen)
    return f"{BANNER}import CRiceMathSteam\n\nextension Steam {{\n{body}}}\n"


def state_struct(name: str, c_name: str, scalar: str, *, measured: bool) -> str:
    """Return the Swift text of a state record."""
    field_type = scalar
    lines = [f"/// A state of water with the fields {', '.join(STATE_FIELDS)}."]
    lines += [f"public struct {name}: Sendable, Equatable {{"]
    lines += [f"    public let {f}: {field_type}" for f in STATE_FIELDS]
    lines += ["", f"    init(_ c: {c_name}) {{"]
    for f in STATE_FIELDS:
        lines.append(f"        {f} = {field_type}(c.{f})" if measured else f"        {f} = c.{f}")
    lines += ["    }"]
    if not measured:
        lines += ["", "    /// Return a field by its name, or nil for an unknown name.",
                  f"    public func field(_ name: String) -> {scalar}? {{",
                  "        switch name {"]
        lines += [f'        case "{f}": {f}' for f in STATE_FIELDS]
        lines += ["        default: nil", "        }", "    }"]
    lines += ["}", ""]
    return "\n".join(lines)


def whole_struct(name: str, state: str, scalar: str) -> str:
    """Return the Swift text of a whole state record."""
    c_name = "rm_steam_whole_state" + ("_f32" if scalar == "Float" else "")
    optional = [
        ("saturationTemperature", "saturation_temperature"),
        ("saturationPressure", "saturation_pressure"),
        ("differenceToSaturation", "difference_to_saturation"),
        ("thermalConductivity", "thermal_conductivity"),
    ]
    lines = [f"/// The whole state at a pressure and a temperature ({scalar} form).",
             f"public struct {name}: Sendable, Equatable {{",
             "    public let phase: Phase", "    public let region: Region",
             f"    public let state: {state}"]
    lines += [f"    public let {a}: {scalar}?" for a, _ in optional]
    lines += [f"    public let viscosity: {scalar}", "", f"    init(_ c: {c_name}) throws {{",
              "        phase = try makePhase(c.phase)", "        region = try makeRegion(c.region)",
              f"        state = {state}(c.state)"]
    lines += [f"        {a} = c.has_{b} == 0 ? nil : c.{b}" for a, b in optional]
    lines += ["        viscosity = c.viscosity", "    }", "}", ""]
    return "\n".join(lines)


def types_file() -> str:
    """Return the text of the file of result types."""
    parts = [
        f"{BANNER}import CRiceMathSteam\n",
        PHASE_ENUM,
        PHASE_FUNCTION,
        state_struct("State", "rm_steam_state", "Double", measured=False),
        state_struct("StateF32", "rm_steam_state_f32", "Float", measured=False),
        state_struct("UncertainState", "rm_steam_state_measured", "MeasuredResult",
                     measured=True),
        state_struct("UncertainStateF32", "rm_steam_state_measured_f32", "MeasuredResultF32",
                     measured=True),
        whole_struct("WholeState", "State", "Double"),
        whole_struct("WholeStateF32", "StateF32", "Float"),
    ]
    return "\n".join(parts)


def output_count(func: Func | None) -> int:
    """Return how many results a measured function gives."""
    out = func.out if func else None
    if out is None:
        return 0
    if out.length:
        return out.length
    return len(STATE_FIELDS) if "state_measured" in out.ctype else 1


def propagate_file(funcs: list[Func]) -> str:
    """Return the text of the file that holds the propagation calls."""
    measured = {f.name: f for f in funcs if category(f) == "measured"}
    rows = []
    for f in funcs:
        if category(f) != "propagate":
            continue
        base = stem(f.name)
        single = measured.get(base + "_u")
        key = base + ("_f32" if f.name.endswith("_f32") else "")
        rows.append(
            f'        "{key}": Propagator(inputs: {len(single.inputs) if single else 0}, '
            f"outputs: {output_count(single)}, call: rm_steam_{f.name}),"
        )
    table = "\n".join(rows)
    return (
        f"{BANNER}import CRiceMathSteam\n\n"
        "private func propagators() -> [String: Propagator] {\n    [\n"
        f"{table}\n    ]\n}}\n\n"
        "extension Steam {\n"
        "    /// Propagate standard deviations through a function, and give the gradient.\n"
        '    /// The name is the snake case name of the function, and ends with `_f32` for the\n'
        "    /// `Float` form. Inputs and results are `Double` values, in the plain order.\n"
        "    public static func propagate(\n"
        "        _ name: String, values: [Double], stdDevs: [Double],\n"
        "        correlation: [Double]? = nil\n"
        "    ) throws -> Propagation {\n"
        "        guard let propagator = propagators()[name] else {\n"
        '            throw SteamError(kind: .invalidInput, field: "name",\n'
        '                             reason: "unknown function", argumentPosition: nil)\n'
        "        }\n"
        "        return try runPropagator(propagator, values, stdDevs, correlation)\n"
        "    }\n}\n"
    )


def generated_files(funcs: list[Func]) -> dict[Path, str]:
    """Return the path and the text of each generated Swift file."""
    return {
        SOURCES / "Types.swift": types_file(),
        SOURCES / "Plain.swift": wrappers_file(funcs, "plain"),
        SOURCES / "Measured.swift": wrappers_file(funcs, "measured"),
        SOURCES / "Propagate.swift": propagate_file(funcs),
    }


def excuses() -> dict[str, str]:
    """Return the functions that this package leaves out, with the reason."""
    result = {}
    for line in EXCUSES.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            name, _, reason = line.partition("\t")
            result[name] = reason
    return result


def plain_words() -> dict[str, str]:
    """Return the In plain words paragraph of each section of the functions page."""
    text = FUNCTIONS_PAGE.read_text(encoding="utf-8")
    parts = re.split(r"^### (.*)$", text, flags=re.MULTILINE)
    result = {}
    for i in range(1, len(parts), 2):
        key = re.sub(r"[^a-z0-9]", "", parts[i].replace("()", "").lower())
        body = re.split(r"^#{1,2} ", parts[i + 1], flags=re.MULTILINE)[0]
        at = body.find("**In plain words:**")
        if at >= 0:
            result[key] = body[at:].split("\n\n", 1)[0].strip()
    return result


def result_text(func: Func) -> str:
    """Return the result of a plain function, with its units."""
    base = stem(func.name)
    if base in RESULT_UNITS:
        return RESULT_UNITS[base]
    out = func.out
    if out is not None and out.ctype.startswith("rm_steam_state"):
        return STATE_TEXT
    return "see the C page"


def table_rows(funcs: list[Func]) -> list[str]:
    """Return one table line for each function, with its other forms on the same line."""
    reasons = excuses()
    rows = []
    done: set[str] = set()
    forms: dict[str, list[str]] = {}
    for f in funcs:
        kind = category(f)
        label = {"measured": "Measured", "propagate": "propagate"}.get(kind, "")
        if label:
            forms.setdefault(stem(f.name), []).append(label)
    for f in funcs:
        kind = category(f)
        base = stem(f.name)
        if kind == "none":
            rows.append(f"| `{f.name}` | | not in this package: {reasons[f.name]} | |")
        elif kind == "hand" and f.name not in done:
            rows.append(hand_row(f))
        elif kind == "plain" and not f.name.endswith("_f32") and base not in done:
            inputs = ", ".join(INPUT_UNITS.get(p.name, p.name) for p in f.inputs)
            call = f"`Steam.{camel(base)}(" + ", ".join(p.name for p in f.inputs) + ")`"
            extra = ", ".join(sorted(set(forms.get(base, []))))
            shape = "Double, Float" + (", " + extra if extra else "")
            rows.append(f"| {call} | {inputs} | {result_text(f)} | {shape} |")
        done.add(f.name if kind == "hand" else base)
    return rows


def hand_row(func: Func) -> str:
    """Return the table line of a function that the package writes by hand."""
    texts = {
        "version": ("`Steam.version()`", "none", "version of the C library, text"),
        "note_text": ("`Note.text`", "note", "static text of a note"),
        "function_id": ("`Steam.bulk(name, columns)`", "name", "see bulk below"),
        "function_count": ("`Steam.bulkFunctionCount()`", "none", "number of bulk functions"),
        "function_shape": ("`Steam.bulk(name, columns)`", "name", "checks the columns"),
        "call_batch": ("`Steam.bulk(name, columns)`", "name, columns of Double",
                       "`BulkResult`: one column for each result, one status for each row"),
    }
    call, inputs, result = texts[func.name]
    return f"| {call} | {inputs} | {result} | Double |"


def page_sections(funcs: list[Func]) -> list[str]:
    """Return the section of each function that the functions page describes."""
    words = plain_words()
    out = []
    for f in funcs:
        base = stem(f.name)
        key = re.sub(r"[^a-z0-9]", "", base)
        if category(f) == "plain" and not f.name.endswith("_f32") and key in words:
            call = "Steam." + camel(base)
            out += [f"### `{camel(base)}`", "", words[key], "",
                    f"Call `{call}` with `Double` or `Float` numbers; see the table above.", ""]
    return out


def page_region(funcs: list[Func]) -> str:
    """Return the text between the two markers of the page."""
    head = ["| Function | Inputs | Result | Forms |", "|---|---|---|---|"]
    return "\n".join([*head, *table_rows(funcs), "", *page_sections(funcs)]).rstrip() + "\n"


def page_text(funcs: list[Func]) -> str:
    """Return the page with a new text between the markers."""
    text = PAGE.read_text(encoding="utf-8")
    if START not in text or END not in text:
        message = "gen_swift: the page has no function table markers"
        raise SystemExit(message)
    before, rest = text.split(START, 1)
    after = rest.split(END, 1)[1]
    return f"{before}{START}\n{page_region(funcs)}{END}{after}"


def main(argv: list[str]) -> int:
    """Write the generated files, or check them with `--check`."""
    funcs = all_functions()
    reasons = excuses()
    missing = [f.name for f in funcs if category(f) == "none" and f.name not in reasons]
    if missing:
        print("gen_swift: no reason in swift/not-in-this-package.tsv for: " + ", ".join(missing))
        return 1
    files = generated_files(funcs)
    if PAGE.read_text(encoding="utf-8").count(START):
        files[PAGE] = page_text(funcs)
    check = "--check" in argv
    bad = [p for p, text in files.items() if not p.exists()
           or p.read_text(encoding="utf-8") != text]
    if check:
        for path in bad:
            print(f"gen_swift: {path.relative_to(ROOT)} differs from the generator output")
        return 1 if bad else 0
    for path in bad:
        path.write_text(files[path], encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
