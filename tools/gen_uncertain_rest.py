"""Write scalar uncertainty forms and fixed-seed Monte Carlo tests from uncertain_rest.tsv.

Usage: python3 -I tools/gen_uncertain_rest.py [--check].
The signature parser also handles generic inputs whose result is always f64.
"""

import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEAD = "// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.\n"


def signature(module: str, name: str) -> tuple[list[tuple[str, str]], str]:
    """Read this library's scalar signatures, including mixed generic/f64 results."""
    text = (ROOT / "src" / (module.replace("::", "/") + ".rs")).read_text()
    match = re.search(
        rf"\npub fn {name}<T: Float>\s*\(([^)]*)\)\s*->\s*Result<(T|f64), Error>",
        text,
    )
    if not match:
        msg = f"{module}::{name}: unsupported scalar signature"
        raise SystemExit(msg)
    params = [tuple(p.strip().split(":", 1)) for p in match[1].split(",") if p.strip()]
    return [(p.strip(), t.strip()) for p, t in params], match[2]


def form(module: str, name: str, values: list[str], sds: list[str]) -> tuple[str, str]:
    """Render a wrapper and its Monte Carlo test for one scalar function."""
    params, result = signature(module, name)
    if not len(params) == len(values) == len(sds):
        msg = f"{name}: argument counts differ"
        raise SystemExit(msg)
    real = [p for p, t in params if t == "T"]
    args = ", ".join(f"{p}: Measured<T>" if t == "T" else f"{p}: {t}" for p, t in params)
    plain = ", ".join(f"{p}.value()" if t == "T" else p for p, t in params)
    inner = ", ".join(f"*{p}" if t == "T" else p for p, t in params)
    names = ", ".join(f'"{p}"' for p in real)
    nominal = ", ".join(f"{p}.value().to_f64()" for p in real)
    spreads = ", ".join(f"{p}.std_dev().to_f64()" for p in real)
    back = "T::from_f64(d)" if result == "T" else "d"
    example = ", ".join(f"m({v}, {d})" if d != "-" else v for v, d in zip(values, sds, strict=True))
    path = f"crate::{module}::{name}"
    src = f"""
/// [`{name}`]({path}) for independent measured inputs.
///
/// Central differences check both sides and two widths. The nominal result keeps the plain bits.
/// Precision: f64 slopes, rounded once for T; first-order propagation, without output correlations.
///
/// # Usage
/// Use the units and ranges of the plain function.
///
/// # Errors
/// The plain errors, or an unavailable result if there is no single finite slope.
///
/// # Examples
/// ```
/// use ricemath_steam::uncertain::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_steam::uncertain_rest::{name}_u({example}).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
/// [`{path}`].
pub fn {name}_u<T: Float>({args}) -> Result<Uncertain<{result}>, UncertainError> {{
    let plain_result = {path}({plain})?;
    let (spread, warning) = std_devs(
        |[{", ".join(real)}]: &[f64; {len(real)}]| {path}::<f64>({inner}).ok().map(|r| [r]),
        &[{names}], &[{nominal}], &[{spreads}],
    )?;
    let [d] = spread;
    Ok(Uncertain {{ value: plain_result, std_dev: {back}, warning }})
}}
"""
    real_indices = [i for i, (_, t) in enumerate(params) if t == "T"]
    call_args = ", ".join(f"*a{i}" if i in real_indices else v for i, v in enumerate(values))
    pattern = ", ".join(f"a{i}" for i in real_indices)
    x = ", ".join(values[i] for i in real_indices)
    u = ", ".join(sds[i] for i in real_indices)
    test = f"""
#[test]
fn {name}_u_agrees_with_monte_carlo() {{
    // Given independent inputs, when propagated, then bits and sampled spread agree.
    let r = ricemath_steam::uncertain_rest::{name}_u({example}).unwrap();
    let f = |[{pattern}]: &[f64; {len(real)}]|
        [ricemath_steam::{module}::{name}({call_args}).unwrap()];
    check("{name}", [{x}], [{u}], f, [(r.value, r.std_dev)]);
}}
"""
    return src, test


def main() -> int:
    """Write or compare both generated files after rustfmt."""
    conf = {}
    src, tests = [], []
    for line in (ROOT / "tools/uncertain_rest.tsv").read_text().splitlines():
        if line.startswith("#set "):
            _, key, value = line.split(None, 2)
            conf[key] = value
        elif line.strip() and not line.startswith("#"):
            name, raw_values, raw_sds = line.replace("{crate}", conf["crate"]).split("\t")
            parts = [[p.strip() for p in part.split(";")] for part in (raw_values, raw_sds)]
            module, function = name.rsplit("::", 1)
            values, sds = parts
            a, b = form(module, function, values, sds)
            src.append(a)
            tests.append(b)
    uses = "".join(f"use {p};\n" for p in conf.get("use", "").split())
    outputs = {
        "src/generated/uncertain_rest.rs": HEAD
        + "//! Scalar uncertainty forms generated from plain signatures.\n"
        + "use crate::Float;\nuse crate::numeric_slope::std_devs;\n"
        + "use crate::uncertain::{Measured, Uncertain, UncertainError};\n"
        + uses
        + "".join(src),
        "tests/uncertain_rest.rs": HEAD
        + "//! Fixed-seed Monte Carlo comparisons.\nmod uncertain_rest_support;\n"
        + "use uncertain_rest_support::{check, m};\n"
        + "".join(tests),
    }
    stale = []
    for name, body in outputs.items():
        final = subprocess.run(
            [
                shutil.which("rustfmt") or "/usr/bin/rustfmt",
                "--edition",
                "2024",
                "--emit",
                "stdout",
            ],
            input=body,
            capture_output=True,
            text=True,
            check=True,
        ).stdout
        path = ROOT / name
        if path.exists() and path.read_text() == final:
            continue
        stale.append(name)
        if "--check" not in sys.argv:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(final)
    print(
        f"{len(src)} forms; {', '.join(stale) or 'no file'}"
        + (" stale" if "--check" in sys.argv else " written")
    )
    return int(bool(stale) and "--check" in sys.argv)


if __name__ == "__main__":
    raise SystemExit(main())
