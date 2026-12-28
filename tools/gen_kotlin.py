"""Write the Kotlin wrapper over the Java package and the function table of its page.

The wrapper source is in kotlin/src/main/kotlin/com/ricemath/steam/kotlin/. The table and the
short sections are in kotlin/README.md, between two marker comments. Use --check to find a
difference without a write. The tool reads java/src/main/java/com/ricemath/steam/Steam.java
and java/README.md. It uses the Python standard library only.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/steam/Steam.java"
JAVA_PAGE = ROOT / "java/README.md"
PAGE = ROOT / "kotlin/README.md"
OUT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/steam/kotlin"
OUT_FILE = OUT_DIR / "Steam.kt"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
HEADER = "// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java package.\n"

TYPES = {
    "double": "Double",
    "float": "Float",
    "long": "Long",
    "int": "Int",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "double[][]": "Array<DoubleArray>",
    "UncertainResult[]": "Array<UncertainResult>",
}
UNITS = {
    "p": "MPa",
    "t": "K",
    "rho": "kg/m³",
    "h": "kJ/kg",
    "s": "kJ/(kg K)",
    "x": "no unit",
    "v": "m³/kg",
    "wavelength": "µm",
}
RESULT_UNIT = re.compile(
    r"\bin (MPa/K|K/MPa|MPa|kJ/\(kg K\)|kJ/kg|kg/m³|W/\(m K\)|N/m|Pa s|m³/kg|K)\b",
)
COEFF = "`DoubleArray` or `FloatArray` (alpha 1/K, kappa 1/MPa, mu K/MPa)"
CONDUCT = "`Double` or `Float`, W/(m K)"
PKW = "`Double` or `Float`, no unit"
PROPERTY_IN = "`output`, `input1`, `value1`, `input2`, `value2` (each value in the unit of its input)"
OVERRIDES = {
    "libraryFileName": ("none", "`String`, the file name of the C library, no unit"),
    "bulk": ("`name`, `columns` (units of the function)", "`BulkResult`, units of the function"),
    "bulkStats": ("`name`, `options`, `columns` (units of the function)",
                  "`BulkStatsResult`, units of the function"),
    "bulkCalls": ("none", "`Long`, a count with no unit"),
    "version": ("none", "`String`, the version text, no unit"),
    "thermalConductivityBackground": (None, CONDUCT),
    "thermalConductivity": (None, CONDUCT),
    "thermalConductivityRhoT": (None, CONDUCT),
    "region5ThermalCoefficients": (None, COEFF),
    "thermalCoefficientsPt": (None, COEFF),
    "ionizationPkw": (None, PKW),
    "ionizationPkwPt": (None, PKW),
    "ionizationPkwSaturatedLiquid": (None, PKW),
    "neutralPh": (None, PKW),
    "property": (PROPERTY_IN, "`Double` or `Float`, the unit of the state fields"),
    "propertyText": (PROPERTY_IN, "`Double` or `Float`, the unit of the state fields"),
    "wetPropertiesPx": (None, "`DoubleArray` or `FloatArray` (v m³/kg, u kJ/kg, h kJ/kg, "
                              "s kJ/(kg K))"),
}
METHOD = re.compile(
    r"(?:/\*\*(?P<doc>(?:(?!\*/).)*)\*/\s*)?"
    r"public static (?P<ret>[\w\[\]]+) (?P<name>\w+)\((?P<params>[^)]*)\)\s*\{",
    re.DOTALL,
)


class Param(NamedTuple):
    """One parameter of a Java method."""

    jtype: str
    name: str


class Method(NamedTuple):
    """One public static method of the Java class."""

    name: str
    ret: str
    params: tuple[Param, ...]
    doc: str


def ktype(jtype: str) -> str:
    """Return the Kotlin type of a Java type."""
    return TYPES.get(jtype, jtype)


def parse_params(text: str) -> tuple[Param, ...]:
    """Split the parameter list of a Java method."""
    parts = [x.strip() for x in text.replace("\n", " ").split(",") if x.strip()]
    found = []
    for part in parts:
        words = part.rsplit(" ", 1)
        found.append(Param(words[0].strip(), words[1]))
    return tuple(found)


def parse_java(text: str) -> list[Method]:
    """Return the public static methods of Steam.java, in file order."""
    methods = []
    for m in METHOD.finditer(text):
        doc = m.group("doc") or ""
        params = parse_params(m.group("params"))
        methods.append(Method(m.group("name"), m.group("ret"), params, doc))
    return methods


def kdoc(doc: str, indent: str = "") -> str:
    """Turn a Javadoc body into a KDoc comment."""
    lines = []
    for raw in doc.split("\n"):
        line = raw.strip().lstrip("*").strip()
        line = re.sub(r"\{@(?:code|link)\s+#?([^}]*)\}", r"`\1`", line)
        line = line.replace("<p>", "").replace("@throws", "@throws")
        lines.append(line)
    while lines and not lines[0]:
        lines.pop(0)
    while lines and not lines[-1]:
        lines.pop()
    body = "\n".join(f"{indent} * {x}".rstrip() for x in lines)
    return f"{indent}/**\n{body}\n{indent} */\n"


def param_text(p: Param) -> str:
    """Return one Kotlin parameter."""
    if p.jtype.endswith("..."):
        return f"vararg {p.name}: {ktype(p.jtype[:-3])}"
    return f"{p.name}: {ktype(p.jtype)}"


def arg_text(p: Param) -> str:
    """Return the call argument for one parameter."""
    return f"*{p.name}" if p.jtype.endswith("...") else p.name


def has_corr(method: Method) -> bool:
    """Tell whether the method takes a correlation matrix last."""
    return bool(method.params) and method.params[-1].name == "corr"


def group(methods: list[Method]) -> list[list[Method]]:
    """Join a Measured method with its form that has a correlation matrix."""
    out: list[list[Method]] = []
    index: dict[tuple[str, tuple[str, ...]], int] = {}
    for m in methods:
        base = m.params[:-1] if has_corr(m) else m.params
        key = (m.name, tuple(p.jtype for p in base))
        if key in index:
            out[index[key]].append(m)
        else:
            index[key] = len(out)
            out.append([m])
    return out


def render_one(members: list[Method]) -> str:
    """Return the Kotlin function for one method, or for a pair with a correlation matrix."""
    plain = members[0]
    withcorr = members[-1] if has_corr(members[-1]) else None
    base = plain.params[:-1] if has_corr(plain) else plain.params
    decl = [param_text(p) for p in base]
    args = ", ".join(arg_text(p) for p in base)
    if withcorr is not None:
        decl.append("corr: Array<DoubleArray>? = null")
    head = f"fun {plain.name}({', '.join(decl)}): {ktype(plain.ret)}"
    call = f"JavaSteam.{plain.name}({args})"
    if withcorr is None:
        return f"{kdoc(plain.doc)}{head} =\n    {call}\n"
    other = f"JavaSteam.{plain.name}({args}, corr)"
    extra = "\n * @param corr the correlation matrix of the inputs, or null for none\n"
    doc = plain.doc.rstrip() + extra
    return f"{kdoc(doc)}{head} =\n    if (corr == null) {call} else {other}\n"


OPTIONS = """
/**
 * Makes the options of [bulkStats]. A value with nothing set asks for no statistics.
 *
 * @param summary true to ask for the summary
 * @param limits up to 16 limits, or null
 * @param histogram the histogram shape, or null
 * @param groups one group number (0 to 63) for each row of the whole table, or null
 * @param values false to leave the result columns out
 * @param column the result column of the statistics
 * @param firstRow the row number of the first row of this call
 * @return the options
 */
