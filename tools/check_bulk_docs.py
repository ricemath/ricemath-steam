"""Gate check of the bulk documents (standard library only).

Run: python3 -I tools/check_bulk_docs.py [root]            the static checks
     PYTHONPATH=python RICEMATH_STEAM_LIB=<lib> python3 tools/check_bulk_docs.py --examples
     python3 -I tools/check_bulk_docs.py --write-sources    write the Sources lines of the page

1. `docs/bulk-facts.json` equals the code: number of functions of the table, languages that have a
   bulk call, measured rows with function name and row count, no machine name.
2. Each function of the table has a "Sources" line in `docs/pages/functions.md` that matches the
   citations of its spec (or says that the source is not yet read).
3. `docs/benchmarks.md`, README.md, the user pages and CHANGELOG.md name the bulk call and link to
   `docs/guide/bulk-data.md`.
4. `--examples`: each python block of the guide that has a text block after it runs and prints it.
"""

import contextlib
import importlib.util
import io
import json
import pathlib
import re
import runpy
import sys
import tempfile
import types


def load_check_bulk() -> types.ModuleType:
    """Load tools/check_bulk.py (the script folder is not on the path in isolated mode)."""
    path = pathlib.Path(__file__).resolve().parent / "check_bulk.py"
    spec = importlib.util.spec_from_file_location("check_bulk", path)
    module = importlib.util.module_from_spec(spec)  # type: ignore[arg-type]
    spec.loader.exec_module(module)  # type: ignore[union-attr]
    return module


check_bulk = load_check_bulk()

LANGUAGES = (
    ("rust", "src/bulk.rs", "pub fn call_batch("),
    ("c", "capi/include/ricemath_steam_bulk.h", "rm_steam_call_batch("),
    ("python", "python/pyrmathsteam/_bulk.py", "def call_batch("),
    ("r", "r/R/steam.R", "steam_bulk <- function("),
    (
        "matlab",
        "matlab/src/ricemath_steam_bulk.m",
        "function [outs, status, stats] = ricemath_steam_bulk(",
    ),
    ("fortran", "fortran/src/ricemath_steam.f90", "function steam_bulk("),
    ("go", "go/cgo/bulk.go", "func Bulk("),
    ("javascript", "wasm/js/steam.js", "const bulk = ("),
    ("java", "java/src/main/java/com/ricemath/steam/Steam.java", "public static BulkResult bulk("),
    ("csharp", "csharp/src/Bulk.cs", "public static BulkResult Bulk("),
)
USER_DOCS = (
    "README.md",
    "python/README.md",
    "docs/c-api.md",
    "docs/python.md",
    "CHANGELOG.md",
)
LANGUAGE_DOCS = (
    ("r/README.md", "steam_bulk"),
    ("docs/matlab.md", "ricemath_steam_bulk"),
    ("fortran/README.md", "steam_bulk"),
    ("docs/go.md", "steamcgo.Bulk"),
    ("docs/wasm.md", "steam.bulk"),
    ("java/README.md", "Steam.bulk"),
    ("csharp/README.md", "Steam.Bulk"),
)
GUIDE_TABS = ("R", "MATLAB", "Fortran", "Go", "JavaScript", "Java", "C#")
BENCH_COLUMNS = ("python_loop_ns", "python_bulk_ns", "rust_loop_ns", "rust_bulk_ns")
MARK = "**Sources:**"
NOT_READ = "The source is not yet read."


def languages(root: pathlib.Path) -> list[str]:
    """Return the languages whose files have the bulk call."""
    return [
        name
        for name, path, symbol in LANGUAGES
        if symbol in (root / path).read_text(encoding="utf-8")
    ]


