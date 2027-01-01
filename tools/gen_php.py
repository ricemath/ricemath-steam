"""Make the PHP declarations, the generated wrapper classes and the function table of the page.

Usage: python3 -I tools/gen_php.py [--check]
Reads capi/include/*.h, php/not-in-this-package.tsv and docs/pages/functions.md.
Writes php/src/declarations.h, Steam.php, Uncertain.php, State.php, WholeState.php,
StateMeasured.php and the text between the markers of php/README.md.
With --check it writes nothing and exits 1 when a file differs.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("ricemath_steam.h", "ricemath_steam_bulk.h", "ricemath_steam_uncertain.h")
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h"
PLAIN = "**In plain words:**"
HAND = {
    "rm_steam_error_kind", "rm_steam_error_kind_name", "rm_steam_version", "rm_steam_note_text",
    "rm_steam_function_id", "rm_steam_function_count", "rm_steam_function_shape",
    "rm_steam_call_batch", "rm_steam_call_batch_stats", "rm_steam_summary_merge",
    "rm_steam_stats_merge",
}
STRUCT_CLASS = {
    "rm_steam_state": "State",
    "rm_steam_whole_state": "WholeState",
    "rm_steam_state_measured": "StateMeasured",
}
NESTED = {
    "rm_steam_state": "State", "rm_steam_state_f32": "State",
    "rm_measured_out": "Measured", "rm_measured_out_f32": "Measured",
}
UNIT_IN = {
    "p": "MPa", "t": "K", "rho": "kg/m³", "v": "m³/kg", "h": "kJ/kg", "s": "kJ/(kg K)",
    "x": "none", "wavelength": "µm",
}
STATE_TEXT = (
    "State: p MPa, t K, rho kg/m³, v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K), "
    "cp kJ/(kg K), cv kJ/(kg K), w m/s"
)
UNIT_OUT = {
    "saturation_pressure": "MPa", "saturation_temperature": "K", "b23_pressure": "MPa",
    "b23_temperature": "K", "surface_tension": "N/m", "viscosity": "Pa s",
    "thermal_conductivity_background": "W/(m K)", "thermal_conductivity": "W/(m K)",
    "thermal_conductivity_rho_t": "W/(m K)", "dielectric_constant": "none",
    "refractive_index": "none", "saturation_pressure_slope": "MPa/K",
    "saturation_temperature_slope": "K/MPa", "vaporization_enthalpy": "kJ/kg",
    "quality_ph": "none", "quality_ps": "none", "ionization_pkw": "none",
    "ionization_pkw_pt": "none", "ionization_pkw_saturated_liquid": "none", "neutral_ph": "none",
    "region_of": "Region code",
    "property": "unit of the output asked for", "property_text": "unit of the output asked for",
    "pressures_ts": "list of 2 pressures, MPa",
    "region5_thermal_coefficients": "list [alpha 1/K, kappa 1/MPa, mu K/MPa]",
    "thermal_coefficients_pt": "list [alpha 1/K, kappa 1/MPa, mu K/MPa]",
    "wet_properties_px": "list [v m³/kg, u kJ/kg, h kJ/kg, s kJ/(kg K)]",
    "steam_state": "WholeState (a State and the saturation data)",
}
HAND_ROWS = {
    "rm_steam_error_kind": ("Native::errorKind(status)", "status code", "kind number"),
    "rm_steam_error_kind_name": ("Native::errorKindName(status)", "status code", "kind name"),
    "rm_steam_version": ("Steam::version()", "none", "version text"),
    "rm_steam_note_text": ("Native::noteText(note)", "note code", "note text"),
    "rm_steam_function_id": ("Bulk::functionId(name)", "name", "id, or -4 unknown"),
    "rm_steam_function_count": ("Bulk::functionCount()", "none", "number of functions"),
    "rm_steam_function_shape": ("Bulk::functionShape(id)", "id", "[inputs, results]"),
    "rm_steam_call_batch": (
        "Bulk::callBatch(name, columns)", "columns of numbers, one per input", "result columns"),
}


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    count: int = 0


@dataclass
class Func:
    """One C function."""

    name: str
    ret: str
    params: list[Param]

    @property
    def stem(self) -> str:
        """Return the name without the prefix."""
        return self.name.removeprefix("rm_steam_")


def read(path: Path) -> str:
    """Return the text of a file."""
    return path.read_text(encoding="utf-8")


def strip_header(text: str) -> str:
    """Remove comments and preprocessor lines from a header."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    return "\n".join(x for x in text.split("\n") if not x.lstrip().startswith("#"))