fun bulkOptions(
    summary: Boolean = false,
    limits: DoubleArray? = null,
    histogram: BulkStatistics.HistogramSpec? = null,
    groups: IntArray? = null,
    values: Boolean = true,
    column: Int = 0,
    firstRow: Long = 0L,
): BulkStatistics.Options =
    BulkStatistics.Options(summary, limits, histogram, groups, values, column, firstRow)
"""


def wrapper_source(methods: list[Method]) -> str:
    """Return the text of Steam.kt."""
    head = (
        HEADER
        + '@file:JvmName("SteamFunctions")\n\n'
        + "package com.ricemath.steam.kotlin\n\n"
        + "import com.ricemath.steam.BulkResult\nimport com.ricemath.steam.BulkStatistics\n"
        + "import com.ricemath.steam.BulkStatsResult\nimport com.ricemath.steam.Measured\n"
        + "import com.ricemath.steam.Region\nimport com.ricemath.steam.State\n"
        + "import com.ricemath.steam.StateF32\nimport com.ricemath.steam.UncertainResult\n"
        + "import com.ricemath.steam.UncertainState\n"
        + "import com.ricemath.steam.Steam as JavaSteam\n\n"
    )
    return head + "\n".join(render_one(g) for g in group(methods)) + OPTIONS


def sections_of(text: str) -> list[tuple[str, str]]:
    """Return (header, plain words paragraph) for each function section of the Java page."""
    start = text.index("\n## Functions")
    stop = text.index("\n## Errors")
    parts = re.split(r"^### (.*)$", text[start:stop], flags=re.MULTILINE)
    found = []
    for i in range(1, len(parts), 2):
        at = parts[i + 1].find("- **In plain words:**")
        if at >= 0:
            para = parts[i + 1][at:].split("\n\n", 1)[0].strip()
            found.append((parts[i], para.replace("- **In plain words:**", "**In plain words:**")))
    return found


def result_unit(name: str, java_text: str, ret: str) -> str:
    """Return the unit text of the result of a function."""
    if ret in {"State", "StateF32"}:
        return "fields with the units listed above the table"
    if ret == "Region":
        return "no unit"
    secs = re.split(r"^### ", java_text, flags=re.MULTILINE)
    for sec in secs:
        if sec.startswith(f"`{name}`"):
            line = next((x for x in sec.split("\n") if x.startswith("- **Result:**")), "")
            found = RESULT_UNIT.search(line)
            if found:
                return found.group(1)
            if "no unit" in line or "without unit" in line:
                return "no unit"
    return "see the section"


def table_row(members: list[Method], java_text: str) -> str:
    """Return the table row of one function name."""
    first = members[0]
    ins = ", ".join(f"`{p.name}` {UNITS.get(p.name, 'no unit')}" for p in first.params
                    if p.name != "corr" and p.jtype in {"double", "float"})
    forms = sorted({ktype(m.ret) for m in members})
    measured = any(p.jtype == "Measured" for m in members for p in m.params)
    also = " and `Measured` form" if measured else ""
    if not ins:
        ins = ", ".join(f"`{p.name}`" for p in first.params) or "none"
    unit = result_unit(first.name, java_text, first.ret)
    result = f"{' or '.join(f'`{f}`' for f in forms)}, {unit}"
    over = OVERRIDES.get(first.name)
    if over is not None:
        ins = over[0] or ins
        result = over[1]
        also = also if over[0] is None else ""
    return f"| `{first.name}` | {ins}{also} | {result} |"


def page_block(methods: list[Method], java_text: str) -> str:
    """Return the table and the short sections that go between the markers."""
    by_name: dict[str, list[Method]] = {}
    for m in methods:
        by_name.setdefault(m.name, []).append(m)
    rows = ["| Function | Inputs with units | Result with unit |", "|---|---|---|"]
    rows += [table_row(v, java_text) for v in by_name.values()]
    rows.append("| `bulkOptions` | `summary`, `limits`, `histogram`, `groups`, `values`, "
                "`column`, `firstRow` (no unit) | `BulkStatistics.Options`, no unit |")
    out = [BEGIN, "", *rows, ""]
    for header, para in sections_of(java_text):
        out += [f"### {header}", "", para, ""]
    out.append(END)
    return "\n".join(out)


def new_page(page: str, block: str) -> str:
    """Put the block between the markers of the page."""
    if BEGIN not in page or END not in page:
        message = "kotlin/README.md has no function markers"
        raise SystemExit(message)
    head, rest = page.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return head + block + tail


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    java_text = JAVA_PAGE.read_text(encoding="utf-8")
    methods = parse_java(JAVA.read_text(encoding="utf-8"))
    wanted = {
        OUT_FILE: wrapper_source(methods),
        PAGE: new_page(PAGE.read_text(encoding="utf-8"), page_block(methods, java_text)),
    }
    bad = 0
    for path, text in wanted.items():
        have = path.read_text(encoding="utf-8") if path.exists() else None
        if have == text:
            continue
        if "--check" in argv:
            print(f"gen_kotlin: {path.relative_to(ROOT)} differs from the generator output")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
