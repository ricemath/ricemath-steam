"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

Usage: python3 tools/gen_notebook.py [--check]
Run it with the package on the path (PYTHONPATH=python and RICEMATH_STEAM_LIB set, as the
Python tests do). Without --check it writes the notebook. With --check it writes nothing and
exits 1 when the file differs.
The code cells run in order in one namespace. The printed text and the value of the last expression
are stored. A line that starts with % is left out of the run.
"""

import ast
import code
import contextlib
import io
import json
import os
import sys
from pathlib import Path
from types import TracebackType
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"
FENCE = "```"


def parse(text: str) -> list[tuple[str, str]]:
    """Return a list of (kind, source) pairs: kind is "markdown" or "code"."""
    cells = []
    prose = []
    code = None
    for line in text.splitlines():
        if code is not None:
            if line.strip() == FENCE:
                cells.append(("code", "\n".join(code)))
                code = None
            else:
                code.append(line)
        elif line.strip() == FENCE + "python":
            flush(cells, prose)
            code = []
        elif line.strip() == "---":
            flush(cells, prose)
        else:
            prose.append(line)
    if code is not None:
        message = "gen_notebook: a python block is not closed"
        raise SystemExit(message)
    flush(cells, prose)
    return cells


def flush(cells: list[tuple[str, str]], prose: list[str]) -> None:
    """Move the collected prose lines to a markdown cell."""
    body = "\n".join(prose).strip("\n")
    if body.strip():
        cells.append(("markdown", body))
    prose.clear()


def lines(source: str) -> list[str]:
    """Split a source text for the notebook file: every line keeps its newline but the last."""
    return source.splitlines(keepends=True)


def raise_error(_kind: type[BaseException], value: BaseException, trace: object) -> None:
    """Raise the error of a cell: the interpreter calls this and does not print it."""
    raise value.with_traceback(trace if isinstance(trace, TracebackType) else None)


def run_cell(source: str, namespace: dict[str, Any]) -> tuple[str, str | None]:
    """Run one code cell. Return (printed text, repr of the last expression or None)."""
    kept = "\n".join(ln for ln in source.splitlines() if not ln.startswith("%"))
    tree = ast.parse(kept)
    last = tree.body.pop() if tree.body and isinstance(tree.body[-1], ast.Expr) else None
    shown: list[str] = []
    buffer = io.StringIO()
    old_hook, old_except = sys.displayhook, sys.excepthook
    sys.displayhook = lambda value: shown.append(repr(value)) if value is not None else None
    interpreter = code.InteractiveInterpreter(namespace)
    sys.excepthook = raise_error
    try:
        with contextlib.redirect_stdout(buffer):
            interpreter.runcode(compile(tree, "<cell>", "exec"))
            if last is not None:
                single = ast.Interactive([last])
                interpreter.runcode(compile(ast.fix_missing_locations(single), "<cell>", "single"))
    finally:
        sys.displayhook, sys.excepthook = old_hook, old_except
    return buffer.getvalue(), shown[0] if shown else None


def build(text: str) -> dict[str, object]:
    """Return the notebook as a dict."""
    os.environ.setdefault("MPLBACKEND", "Agg")
    namespace: dict[str, Any] = {"__name__": "__main__"}
    cells = []
    count = 0
    for index, (kind, source) in enumerate(parse(text), start=1):
        cell = {
            "cell_type": kind,
            "id": f"cell-{index:02d}",
            "metadata": {},
            "source": lines(source),
        }
        if kind == "code":
            outputs = []
            if source.lstrip().startswith("%"):
                cell["execution_count"] = None
            else:
                count += 1
                printed, value = run_cell(source, namespace)
                cell["execution_count"] = count
                if printed:
                    outputs.append(
                        {"name": "stdout", "output_type": "stream", "text": lines(printed)}
                    )
                if value is not None:
                    outputs.append(
                        {
                            "data": {"text/plain": lines(value)},
                            "execution_count": count,
                            "metadata": {},
                            "output_type": "execute_result",
                        }
                    )
            cell["outputs"] = outputs
        cells.append(cell)
    return {
        "cells": cells,
        "metadata": {
            "kernelspec": {"display_name": "Python 3", "language": "python", "name": "python3"},
            "language_info": {"name": "python"},
        },
        "nbformat": 4,
        "nbformat_minor": 5,
    }


def render(text: str) -> bytes:
    """Return the bytes of the notebook file."""
    notebook = build(text)
    return (json.dumps(notebook, indent=1, sort_keys=True, ensure_ascii=False) + "\n").encode(
        "utf-8"
    )


def self_test() -> int:
    """Run a small text twice, with no package: same bytes, outputs stored."""
    text = "Words.\n\n```python\n%pip install x\n```\n\n```python\nprint(1.5)\n2 + 3\n```\n"
    first, second = render(text), render(text)
    notebook = json.loads(first)
    outputs = notebook["cells"][2]["outputs"]
    ok = first == second and len(notebook["cells"]) == 3 and len(outputs) == 2
    ok = ok and notebook["cells"][1]["outputs"] == [] and outputs[1]["data"]["text/plain"] == ["5"]
    if not ok:
        sys.stderr.write("gen_notebook: self-test failed\n")
    return 0 if ok else 1


def main(argv: list[str]) -> int:
    """Write the notebook, or with --check compare it."""
    if "--self-test" in argv:
        return self_test()
    data = render(SOURCE.read_text(encoding="utf-8"))
    if "--check" in argv:
        if not TARGET.is_file() or TARGET.read_bytes() != data:
            sys.stderr.write(
                "gen_notebook: notebooks/first_steps.ipynb is not the output of the generator\n"
            )
            return 1
        return 0
    TARGET.write_bytes(data)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
