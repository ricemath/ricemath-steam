# Copyright (c) 2026 Kevin J. Rice
"""Checks of the package page: python/README.md and the metadata that points to it."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

PYTHON = Path(__file__).resolve().parents[1]
README = (PYTHON / "README.md").read_text(encoding="utf-8")
BASE = "https://github.com/ricemath/ricemath-steam"


PAIR = re.compile(r"```python\n([^`]*?)```\n\n(?:It prints this:\n\n)?```text\n(.*?)```", re.DOTALL)


def _run(code: str, tmp_path: Path) -> str:
    """Run a page example and return what it prints."""
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        runpy.run_path(str(script), run_name="__main__")
    return output.getvalue()


def test_every_readme_example_prints_its_output_block(tmp_path: Path) -> None:
    """Each python block with a text block after it runs and prints that text block."""
    pairs = PAIR.findall(README)
    assert len(pairs) >= 30 + 3
    for code, expected in pairs:
        assert _run(code, tmp_path) == expected, code


def test_every_public_function_has_its_section() -> None:
    """Each function of the type stubs has a section with the seven parts."""
    stub = (PYTHON / "pyrmathsteam" / "__init__.pyi").read_text(encoding="utf-8")
    names = [n for n in re.findall(r"^def (\w+)\(", stub, re.MULTILINE) if not n.endswith("_f32")]
    # The two bulk calls take whole columns and have no f32 twin; docs/python.md documents them.
    names = [n for n in names if n not in ("call_batch", "call_array")]
    assert len(names) == 49
    for name in names:
        section = README.split(f"\n### `{name}`\n", 1)[1].split("\n### ", 1)[0].split("\n## ", 1)[0]
        for part in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
            assert f"**{part}:**" in section, (name, part)
        assert f"steam.{name}(" in section
        assert f"steam.{name}_f32" in section


def test_readme_sections_are_in_order() -> None:
    """The title and the section headers are the ones of the package page."""
    assert README.startswith("# pyrmathsteam\n\n**Languages:** ")
    headers = re.findall(r"^## (.+)$", README, re.MULTILINE)
    assert headers == [
        "Install",
        "Quick start",
        "Functions",
        "Measured inputs",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathsteam\n" in README
    assert README.rstrip().endswith("<!-- user-page -->")
    assert "justanyone.com" in README


def test_readme_links_are_absolute() -> None:
    """PyPI does not resolve a relative link."""
    links = re.findall(r"(?:\]\(|\]: |href=\"|src=\")([^)\"\s]*)", README)
    assert links
    assert all(link.startswith(("https://", "#")) for link in links)


def test_readme_has_no_repository_work_text() -> None:
    """The package page holds no text about the work on the repository."""
    words = (
        "factory-progress",
        "dev-0",
        "owner",
        "path/to/",
        "PLAN.md",
        "fixture",
        "ctypes",
        "pyo3",
    )
    assert not [word for word in words if word in README]


def test_pyproject_points_to_the_readme_and_urls() -> None:
    """The metadata names the readme file and the project links."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["urls"] == {
        "Homepage": BASE,
        "Documentation": f"{BASE}/blob/main/docs/python.md",
        "Repository": BASE,
        "Issues": f"{BASE}/issues",
        "Install": f"{BASE}/blob/main/docs/python-install.md",
        "Wheels": f"{BASE}/blob/main/docs/python-wheels.md",
        "Python notes": f"{BASE}/blob/main/docs/python-notes.md",
        "Changelog": f"{BASE}/blob/main/CHANGELOG.d/_frame.md",
    }
