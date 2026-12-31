"""Require the rustdoc sections of every public function in src/**/*.rs.

Each `pub fn` needs `# Usage`, `# Examples` and `# See also` in its `///` block, and `# Errors`
when it returns a `Result`. Prints one `file:line` per incomplete function and exits 1.
"""

import argparse
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REQUIRED: tuple[str, ...] = ("Usage", "Examples", "See also")
PUB_FN = re.compile(
    r'^[ \t]*pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+(\w+)',
    re.MULTILINE,
)


def doc_block(lines: list[str]) -> list[str]:
    """Return the `///` lines directly above an item, looking past attributes and comments."""
    docs = []
    in_attribute = False
    for raw in reversed(lines):
        line = raw.strip()
        if in_attribute:
            in_attribute = not line.startswith("#[")
        elif line.startswith("///"):
            docs.append(line.removeprefix("///").strip())
        elif line.endswith("]") and not line.startswith("//"):
            in_attribute = not line.startswith("#[")
        elif not line.startswith(("#[", "//")) or line.startswith("//!"):
            break
    return docs[::-1]


def headings(docs: list[str]) -> set[str]:
    """Collect the level-one headings of a doc block, ignoring fenced code."""
    found = set()
    fenced = False
    for line in docs:
        if line.startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced and line.startswith("# "):
            found.add(line.removeprefix("# ").strip())
    return found


def returns_result(rest: str) -> bool:
    """Tell whether the signature that follows a function name returns a `Result`."""
    signature = re.sub(r"//[^\n]*", "", rest)
    depth = 0
    # `->` is matched whole so that its `>` does not close a bracket.
    for match in re.finditer(r"->|[()\[\]<>{};]", signature):
        mark = match.group()
        if mark in {"(", "[", "<"}:
            depth += 1
        elif mark in {")", "]", ">"}:
            depth -= 1
        elif depth == 0 and mark == "->":
            returned = re.split(r"\{|\bwhere\b", signature[match.end() :])[0]
            return re.search(r"\bResult\b", returned) is not None
        elif depth == 0 and mark in {"{", ";"}:
            break
    return False


def check(root: Path) -> tuple[int, list[str]]:
    """Count the public functions under `root/src` and describe each incomplete one."""
    count = 0
    faults = []
    for path in sorted((root / "src").rglob("*.rs")):
        # Generated number forms follow the documentation and coverage of the plain function.
        if "generated" in path.relative_to(root / "src").parts:
            continue
        text = path.read_text(encoding="utf-8")
        for match in PUB_FN.finditer(text):
            count += 1
            number = text.count("\n", 0, match.start())
            found = headings(doc_block(text.split("\n")[:number]))
            required = list(REQUIRED)
            if returns_result(text[match.end() :]):
                required.append("Errors")
            missing = ", ".join(f"# {name}" for name in required if name not in found)
            if missing:
                name = path.relative_to(root).as_posix()
                faults.append(f"{name}:{number + 1}: {match.group(1)}: missing {missing}")
    return count, faults


def main() -> int:
    """Check the crate, or the crate at the given root."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", nargs="?", type=Path, default=ROOT)
    count, faults = check(parser.parse_args().root)
    if not count:
        faults.append("check_fn_docs: no public function found under src/")
    if faults:
        print("\n".join(faults))
        return 1
    print(f"function docs: ok, {count} public functions")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
