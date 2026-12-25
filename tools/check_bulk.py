"""Gate check of the bulk function table (standard library only): python3 -I tools/check_bulk.py [root].

1. Each public function whose arguments are all `T` and whose result is `T`, `State<T>` or
   `[T; N]` (a result of real numbers) is in the table of `src/bulk.rs`; the check names each
   function that is not.
2. Each function of the table has a citation in a spec of `spec/` (a `functions:` list and a
   `citations:` list with at least one `source:`) or is named in `docs/missing-citations.txt`
   (one name per line, `#` starts a comment). A function that has a citation and is also on
   the list is an error (the list must not hide or keep a stale gap).
"""

import pathlib
import re
import sys

FITS = re.compile(
    r"^pub fn (\w+)<T: Float>\(([^)]*)\)\s*->\s*Result<(T|State<T>|\[T; \d+\]),\s*Error>\s*\{",
    re.M,
)


def table(root):
    text = (root / "src/bulk.rs").read_text()
    return re.findall(r'name: "(\w+)"', text)


def fitting(root):
    names = set()
    for path in sorted((root / "src").rglob("*.rs")):
        for m in FITS.finditer(path.read_text()):
            args = [a.strip() for a in m.group(2).split(",") if a.strip()]
            if all(re.fullmatch(r"\w+: T", a) for a in args):
                names.add(m.group(1))
    return names


def cited(root):
    done = set()
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text()
        m = re.search(r"^functions: \[([^\]]*)\]", text, re.M)
        has = re.search(r"^citations:\n\s+- source:", text, re.M)
        if m and has:
            done.update(n.strip() for n in m.group(1).split(","))
    return done


def missing_list(root):
    path = root / "docs/missing-citations.txt"
    names = set()
    for line in path.read_text().splitlines() if path.exists() else []:
        line = line.split("#", 1)[0].strip()
        if line:
            names.add(line)
    return names


def main(argv):
    root = pathlib.Path(argv[1]).resolve() if len(argv) > 1 else pathlib.Path(__file__).resolve().parent.parent
    faults = []
    in_table = set(table(root))
    for name in sorted(fitting(root) - in_table):
        faults.append(f"{name}: fits the bulk table (all inputs and results are real numbers) and is not in src/bulk.rs")
    have = cited(root)
    gaps = missing_list(root)
    for name in sorted(in_table):
        if name not in have and name not in gaps:
            faults.append(f"{name}: in the bulk table, no citation in spec/ and not in docs/missing-citations.txt")
        if name in have and name in gaps:
            faults.append(f"{name}: has a citation in spec/ and is still in docs/missing-citations.txt")
    for line in faults:
        print(line)
    if faults:
        return 1
    print(f"bulk table ok: {len(in_table)} functions, {len(gaps)} citation gaps listed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
