# Copyright (c) 2026 Kevin J. Rice
"""Check the runnable example and the documented public API."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_steam as steam

ROOT = Path(__file__).resolve().parents[2]


def output_block(document: str, example: str) -> str:
    """Read the nonempty text block following an example's exact marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    tail = document.split(marker, 1)[1].lstrip()
    assert tail.startswith("```text\n")
    output, fence, _ = tail.removeprefix("```text\n").partition("```")
    assert fence
    assert output.strip(), "The expected output block must not be empty"
    return output


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then its output equals both documented C and Python blocks."""
    done = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    python_doc = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    c_doc = (ROOT / "docs/c-api.md").read_text(encoding="utf-8")
    assert done.stdout == output_block(python_doc, "python/examples/example.py")
    assert done.stdout == output_block(c_doc, "capi/examples/example.c")
    assert not done.stderr


def test_document_sections_and_public_api() -> None:
    """Given the Python document, when inspected, then required sections and all exports exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"\n## {section}\n" in document
    api = document.split("\n## API\n", 1)[1].split("\n## Threads\n", 1)[0]
    names = set()
    for line in api.splitlines():
        if line.startswith("| `"):
            names.update(re.findall(r"`([^`]+)`", line.split("|")[1]))
    assert names == set(steam.__all__)
