"""Generate the MEX gateway table and the ricemath.steam wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list]
Without a flag it writes matlab/generated/. --check regenerates in memory and fails with a
diff when a file is changed or stale. --list prints the bound functions.
"""

import difflib
import re
import sys
from pathlib import Path

Func = tuple[str, list[str], str, int]  # name, inputs, kind, number of result values

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_steam.h"
UNCERTAIN_HEADER = ROOT / "capi" / "include" / "ricemath_steam_uncertain.h"
OUT = ROOT / "matlab" / "generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice"
SKIP = (
    "error_kind",
    "error_kind_name",
    "version",
    "property_text",
    "steam_state",
    "steam_state_f32",
)
CODES = ("output", "input1", "input2")
UNITS = {
    "p": "pressure in MPa",
    "t": "temperature in K",
    "rho": "density in kg/m^3",
    "h": "specific enthalpy in kJ/kg",
    "s": "specific entropy in kJ/(kg K)",
    "v": "specific volume in m^3/kg",
    "x": "vapor fraction (dimensionless)",
    "output": "property code of the result (integer 0 to 14, order of the Rust enum)",
    "input1": "property code of the first input (integer, same codes)",
    "input2": "property code of the second input (integer, same codes)",
    "value1": "first input value, in the unit of its input code",
    "value2": "second input value, in the unit of its input code",
    "wavelength": "vacuum wavelength in micrometres",
}
KINDS = "invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error"
PATTERN = r"^int32_t rm_steam_(\w+)\(([^)]*(?:\)\[\d\][^)]*)?)\);$"


def parse(text: str) -> tuple[list[Func], list[str]]:
    """Return the bound functions and the field names of the state struct."""
    fields = re.search(r"typedef struct rm_steam_state \{(.*?)\}", text)
    names = re.findall(r"double (\w+);", fields.group(1) if fields else "")
    found: list[Func] = []
    for line in text.splitlines():
        m = re.match(PATTERN, line)
        if not m or m.group(1).endswith(("_f32", "_ratio", "_i64")) or m.group(1) in SKIP:
            continue
        args = [a.strip() for a in m.group(2).split(",")]
        inputs = [
            a.split()[-1]
            for a in args
            if a.startswith(("double ", "int32_t ")) and "*" not in a
        ]
        out = next(a for a in args if " *out" in a or "(*out)" in a)
        size = re.search(r"\[(\d)\]", out)
        if "rm_steam_state" in out:
            found.append((m.group(1), inputs, "state", len(names)))
        elif size:
            found.append((m.group(1), inputs, "array", int(size.group(1))))
        else:
            found.append((m.group(1), inputs, "int" if "int32_t" in out else "scalar", 1))
    return found, names


def propagated(text: str) -> set[str]:
    """Return the names of the functions that have a _propagate export."""
    return set(re.findall(r"int32_t rm_steam_(\w+?)_propagate\s*\(", text))


def output_names(func: Func, names: list[str]) -> list[str]:
    """Return the output names of a propagated function (same as the Perl module)."""
    name, _inputs, kind, count = func
    if kind == "state":
        return names
    if name == "wet_properties_px":
        return ["v", "u", "h", "s"]
    return ["alpha", "kappa", "mu"] if count == 3 else [name]


def propagate_caller(name: str) -> str:
    """Write the C function that calls the _propagate export of one function."""
    args = "v, s, NULL, ov, os, on, og, d"
    lines = [f"static int32_t rmp_{name}(int single, const double *v, const double *s,"]
    lines += ["    double *ov, double *os, int32_t *on, double *og, rm_steam_error_detail *d)", "{"]
    lines += ["    if (single) {"]
    lines += [f"        return rm_steam_{name}_propagate_f32({args});", "    }"]
    lines += [f"    return rm_steam_{name}_propagate({args});", "}"]
    return "\n".join(lines)


def quoted_list(items: list[str]) -> str:
    """Write the items as a C initializer list of strings."""
    return ", ".join(f'"{i}"' for i in items)


