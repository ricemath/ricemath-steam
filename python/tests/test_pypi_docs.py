# Copyright (c) 2026 Kevin J. Rice
"""Checks of the documents that the sidebar of the package page links to."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-steam/blob/main"
DOCS = ("docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md")
RUNNABLE = ("docs/python-install.md", "docs/python-notes.md")


def _read(path: str) -> str:
    return (ROOT / path).read_text(encoding="utf-8")


def _blocks(path: str) -> list[str]:
    """Return the python blocks of a document, without those marked `# not run`."""
    found = re.findall(r"^```python\n(.*?)^```$", _read(path), re.MULTILINE | re.DOTALL)
    return [code for code in found if code.split("\n", 1)[0] != "# not run"]


@pytest.mark.parametrize("path", DOCS)
def test_document_text(path: str) -> None:
    """Given a document, when read, then it has a title, good links and no work text."""
    text = _read(path)
    assert text.startswith("# ")
    assert not [w for w in ("factory-progress", "dev-0", "owner", "path/to/") if w in text]
    for link in re.findall(r"\]\(([^)\s]+)\)", text):
        if not link.startswith(("https://", "#")):
            assert (ROOT / path).parent.joinpath(link.split("#")[0]).is_file(), link


def test_page_links_the_documents() -> None:
    """Given the metadata and the readme, when read, then they link the documents."""
    urls = tomllib.loads(_read("python/pyproject.toml"))["project"]["urls"]
    install = _read("python/README.md").split("\n## Install\n")[1].split("\n## ")[0]
    for key, path in zip(("Install", "Wheels", "Python notes"), DOCS, strict=True):
        assert urls[key] == f"{BASE}/{path}"
        assert f"]({urls[key]})" in install
    assert urls["Changelog"] == f"{BASE}/CHANGELOG.md"
    assert (ROOT / "CHANGELOG.md").is_file()


def test_install_guide_has_its_commands() -> None:
    """Given the install guide, when it is read, then it has the commands and the variable."""
    text = _read("docs/python-install.md")
    version = tomllib.loads(_read("python/pyproject.toml"))["project"]["requires-python"]
    for part in (
        "pip install pyrmathsteam\n",
        f'requires-python = "{version}"',
        "source .venv/bin/activate",
        ".venv\\Scripts\\Activate.ps1",
        "On Linux and macOS",
        "On Windows",
        "RICEMATH_STEAM_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathsteam",
    ):
        assert part in text, part
    build = "maturin build --release --offline"
    out = "--target-dir ../target/pyo3-wheel --out ../target/wheels -i python3"
    assert f"{build} {out}\n" in text
    assert f"{build} $J {out}" in _read("tools/gate.sh")


def test_wheel_table_lists_each_workflow_platform() -> None:
    """Given the workflow, when the wheel table is read, then each built platform has a row."""
    workflow = _read(".github/workflows/wheels.yml")
    rows = set()
    for runner, cpu in re.findall(r"- os: (\S+)\n\s+archs: (\S+)", workflow):
        if runner.startswith("ubuntu"):
            rows |= {(cpu, "manylinux"), (cpu, "musllinux_1_2")}
        else:
            rows.add((cpu, "macosx" if runner.startswith("macos") else "win_amd64"))
    table = re.findall(
        r"^\| [^|]+ \| (\S+) \| `(\S+)` \| `cp311-abi3` \|$",
        _read("docs/python-wheels.md"),
        re.MULTILINE,
    )
    assert len(table) == len(rows)
    assert set(table) == rows


@pytest.mark.parametrize(
    "code",
    [
        pytest.param(code, id=f"{path}-{i}")
        for path in RUNNABLE
        for i, code in enumerate(_blocks(path))
    ],
)
def test_python_block_runs(code: str, tmp_path: Path) -> None:
    """Given a python block of a document, when it runs, then it raises no error."""
    script = tmp_path / "document_example.py"
    script.write_text(code, encoding="utf-8")
    runpy.run_path(str(script), run_name="__main__")