def parse_param(text: str) -> Param:
    """Parse one parameter."""
    text = " ".join(text.split())
    arr = re.fullmatch(r"(.+?)\s*\(\*(\w+)\)\[(\d+)\]", text)
    if arr:
        return Param(arr[1].strip(), arr[2], int(arr[3]))
    plain = re.fullmatch(r"(.+?)\s*(\w+)", text)
    if plain is None:
        message = f"gen_php: cannot parse parameter: {text}"
        raise SystemExit(message)
    return Param(plain[1].strip(), plain[2])


def parse_headers() -> tuple[list[str], list[Func]]:
    """Return the struct typedefs (one time each) and the functions."""
    typedefs: dict[str, str] = {}
    funcs: list[Func] = []
    for name in HEADERS:
        text = strip_header(read(ROOT / "capi/include" / name))
        for m in re.finditer(r"typedef struct[^{]*\{.*?\}\s*(\w+);", text, flags=re.DOTALL):
            typedefs.setdefault(m[1], " ".join(m[0].split()))
        rest = re.sub(r"typedef struct[^{]*\{.*?\}\s*\w+;", "", text, flags=re.DOTALL)
        for m in re.finditer(r"([\w ]+?\s*\*?)\s*(rm_steam_\w+)\s*\(([^;{}]*)\)\s*;", rest):
            args = m[3].strip()
            params = [] if args == "void" else [parse_param(x) for x in args.split(",")]
            funcs.append(Func(m[2], " ".join(m[1].split()), params))
    return list(typedefs.values()), funcs


def prototype(func: Func) -> str:
    """Return the C prototype on one line."""
    parts = [
        f"{p.ctype} (*{p.name})[{p.count}]" if p.count else f"{p.ctype} {p.name}"
        for p in func.params
    ]
    ret = func.ret if func.ret.endswith("*") else func.ret + " "
    return f"{ret}{func.name}({', '.join(parts) or 'void'});"


def camel(stem: str) -> str:
    """Turn a snake_case name into camelCase."""
    first, *rest = stem.split("_")
    return first + "".join(x[:1].upper() + x[1:] for x in rest)


def base_type(ctype: str) -> str:
    """Return the C type without a star."""
    return ctype.replace("*", "").replace("const", "").strip()


def php_type(ctype: str) -> str:
    """Return the PHP type for a scalar C parameter."""
    base = base_type(ctype)
    if "*" in ctype and base == "char":
        return "string"
    if base in {"double", "float"}:
        return "float"
    return "int" if base == "int32_t" else "Measured"


def holder(func: Func) -> tuple[str, str, Param]:
    """Return the PHP result type, the C holder type and the out parameter."""
    out = func.params[-2]
    base = base_type(out.ctype)
    if out.count:
        kind = "list"
    elif base in STRUCT_CLASS or base.removesuffix("_f32") in STRUCT_CLASS:
        kind = STRUCT_CLASS.get(base, STRUCT_CLASS.get(base.removesuffix("_f32"), ""))
    elif base in NESTED:
        kind = NESTED[base]
    else:
        kind = "int" if base == "int32_t" else "float"
    return kind, base, out


def convert(kind: str, out: Param, name: str) -> str:
    """Return the PHP expression that turns the out holder into the result."""
    base = base_type(out.ctype)
    if out.count and base.startswith("rm_measured"):
        return f"Native::measureds($out, {out.count})"
    if out.count:
        return f"Native::floats($out, {out.count})"
    if kind in {"State", "WholeState", "StateMeasured", "Measured"}:
        return f"{kind}::fromC($out)"
    if kind == "int":
        return "Region::from($out[0])" if name == "region_of" else "$out[0]"
    return "(float) $out[0]"