def caller(func: Func, names: list[str]) -> str:
    """Write the C function that calls both exports and widens the result into doubles."""
    name, inputs, kind, count = func
    lines = [f"static int32_t rmx_{name}(int single, const double *a, double *res,"]
    lines += ["    rm_steam_error_detail *d)", "{"]
    for single in (True, False):
        suffix, ctype = ("_f32", "float") if single else ("", "double")
        args = ", ".join(
            f"(int32_t)a[{i}]" if n in CODES else f"(float)a[{i}]" if single else f"a[{i}]"
            for i, n in enumerate(inputs)
        )
        decl = {
            "state": f"rm_steam_state{suffix} o = {{0}};",
            "array": f"{ctype} o[{count}] = {{0}};",
            "int": "int32_t o = 0;",
            "scalar": f"{ctype} o = 0;",
        }[kind]
        conv = "(double)" if single or kind == "int" else ""
        if kind == "state":
            body = [f"res[{i}] = {conv}o.{f};" for i, f in enumerate(names)]
        elif kind == "array":
            body = [f"res[{i}] = {conv}o[{i}];" for i in range(count)]
        else:
            body = [f"res[0] = {conv}o;"]
        lines.append("    if (single) {" if single else "    {")
        lines += [f"        {decl}", f"        int32_t c = rm_steam_{name}{suffix}({args}, &o, d);"]
        lines.append("        if (c == 0) {")
        lines += [f"            {b}" for b in body]
        lines += ["        }", "        return c;", "    }"]
    lines += ["}"]
    return "\n".join(lines)


def table(funcs: list[Func], names: list[str], props: set[str]) -> str:
    """Write the gateway table header."""
    out = ["/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */"]
    out += ["#ifndef RICEMATH_STEAM_MEX_TABLE_H", "#define RICEMATH_STEAM_MEX_TABLE_H"]
    out += ["#include <stddef.h>", '#include "ricemath_steam.h"']
    out += ['#include "ricemath_steam_uncertain.h"', ""]
    out += ["typedef int32_t (*rmx_fn)(int, const double *, double *, rm_steam_error_detail *);"]
    out += ["typedef int32_t (*rmx_prop)(int, const double *, const double *, double *, double *,"]
    out += ["    int32_t *, double *, rm_steam_error_detail *);"]
    out += ["typedef struct rmx_entry {", "    const char *name;", "    int nin;", "    int nout;"]
    out += ["    int is_struct;", "    rmx_fn fn;", "    rmx_prop prop;"]
    out += ["    const char *const *in;", "    const char *const *out;", "} rmx_entry;", ""]
    quoted = ", ".join(f'"{n}"' for n in names)
    out += [f"static const char *const rmx_state_fields[] = {{{quoted}}};", ""]
    out += [caller(f, names) + "\n" for f in funcs]
    for f in funcs:
        out.append(f"static const char *const rmx_in_{f[0]}[] = {{{quoted_list(f[1])}}};")
        if f[0] in props:
            outs = quoted_list(output_names(f, names))
            decl = f"static const char *const rmx_out_{f[0]}[] = {{{outs}}};"
            out.extend((decl, propagate_caller(f[0]) + "\n"))
    out += ["", "static const rmx_entry rmx_table[] = {"]
    for name, inputs, kind, count in funcs:
        flag = int(kind == "state")
        extra = f"rmp_{name}, rmx_in_{name}, rmx_out_{name}" if name in props else (
            f"NULL, rmx_in_{name}, NULL")
        out.append(f'    {{"{name}", {len(inputs)}, {count}, {flag}, rmx_{name}, {extra}}},')
    out += ["};", f"#define RMX_COUNT {len(funcs)}", "#endif", ""]
    return "\n".join(out)


def wrapper(func: Func, names: list[str], props: set[str]) -> str:
    """Write the wrapper function file of one function."""
    name, inputs, kind, count = func
    outs = {
        "state": "struct with the fields " + ", ".join(names),
        "array": f"array, the input shape with a last dimension of {count}",
        "int": "IF97 region code (dimensionless)",
        "scalar": "value, the input shape",
    }[kind]
    args = ", ".join(inputs)
    lines = [f"function varargout = {name}({args})"]
    lines += [f"%{name.upper()} IF97 steam function {name} (C export rm_steam_{name})."]
    lines += [f"%   r = ricemath.steam.{name}({args})", "%"]
    lines += ["%   Inputs (real double or single arrays; scalars broadcast; single gives single):"]
    lines += [f"%     {a}  {UNITS[a]}" for a in inputs]
    if name in props:
        lines += ["%   An input may be a struct with fields value and std_dev (docs/matlab.md)."]
    lines += ["%", f"%   Output r: {outs}.", "%"]
    lines += [f"%   Errors: ricemath:steam:<kind> with kind one of {KINDS}.", "%", COPYRIGHT]
    lines += [f"    [varargout{{1:nargout}}] = ricemath_steam_call('{name}', {args});", "end", ""]
    return "\n".join(lines)


