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


def test_readme_example_prints_its_output_block(tmp_path: Path) -> None:
    """The first python block runs and prints the text block that follows it."""
    match = re.search(r"```python\n(.*?)```.*?```text\n(.*?)```", README, re.DOTALL)
    assert match is not None
    assert match.start() == README.index("```python")
    code, expected = match.groups()
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        runpy.run_path(str(script), run_name="__main__")
    assert output.getvalue() == expected


def test_readme_sections_are_in_order() -> None:
    """The title and the section headers are the ones of the package page."""
    assert README.startswith("# pyrmathsteam\n")
    assert re.findall(r"^## (.+)$", README, re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathsteam\n" in README


def test_readme_links_are_absolute() -> None:
    """PyPI does not resolve a relative link."""
    links = re.findall(r"\]\(\s*([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, re.MULTILINE)
    links += re.findall(r"(?:href|src)=[\"']([^\"']*)", README)
    assert links
    assert [link for link in links if not link.startswith("https://")] == []


def test_readme_has_no_repository_work_text() -> None:
    """The package page holds no text about the work on the repository."""
    found = [word for word in ("factory-progress", "dev-0", "owner", "path/to/") if word in README]
    assert found == []


def test_pyproject_points_to_the_readme_and_urls() -> None:
    """The metadata names the readme file and the four project links."""
    text = (PYTHON / "pyproject.toml").read_text(encoding="utf-8")
    project = tomllib.loads(text)["project"]
    assert project["readme"] == "README.md"
    assert len(project["description"]) <= 120
    assert project["urls"] == {
        "Homepage": BASE,
        "Documentation": f"{BASE}/blob/main/docs/python.md",
        "Repository": BASE,
        "Issues": f"{BASE}/issues",
    }