def method_lines(func: Func, name: str, *, uncertain: bool) -> list[str]:
    """Return the PHP lines of one generated method."""
    kind, base, out = holder(func)
    args = func.params[:-2]
    sig = ", ".join(f"{php_type(a.ctype)} ${a.name}" for a in args)
    ret = "Region" if func.stem == "region_of" else kind
    if kind == "list":
        ret = "array"
    if func.stem == "region_of":
        kind = "int"
    lines = [f"    public static function {name}({sig}): {ret}", "    {"]
    lines.append("        $ffi = Native::ffi();")
    if out.count:
        lines.append(f"        $out = $ffi->new('{base}[{out.count}]');")
    elif kind in {"int", "float"}:
        lines.append(f"        $out = $ffi->new('{base}[1]');")
    else:
        lines.append(f"        $out = $ffi->new('{base}');")
    lines.append("        $detail = $ffi->new('rm_steam_error_detail');")
    ctype = "rm_measured_f32" if func.stem.endswith("_f32_u") else "rm_measured"
    call_args = [f"${a.name}->toC('{ctype}')" if uncertain else f"${a.name}" for a in args]
    pointer = "$out" if kind in {"int", "float"} and not out.count else "\\FFI::addr($out)"
    call_args += [pointer, "\\FFI::addr($detail)"]
    lines.extend((
        f"        $status = $ffi->{func.name}({', '.join(call_args)});",
        "        Native::check($status, $detail);",
    ))
    lines.extend((
        f"        return {convert(kind, out, func.stem.removesuffix('_u'))};",
        "    }",
    ))
    return lines


def class_file(name: str, doc: str, body: list[str]) -> str:
    """Return a PHP source file with one final class."""
    head = ["<?php", BANNER, "", "declare(strict_types=1);", "", "namespace RiceMath\\Steam;", "",
            "/**", f" * {doc}", " */", f"final class {name}", "{"]
    return "\n".join([*head, *body, "}", ""])


def generic_funcs(funcs: list[Func]) -> list[Func]:
    """Return the functions with the pattern (inputs, out, detail)."""
    return [
        f for f in funcs
        if f.name not in HAND and not f.stem.endswith(("_ratio", "_i64", "_propagate"))
        and not f.stem.endswith("_propagate_f32")
        and len(f.params) >= 2 and [p.name for p in f.params[-2:]] == ["out", "detail"]
    ]


def steam_source(funcs: list[Func]) -> str:
    """Make Steam.php."""
    body: list[str] = ["    public static function version(): string", "    {",
                       "        return Native::version();", "    }", ""]
    for f in generic_funcs(funcs):
        if f.stem.endswith("_u") or f.stem.endswith("_u_f32"):
            continue
        body += [*method_lines(f, camel(f.stem), uncertain=False), ""]
    doc = "Every plain function of the C library; the F32 forms round each result to float."
    return class_file("Steam", doc, body[:-1])


def uncertain_source(funcs: list[Func]) -> str:
    """Make Uncertain.php."""
    body: list[str] = []
    by_name = {f.stem: f for f in funcs}
    for f in generic_funcs(funcs):
        if f.stem.endswith("_u"):
            body += [*method_lines(f, camel(f.stem.removesuffix("_u")), uncertain=True), ""]
    for f in funcs:
        if f.stem.endswith(("_propagate", "_propagate_f32")):
            body += [*propagate_lines(f, by_name), ""]
    doc = "Every function with a standard deviation (the _u and _propagate calls)."
    return class_file("Uncertain", doc, body[:-1])


def counts(f: Func, by_name: dict[str, Func]) -> tuple[int, int]:
    """Return the number of inputs and results of a propagate function."""
    twin = f.stem.replace("_propagate_f32", "_f32_u").replace("_propagate", "_u")
    unc = by_name[twin]
    _, base, out = holder(unc)
    results = out.count or (10 if base.startswith("rm_steam_state_measured") else 1)
    return len(unc.params) - 2, results


def propagate_lines(f: Func, by_name: dict[str, Func]) -> list[str]:
    """Return the PHP lines of a propagate method."""
    inputs, results = counts(f, by_name)
    name = camel(f.stem)
    return [
        "    /**",
        "     * @param list<float> $value the inputs",
        "     * @param list<float> $stdDev the standard deviation of each input",
        "     * @param list<list<float>>|null $corr correlation matrix, null for identity",
        "     */",
        f"    public static function {name}(array $value, array $stdDev,",
        "        ?array $corr = null, bool $gradient = false): Propagation",
        "    {",
        f"        return Native::propagate('{f.name}', {inputs}, {results},",
        "            $value, $stdDev, $corr, $gradient);",
        "    }",
    ]