def citations(root: pathlib.Path) -> dict[str, list[tuple[str, str, str]]]:
    """Map each function of a spec to its (source, locator, read) citations."""
    result: dict[str, list[tuple[str, str, str]]] = {}
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        names = re.search(r"^functions: \[([^\]]*)\]", text, re.MULTILINE)
        block = re.search(r"^citations:\n((?:[ \t].*\n|\n)*)", text, re.MULTILINE)
        if not names or not block:
            continue
        found = []
        for entry in re.split(r"^  - source:", block.group(1), flags=re.MULTILINE)[1:]:
            source = entry.split("\n", 1)[0].strip().strip('"')
            fields = dict(re.findall(r"^    (locator|read): *(.*)$", entry, re.MULTILINE))
            found.append(
                (
                    source,
                    fields.get("locator", "missing").strip('"'),
                    fields.get("read", "none"),
                )
            )
        for name in names.group(1).split(","):
            result[name.strip()] = found
    return result


def sources_line(root: pathlib.Path, name: str) -> str:
    """Return the text of the Sources line of a function."""
    found = citations(root).get(name)
    if not found:
        return f"{MARK} none is listed yet. {NOT_READ}"
    parts = [f"{s} (locator: {loc}; read: {rd})" for s, loc, rd in found]
    line = f"{MARK} " + " | ".join(parts)
    if any(rd == "none" for _, _, rd in found):
        line += f" {NOT_READ}"
    return line


def page_lines(text: str) -> dict[str, str]:
    """Map each function name to its Sources line on the page."""
    found: dict[str, str] = {}
    current = ""
    for line in text.splitlines():
        head = re.match(r"^### (\w+)$", line)
        bullet = re.match(r"^- `(\w+)`: (\*\*Sources:\*\*.*)$", line)
        if head:
            current = head.group(1)
        elif bullet:
            found[bullet.group(1)] = bullet.group(2)
        elif line.startswith(MARK) and current:
            found[current] = line
    return found


def facts_faults(root: pathlib.Path, names: list[str]) -> list[str]:
    """Return the faults of docs/bulk-facts.json."""
    facts = json.loads((root / "docs/bulk-facts.json").read_text(encoding="utf-8"))
    faults: list[str] = []
    if facts.get("functions_with_bulk_call") != len(names):
        faults.append(
            f"bulk-facts.json: functions_with_bulk_call {facts.get('functions_with_bulk_call')}"
            f" differs from the table ({len(names)})"
        )
    if facts.get("languages") != languages(root):
        faults.append(
            f"bulk-facts.json: languages {facts.get('languages')} differ from the code"
            f" ({languages(root)})"
        )
    rows = facts.get("measurements", [])
    if not rows:
        faults.append("bulk-facts.json: no measurements")
    for row in rows:
        if row.get("function") not in names or not isinstance(row.get("rows"), int):
            faults.append(f"bulk-facts.json: bad measurement {row}")
        faults.extend(
            f"bulk-facts.json: {key} is not a measured number in {row}"
            for key in BENCH_COLUMNS
            if not isinstance(row.get(key), (int, float)) or row[key] <= 0
        )
    text = json.dumps(facts).lower()
    if "machine" in text or "cpu" in text:
        faults.append("bulk-facts.json: names a machine")
    return faults


def doc_faults(root: pathlib.Path) -> list[str]:
    """Return the faults of the benchmark page and the user pages."""
    faults: list[str] = []
    bench = (root / "docs/benchmarks.md").read_text(encoding="utf-8")
    if "--bench bulk" not in bench or "tools/bench/bench_bulk.py" not in bench:
        faults.append("docs/benchmarks.md: the bulk commands are missing")
    section = bench.split("## Bulk")[-1]
    faults.extend(
        f"docs/benchmarks.md: no bulk row for {size} rows"
        for size in ("1000", "100000")
        if not re.search(rf"^\| \w+ \| {size} \|", section, re.MULTILINE)
    )
    texts = {rel: (root / rel).read_text(encoding="utf-8") for rel in USER_DOCS}
    faults.extend(
        f"{rel}: must name call_batch and link to docs/guide/bulk-data.md"
        for rel, text in texts.items()
        if "call_batch" not in text or "guide/bulk-data.md" not in text
    )
    for rel, symbol in LANGUAGE_DOCS:
        text = (root / rel).read_text(encoding="utf-8")
        if symbol not in text or "guide/bulk-data.md" not in text:
            faults.append(f"{rel}: must name {symbol} and link to docs/guide/bulk-data.md")
    guide = (root / "docs/guide/bulk-data.md").read_text(encoding="utf-8")
    faults.extend(
        f"docs/guide/bulk-data.md: no section for {tab}"
        for tab in GUIDE_TABS
        if f"## {tab}\n" not in guide
    )
    return faults


