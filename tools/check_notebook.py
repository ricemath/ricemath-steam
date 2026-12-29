"""Check notebooks/first_steps.ipynb against the package (standard library only).

Usage: python3 tools/check_notebook.py [--notebook FILE] [--self-test]
Run it with the package on the path, as the Python tests do: PYTHONPATH=python and
RICEMATH_STEAM_LIB set to the release C library.
The code cells run in order in one namespace. Each stored output must agree with the new output:
the text is the same and each number agrees to 1e-12 relative. Then at least five results
are compared with the values of tests/fixtures/values.tsv. A failure names the cell.
"""

import importlib.util
import json
import re
import sys
from collections.abc import Callable
from pathlib import Path
from types import ModuleType
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
NOTEBOOK = ROOT / "notebooks" / "first_steps.ipynb"
FIXTURES = ROOT / "tests" / "fixtures" / "values.tsv"
NUMBER = re.compile(r"[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?")
REL = 1e-12


def load_generator() -> ModuleType:
    """Load tools/gen_notebook.py: it has the code that runs one cell."""
    spec = importlib.util.spec_from_file_location(
        "gen_notebook", ROOT / "tools" / "gen_notebook.py"
    )
    if spec is None or spec.loader is None:
        message = "check_notebook: cannot load tools/gen_notebook.py"
        raise SystemExit(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def same_text(stored: str, fresh: str) -> str | None:
    """Return None when the texts agree, else a short reason."""
    words_a, words_b = NUMBER.split(stored), NUMBER.split(fresh)
    if words_a != words_b:
        return f"text differs: stored {stored!r}, new {fresh!r}"
    for a, b in zip(NUMBER.findall(stored), NUMBER.findall(fresh), strict=True):
        x, y = float(a), float(b)
        if abs(x - y) > REL * max(abs(x), abs(y)):
            return f"number differs: stored {a}, new {b}"
    return None


def output_texts(cell: dict) -> list[str]:
    """Return the stored output of a code cell as a list of texts."""
    texts = []
    for out in cell.get("outputs", []):
        part = out["text"] if out["output_type"] == "stream" else out["data"]["text/plain"]
        texts.append("".join(part))
    return texts


def fresh_texts(printed: str, value: str | None) -> list[str]:
    """Return the new output as a list of texts, in the order of the stored form."""
    texts = [printed] if printed else []
    if value is not None:
        texts.append(value)
    return texts


def compare_cells(
    cells: list[dict],
    run_cell: Callable[[str, dict[str, Any]], tuple[str, str | None]],
    namespace: dict[str, Any],
) -> list[str]:
    """Run the code cells; return a list of problems that name the cell."""
    problems = []
    for cell in cells:
        if cell["cell_type"] != "code" or (
            cell["source"] and "".join(cell["source"]).startswith("%")
        ):
            continue
        printed, value = run_cell("".join(cell["source"]), namespace)
        stored, fresh = output_texts(cell), fresh_texts(printed, value)
        if len(stored) != len(fresh):
            problems.append(f"{cell['id']}: {len(stored)} stored outputs, {len(fresh)} new outputs")
            continue
        for a, b in zip(stored, fresh, strict=True):
            reason = same_text(a, b)
            if reason:
                problems.append(f"{cell['id']}: {reason}")
    return problems


def fixture_value(key: str, a1: float) -> float:
    """Return the value of the fixture row with this key and first argument."""
    for line in FIXTURES.read_text(encoding="utf-8").splitlines():
        if line.startswith("#"):
            continue
        col = line.split("\t")
        if col[0] == key and float(col[1]) == a1 and col[3] == "-":
            return float(col[4])
    message = f"check_notebook: no fixture row for {key} {a1}"
    raise SystemExit(message)


# (cell with the text, key, argument, how the notebook prints the value)
FIXTURE_CHECKS = (
    ("saturation_temperature", 1.0, "{:.3f}"),
    ("saturation_temperature", 0.1, "{:10.3f}"),
    ("saturation_pressure", 500.0, "{:.6f}"),
    ("surface_tension", 300.0, "{:.5f}"),
    ("saturation_temperature", 1.0, "{:10.3f}"),
)


def compare_fixtures(steam: object, cells: list[dict]) -> list[str]:
    """Compare at least five results with the fixture values; the stored text must show them."""
    problems = []
    stored = "\n".join(t for c in cells if c["cell_type"] == "code" for t in output_texts(c))
    for key, arg, shape in FIXTURE_CHECKS:
        want = fixture_value(key, arg)
        got = getattr(steam, key)(arg)
        if abs(got - want) > REL * abs(want):
            problems.append(f"fixture: {key}({arg}) is {got!r}, the fixture has {want!r}")
        if shape.format(want) not in stored:
            problems.append(
                f"fixture: the stored text has no {shape.format(want)!r} for {key}({arg})"
            )
    return problems


def self_test() -> int:
    """Test the comparison without the package: a changed number fails and names the cell."""
    cells = [
        {
            "cell_type": "code",
            "id": "cell-01",
            "source": ["print(1.5)"],
            "outputs": [{"output_type": "stream", "name": "stdout", "text": ["1.5\n"]}],
        },
        {
            "cell_type": "code",
            "id": "cell-02",
            "source": ["print(2.5)"],
            "outputs": [{"output_type": "stream", "name": "stdout", "text": ["2.6\n"]}],
        },
    ]
    gen = load_generator()
    problems = compare_cells(cells, gen.run_cell, {})
    if len(problems) != 1 or not problems[0].startswith("cell-02:"):
        sys.stderr.write(f"check_notebook: self-test failed: {problems}\n")
        return 1
    if same_text("x 1.0", "x 1.0000000000001") is not None or same_text("1.0", "1.1") is None:
        sys.stderr.write("check_notebook: self-test failed on the tolerance\n")
        return 1
    return 0


def main(argv: list[str]) -> int:
    """Run the checks. Return the exit code."""
    if "--self-test" in argv:
        return self_test()
    path = Path(argv[argv.index("--notebook") + 1]) if "--notebook" in argv else NOTEBOOK
    cells = json.loads(path.read_text(encoding="utf-8"))["cells"]
    gen = load_generator()
    namespace: dict[str, Any] = {"__name__": "__main__"}
    problems = compare_cells(cells, gen.run_cell, namespace)
    problems += compare_fixtures(namespace["steam"], cells)
    for problem in problems:
        sys.stderr.write(f"check_notebook: {problem}\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