def struct_fields(text: str, name: str) -> list[tuple[str, str]]:
    """Return (ctype, field) pairs of the struct typedef called name."""
    m = re.search(r"\{(.*)\}\s*" + name + ";", text)
    if m is None:
        message = f"struct {name} not found"
        raise ValueError(message)
    fields = []
    for raw in m[1].split(";"):
        item = raw.strip()
        if not item:
            continue
        ctype, names = item.split(None, 1)
        if ctype in {"rm_measured_out", "rm_steam_state"} and "," in names:
            fields += [(ctype, x.strip()) for x in names.split(",")]
        else:
            fields.append((ctype, names.strip()))
    return fields


def struct_source(name: str, cname: str, typedefs: list[str]) -> str:
    """Make the readonly class of a C struct."""
    text = next(t for t in typedefs if t.endswith(f"}} {cname};"))
    fields = [(c, n) for c, n in struct_fields(text, cname) if not n.startswith("has_")]
    optional = {n for _, n in struct_fields(text, cname) if n.startswith("has_")}
    params, conv = [], []
    for ctype, field in fields:
        nested = NESTED.get(ctype)
        is_opt = f"has_{field}" in optional
        ptype = nested or ("int" if ctype == "int32_t" else "float")
        if field == "region":
            ptype = "Region"
        params.append(f"        public {'?' if is_opt else ''}{ptype} ${camel(field)},")
        conv.append(conv_expr(field, ptype, nested, optional=is_opt))
    head = ["<?php", BANNER, "", "declare(strict_types=1);", "", "namespace RiceMath\\Steam;", "",
            f"final readonly class {name}", "{", "    public function __construct("]
    mid = [*params, "    ) {", "    }", "",
           "    public static function fromC(\\FFI\\CData $c): self", "    {",
           "        return new self("]
    return "\n".join([*head, *mid, *[f"            {x}," for x in conv], "        );", "    }",
                     "}", ""])


def conv_expr(field: str, ptype: str, nested: str | None, *, optional: bool) -> str:
    """Return the PHP expression that reads one field of the C struct."""
    if nested:
        return f"{nested}::fromC($c->{field})"
    value = {"float": f"(float) $c->{field}", "Region": f"Region::from($c->{field})"}.get(
        ptype, f"(int) $c->{field}")
    return f"$c->has_{field} !== 0 ? {value} : null" if optional else value


def declarations(typedefs: list[str], funcs: list[Func]) -> str:
    """Make declarations.h."""
    lines = ["/* DO NOT EDIT: made by tools/gen_php.py from capi/include/*.h */"]
    lines += typedefs
    lines += [prototype(f) for f in funcs]
    return "\n".join(lines) + "\n"


def functions_md_sections() -> dict[str, str]:
    """Map a stem to its plain-words paragraph of docs/pages/functions.md."""
    text = read(ROOT / "docs/pages/functions.md")
    parts = re.split(r"^### (.*)$", text, flags=re.MULTILINE)
    out = {}
    for i in range(1, len(parts), 2):
        body = re.split(r"^#{1,2} ", parts[i + 1], flags=re.MULTILINE)[0]
        at = body.find(PLAIN)
        if at >= 0:
            out[parts[i].strip()] = body[at:].split("\n\n", 1)[0].strip()
    return out


def read_not_in(path: Path) -> dict[str, str]:
    """Read php/not-in-this-package.tsv into a dict function -> reason."""
    rows = {}
    for line in read(path).split("\n"):
        if line and not line.startswith("#"):
            name, reason = line.split("\t", 1)
            rows[name] = reason
    return rows