def faults_of(root: pathlib.Path) -> list[str]:
    """Return one line for each fault."""
    names = check_bulk.table(root)
    faults = facts_faults(root, names) + check_bulk.faults_of(root)
    page = page_lines((root / "docs/pages/functions.md").read_text(encoding="utf-8"))
    faults += [
        f"{name}: the Sources line of docs/pages/functions.md is missing or differs from spec/"
        for name in names
        if page.get(name) != sources_line(root, name)
    ]
    return faults + doc_faults(root)


def write_sources(root: pathlib.Path) -> None:
    """Write the Sources line of each table function into the page."""
    path = root / "docs/pages/functions.md"
    names = check_bulk.table(root)
    lines = [x for x in path.read_text(encoding="utf-8").splitlines() if not x.startswith(MARK)]
    lines = [x for x in lines if not re.match(r"^- `\w+`: \*\*Sources:\*\*", x)]
    text = "\n".join(lines).rstrip("\n") + "\n"
    heads = set(re.findall(r"^### (\w+)$", text, re.MULTILINE))
    for name in names:
        if name in heads:
            text = re.sub(
                rf"^(### {name}\n\n(?:.*\n)*?)(\n?)(\*\*How it fits:\*\*)",
                lambda m, n=name: f"{m.group(1)}{sources_line(root, n)}\n\n{m.group(3)}",
                text,
                count=1,
                flags=re.MULTILINE,
            )
    rest = [n for n in names if n not in heads]
    text += "\n## Sources of the other functions of the bulk table\n\n"
    text += "These functions have no section above. Each row of a bulk call uses the plain\n"
    text += "function of the same name.\n\n"
    text += "".join(f"- `{n}`: {sources_line(root, n)}\n" for n in rest)
    path.write_text(text, encoding="utf-8")


def examples(root: pathlib.Path) -> list[str]:
    """Run the python blocks of the guide; return one line for each fault."""
    text = (root / "docs/guide/bulk-data.md").read_text(encoding="utf-8")
    pairs = re.findall(r"```python\n(.*?)```\n\n```text\n(.*?)```", text, re.DOTALL)
    faults = [] if len(pairs) >= 5 else [f"the guide has {len(pairs)} python examples, need 5"]
    for code, want in pairs:
        out = io.StringIO()
        with tempfile.TemporaryDirectory() as folder:
            script = pathlib.Path(folder) / "example.py"
            script.write_text(code, encoding="utf-8")
            with contextlib.redirect_stdout(out):
                runpy.run_path(str(script))
        if out.getvalue() != want:
            faults.append(f"example prints {out.getvalue()!r}, the guide shows {want!r}")
    return faults


def main(argv: list[str]) -> int:
    """Run the check; return the exit code."""
    here = pathlib.Path(__file__).resolve().parent.parent
    args = [a for a in argv[1:] if not a.startswith("--")]
    root = pathlib.Path(args[0]).resolve() if args else here
    if "--write-sources" in argv:
        write_sources(root)
        return 0
    faults = examples(root) if "--examples" in argv else faults_of(root)
    for line in faults:
        sys.stdout.write(line + "\n")
    if not faults:
        sys.stdout.write("bulk documents ok\n")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