def text_wrapper() -> str:
    """Write the wrapper of property_text: the names become codes, then property is called."""
    names = [
        "temperature t", "pressure p", "enthalpy h", "entropy s", "volume", "density d",
        "internal_energy internalenergy u", "cp c", "cv o", "speed_of_sound speedofsound a",
        "quality q", "viscosity v", "thermal_conductivity conductivity l",
        "surface_tension surfacetension i", "prandtl prandtl_number",
    ]
    lines = [
        "function varargout = property_text(output, input1, value1, input2, value2)",
        "%PROPERTY_TEXT the property by name (C export rm_steam_property_text).",
        "%   r = ricemath.steam.property_text('D', 'P', 10, 'T', 700)", "%",
        "%   output, input1, input2  property names as text, case free (for example D, P, T)",
        "%     value1, value2  the values, in the SI units of the crate", "%",
        f"%   Errors: ricemath:steam:<kind> with kind one of {KINDS}.", "%", COPYRIGHT,
        "    names = {",
    ]
    lines += [f"        '{n}'" for n in names]
    lines += [
        "    };",
        "    codes = zeros(1, 3);",
        "    given = {output, input1, input2};",
        "    labels = {'output', 'input1', 'input2'};",
        "    for k = 1:3",
        "        codes(k) = -1;",
        "        word = lower(strtrim(char(given{k})));",
        "        for j = 1:numel(names)",
        "            if any(strcmp(word, strsplit(names{j}, ' ')))",
        "                codes(k) = j - 1;",
        "            end",
        "        end",
        "        if codes(k) < 0",
        "            error('ricemath:steam:invalid_input', ...",
        "                'invalid_input, argument %s: unknown property name', labels{k});",
        "        end",
        "    end",
        "    [varargout{1:nargout}] = ricemath_steam_call('property', codes(1), codes(2), ...",
        "        value1, codes(3), value2);",
        "end", "",
    ]
    return "\n".join(lines)


def version_wrapper() -> str:
    """Write the wrapper of the version function."""
    lines = [
        "function v = version()", "%VERSION version text of the C library (equals Cargo.toml).",
        "%   v = ricemath.steam.version()", "%", COPYRIGHT,
        "    v = ricemath_steam_call('version');", "end", "",
    ]
    return "\n".join(lines)


def generate() -> tuple[list[Func], dict[Path, str]]:
    """Return the bound functions and the text of every generated file."""
    funcs, names = parse(HEADER.read_text())
    props = propagated(UNCERTAIN_HEADER.read_text())
    files = {OUT / "ricemath_steam_mex_table.h": table(funcs, names, props)}
    files[OUT / "miss_hit.cfg"] = "enable: false\n"
    pkg = OUT / "+ricemath" / "+steam"
    for f in funcs:
        files[pkg / f"{f[0]}.m"] = wrapper(f, names, props)
    files[pkg / "version.m"] = version_wrapper()
    files[pkg / "property_text.m"] = text_wrapper()
    return funcs, files


def check(files: dict[Path, str]) -> int:
    """Print a diff for each changed or stale file; return 1 if there is one."""
    bad = 0
    for path, text in files.items():
        have = path.read_text() if path.exists() else ""
        if have != text:
            bad = 1
            diff = difflib.unified_diff(
                have.splitlines(keepends=True), text.splitlines(keepends=True), str(path), "new"
            )
            sys.stdout.writelines(diff)
    for path in sorted(OUT.rglob("*")) if OUT.exists() else []:
        if path.is_file() and path not in files:
            bad = 1
            print(f"stale file: {path}")
    return bad


def main(argv: list[str]) -> int:
    """Run the command given by the arguments."""
    funcs, files = generate()
    if argv == ["--list"]:
        print("\n".join(f[0] for f in funcs))
        return 0
    if argv == ["--check"]:
        return check(files)
    if argv:
        print(__doc__)
        return 2
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