def inputs_text(f: Func) -> str:
    """Return the inputs with their units."""
    args = f.params[:-2] if f.params[-2:] and f.params[-1].name == "detail" else f.params
    parts = []
    for a in args:
        if php_type(a.ctype) == "string":
            parts.append(f"{a.name} text")
        elif php_type(a.ctype) == "int":
            parts.append(f"{a.name} code")
        else:
            parts.append(f"{a.name} {UNIT_IN.get(a.name, 'MPa' if 'value' in a.name else '')}")
    return ", ".join(x.strip() for x in parts) or "none"


def result_text(f: Func) -> str:
    """Return the result and its unit."""
    kind, base, _ = holder(f)
    stem = f.stem.removesuffix("_f32")
    if stem in UNIT_OUT:
        return UNIT_OUT[stem]
    if kind == "State":
        return STATE_TEXT
    return "State" if base.startswith("rm_steam_state") else kind


def table(funcs: list[Func], not_in: dict[str, str]) -> list[str]:
    """Return the Markdown table of all functions."""
    rows = ["| Function | Inputs and units | Result and unit | Other forms |", "|---|---|---|---|"]
    names = {f.stem for f in funcs}
    for f in generic_funcs(funcs):
        if f.stem.endswith(("_f32", "_u")):
            continue
        forms = [f"`Steam::{camel(f.stem)}F32`"] if f"{f.stem}_f32" in names else []
        if f"{f.stem}_u" in names:
            forms.extend((f"`Uncertain::{camel(f.stem)}`", f"`Uncertain::{camel(f.stem)}F32`"))
        if f"{f.stem}_propagate" in names:
            forms.append(f"`Uncertain::{camel(f.stem)}Propagate`")
        rows.append(f"| `Steam::{camel(f.stem)}` | {inputs_text(f)} | {result_text(f)} | "
                    f"{', '.join(forms) or 'none'} |")
    for f in funcs:
        if f.name in HAND_ROWS:
            call, ins, res = HAND_ROWS[f.name]
            rows.append(f"| `{call}` (C: `{f.name}`) | {ins} | {res} | none |")
        elif f.name in not_in:
            rows.append(f"| `{f.name}` | not in this package | {not_in[f.name]} | none |")
    return rows


def page_sections(funcs: list[Func]) -> list[str]:
    """Return the section for each function that docs/pages/functions.md describes."""
    paras = functions_md_sections()
    names = {f.stem for f in funcs}
    out = []
    for stem, para in paras.items():
        if stem in names:
            out += [f"### `{camel(stem)}`", "", para, "",
                    f"Call: `Steam::{camel(stem)}`; see the table above for inputs and units.", ""]
    skipped = [s for s in paras if s not in names]
    out.append("Not in this language: " + ", ".join(skipped))
    return out


def page_text(funcs: list[Func], not_in: dict[str, str]) -> str:
    """Return the text between the markers of the page."""
    rows = table(funcs, not_in)
    return "\n".join([BEGIN, "", *rows, "", *page_sections(funcs), "", END])


def update_page(page: str, middle: str) -> str:
    """Replace the text between the markers."""
    start, stop = page.index(BEGIN), page.index(END) + len(END)
    return page[:start] + middle + page[stop:]


def outputs(funcs: list[Func], typedefs: list[str], not_in: dict[str, str]) -> dict[str, str]:
    """Return the path and text of each generated file."""
    result = {
        "php/src/declarations.h": declarations(typedefs, funcs),
        "php/src/Steam.php": steam_source(funcs),
        "php/src/Uncertain.php": uncertain_source(funcs),
    }
    for cname, name in STRUCT_CLASS.items():
        result[f"php/src/{name}.php"] = struct_source(name, cname, typedefs)
    page = ROOT / "php/README.md"
    result["php/README.md"] = update_page(read(page), page_text(funcs, not_in))
    return result


def main(argv: list[str]) -> int:
    """Write the generated files, or compare them with --check."""
    typedefs, funcs = parse_headers()
    not_in = read_not_in(ROOT / "php/not-in-this-package.tsv")
    stale = []
    for rel, text in outputs(funcs, typedefs, not_in).items():
        path = ROOT / rel
        if "--check" in argv:
            if not path.is_file() or read(path) != text:
                stale.append(rel)
        else:
            path.write_text(text, encoding="utf-8")
    for rel in stale:
        sys.stderr.write(f"gen_php: {rel} differs; run python3 -I tools/gen_php.py\n")
    return 1 if stale else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
