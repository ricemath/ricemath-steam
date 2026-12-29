"""Make notebooks/first_steps.ipynb from notebooks/first_steps.md (standard library only).

Usage: python3 tools/gen_notebook.py [--check]
Run it with the package on the path (PYTHONPATH=python and RICEMATH_STEAM_LIB set, as the Python tests do).
Without --check it writes the notebook. With --check it writes nothing and exits 1 when the file differs.
The code cells run in order in one namespace. The printed text and the value of the last expression
are stored. A line that starts with % is left out of the run.
"""

import ast
import contextlib
import io
import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "notebooks" / "first_steps.md"
TARGET = ROOT / "notebooks" / "first_steps.ipynb"
FENCE = "```"


def parse(text):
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
        raise SystemExit("gen_notebook: a python block is not closed")
    flush(cells, prose)
    return cells


def flush(cells, prose):
    """Move the collected prose lines to a markdown cell."""
    body = "\n".join(prose).strip("\n")
    if body.strip():
        cells.append(("markdown", body))
    prose.clear()


def lines(source):
    """Split a source text for the notebook file: every line keeps its newline but the last."""
    return source.splitlines(keepends=True)


def run_cell(source, namespace):
    """Run one code cell. Return (printed text, repr of the last expression or None)."""
    kept = "\n".join(ln for ln in source.splitlines() if not ln.startswith("%"))
    tree = ast.parse(kept)
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = ast.Expression(tree.body.pop().value)
    buffer = io.StringIO()
    value = None
    with contextlib.redirect_stdout(buffer):
        exec(compile(tree, "<cell>", "exec"), namespace)
        if last is not None:
            value = eval(compile(last, "<cell>", "eval"), namespace)
    return buffer.getvalue(), None if value is None else repr(value)


def build(text):
    """Return the notebook as a dict."""
    os.environ.setdefault("MPLBACKEND", "Agg")
    namespace = {"__name__": "__main__"}
    cells = []
    count = 0
    for index, (kind, source) in enumerate(parse(text), start=1):
        cell = {"cell_type": kind, "id": f"cell-{index:02d}", "metadata": {}, "source": lines(source)}
        if kind == "code":
            outputs = []
            if source.lstrip().startswith("%"):
                cell["execution_count"] = None
            else:
                count += 1
                printed, value = run_cell(source, namespace)
                cell["execution_count"] = count
                if printed:
                    outputs.append({"name": "stdout", "output_type": "stream", "text": lines(printed)})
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


def render(text):
    """Return the bytes of the notebook file."""
    notebook = build(text)
    return (json.dumps(notebook, indent=1, sort_keys=True, ensure_ascii=False) + "\n").encode("utf-8")


def self_test():
    """Run a small text twice, with no package: the bytes are the same and the outputs are stored."""
    text = "Words.\n\n```python\n%pip install x\n```\n\n```python\nprint(1.5)\n2 + 3\n```\n"
    first, second = render(text), render(text)
    notebook = json.loads(first)
    outputs = notebook["cells"][2]["outputs"]
    ok = first == second and len(notebook["cells"]) == 3 and len(outputs) == 2
    ok = ok and notebook["cells"][1]["outputs"] == [] and outputs[1]["data"]["text/plain"] == ["5"]
    if not ok:
        sys.stderr.write("gen_notebook: self-test failed\n")
    return 0 if ok else 1


def main(argv):
    """Write the notebook, or with --check compare it."""
    if "--self-test" in argv:
        return self_test()
    data = render(SOURCE.read_text(encoding="utf-8"))
    if "--check" in argv:
        if not TARGET.is_file() or TARGET.read_bytes() != data:
            sys.stderr.write("gen_notebook: notebooks/first_steps.ipynb is not the output of the generator\n")
            return 1
        return 0
    TARGET.write_bytes(data)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
