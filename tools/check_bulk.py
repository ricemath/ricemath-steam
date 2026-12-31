"""Gate check of the bulk function table (standard library only).

Run: python3 -I tools/check_bulk.py [root].

1. Each public function whose arguments are all `T` and whose result is `T`, `State<T>` or
   `[T; N]` (a result of real numbers) is in the table of `src/bulk.rs`; the check names each
   function that is not.
2. Each function of the table has a citation in a spec of `spec/` (a `functions:` list and a
   `citations:` list with at least one `source:`) or is named in `docs/missing-citations.txt`
   (one name per line, then an optional tab and a reason; `#` starts a comment). The list also holds
   the incomplete functions of docs/bibliography/; `tools/bibliography.py --check` keeps it exact.
"""

import pathlib
import re
import sys
import tomllib

FITS = re.compile(
    r"^pub fn (\w+)<T: Float>\(([^)]*)\)\s*->\s*Result<(T|State<T>|\[T; \d+\]),\s*Error>\s*\{",
    re.MULTILINE,
)


def table(root: pathlib.Path) -> list[str]:
    """Return the function names of the table in `src/bulk.rs`."""
    text = (root / "src/bulk.rs").read_text()
    return re.findall(r'name: "(\w+)"', text)


def fitting(root: pathlib.Path) -> set[str]:
    """Return the public functions with only `T` arguments and a real-number result."""
    names: set[str] = set()
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated number forms follow the documentation and coverage of the plain function.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        for m in FITS.finditer(path.read_text()):
            args = [a.strip() for a in m.group(2).split(",") if a.strip()]
            if all(re.fullmatch(r"\w+: T", a) for a in args):
                names.add(m.group(1))
    return names


def cited(root: pathlib.Path) -> set[str]:
    """Return the functions that a spec lists together with at least one citation."""
    done: set[str] = set()
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text()
        m = re.search(r"^functions: \[([^\]]*)\]", text, re.MULTILINE)
        has = re.search(r"^citations:\n\s+- source:", text, re.MULTILINE)
        if m and has:
            done.update(n.strip() for n in m.group(1).split(","))
    return done


def missing_list(root: pathlib.Path) -> set[str]:
    """Return the names in `docs/missing-citations.txt`."""
    path = root / "docs/missing-citations.txt"
    lines = path.read_text().splitlines() if path.exists() else []
    stripped = (line.split("#", 1)[0].split("\t", 1)[0].strip() for line in lines)
    return {name for name in stripped if name}


def registered(root: pathlib.Path) -> set[str]:
    """Return the names in docs/bibliography/functions.toml (bibliography.py keeps their gaps)."""
    path = root / "docs/bibliography/functions.toml"
    return set(tomllib.loads(path.read_text(encoding="utf-8"))) if path.exists() else set()


def faults_of(root: pathlib.Path) -> list[str]:
    """Return one line for each fault."""
    in_table = set(table(root))
    have = cited(root)
    gaps = missing_list(root)
    faults = [
        f"{name}: fits the bulk table (real inputs and results) and is not in src/bulk.rs"
        for name in sorted(fitting(root) - in_table)
    ]
    faults += [
        f"{name}: in the bulk table, no citation in spec/ and not in docs/missing-citations.txt"
        for name in sorted(in_table - have - gaps)
    ]
    faults += [
        f"{name}: has a citation in spec/ and is still in docs/missing-citations.txt"
        for name in sorted((in_table & have & gaps) - registered(root))
    ]
    return faults


def main(argv: list[str]) -> int:
    """Run the check; return the exit code."""
    here = pathlib.Path(__file__).resolve().parent.parent
    root = pathlib.Path(argv[1]).resolve() if len(argv) > 1 else here
    faults = faults_of(root)
    for line in faults:
        sys.stdout.write(line + "\n")
    if faults:
        return 1
    sys.stdout.write(f"bulk table ok: {len(table(root))} functions\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
