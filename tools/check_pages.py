"""Check the user pages: function sections, plain words, Languages line, footer, banned text."""
import re
import sys
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-steam/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R", BASE + "r/README.md"),
    ("Perl", BASE + "docs/perl.md"), ("Java", BASE + "java/README.md"),
    ("Ada", BASE + "docs/ada.md"), ("Kotlin", BASE + "kotlin/README.md"),
    ("Fortran", BASE + "fortran/README.md"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET", BASE + "csharp/README.md"), ("Excel", BASE + "docs/excel.md"),
    ("PHP", BASE + "php/README.md"), ("Swift", BASE + "swift/README.md"),
    ("Visual Basic", BASE + "vb/README.md"),
    ("COBOL", BASE + "cobol/README.md"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. "
    "Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
NO_FUNCTIONS = ("functions.md", "under-construction.md", "examples.md")
PREP = "<!-- package: in preparation -->"
PLAIN = "**In plain words:**"
GUIDE = "numbers-with-an-uncertainty.md"
GUIDE_SECOND = "## Without uncertainty nothing changes"
TOP_PAGES = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md",
             "java/README.md", "csharp/README.md", "fortran/README.md", "kotlin/README.md",
             "php/README.md", "swift/README.md", "vb/README.md")


def read(path: Path) -> str:
    """Return the text of a file."""
    return path.read_text(encoding="utf-8")


def norm(name: str) -> str:
    """Lower-case a name and drop every character that is not a letter or digit."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib_text: str) -> list[str]:
    """List the lower-case names that the crate root re-exports."""
    names = []
    for m in re.finditer(r"^pub use [\w:]*?(?:\{([^}]*)\}|(\w+));", lib_text, re.MULTILINE):
        for raw in (m.group(1) or m.group(2)).split(","):
            item = raw.strip()
            if item and item[0].islower():
                names.append(item)
    return names


def sections(text: str) -> dict[str, str]:
    """Map normalized header name -> section text, for each ### header."""
    out = {}
    parts = re.split(r"^### (.*)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        body = re.split(r"^#{1,2} ", parts[i + 1], flags=re.MULTILINE)[0]
        out[norm(parts[i].replace("()", ""))] = body
    return out


def plain_paragraph(body: str) -> str | None:
    """Return the In plain words paragraph of a section, or None."""
    i = body.find(PLAIN)
    if i < 0:
        return None
    para = body[i:].split("\n\n", 1)[0].strip()
    return para if len(para) > len(PLAIN) + 1 else None


def check_functions_page(text: str, names: list[str]) -> tuple[list[str], dict[str, str]]:
    """Check each function has a header and a paragraph; return faults and paragraphs."""
    faults, secs, paras = [], sections(text), {}
    for n in names:
        body = secs.get(norm(n))
        para = None if body is None else plain_paragraph(body)
        if body is None:
            faults.append("no ### header for function " + n)
        elif para is None:
            faults.append("no In plain words paragraph for " + n)
        else:
            paras[n] = para
    return faults, paras


def page_identity_faults(text: str) -> list[str]:
    """Check the required mark, Languages line and footer of a language page."""
    faults = []
    # Existing pages may retain the old Java anchor until their own page update.
    navigation = text.replace(
        "[Java (under construction)](" + UC + "java)",
        "[Java](" + BASE + "java/README.md)",
    )
    if LANGUAGES_LINE not in navigation.split("\n"):
        faults.append("Languages line missing or changed")
    if FOOTER not in text:
        faults.append("footer missing or changed")
    if "<!-- user-page -->" not in text.split("\n"):
        faults.append("user-page mark missing")
    return faults


def required_page_faults(root: Path) -> list[tuple[str, str]]:
    """Require a marked page for every language in the navigation."""
    faults = []
    for _, url in LANGS:
        name = url.removeprefix(BASE)
        path = root / name
        if not path.is_file():
            faults.append((name, "required language page missing"))
        else:
            faults.extend((name, fault) for fault in page_identity_faults(read(path)))
    return faults


def page_faults(text: str, fname: str) -> list[str]:
    """Check Languages line, footer, release notes and banned text."""
    faults = page_identity_faults(text)
    if fname not in NO_FUNCTIONS and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes missing")
    body = text.split("\n## Technical notes", 1)[0]
    faults.extend("banned text: " + b for b in BANNED if b in body)
    registry_claim = re.compile(
        r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
        re.IGNORECASE,
    )
    faults.extend(
        f"registry availability claim at line {line_no}"
        for line_no, line in enumerate(text.splitlines(), 1)
        if not line.lstrip().startswith("|") and registry_claim.search(line)
    )
    return faults


def guide_faults(text: str) -> list[str]:
    """Check the guide page on numbers with an uncertainty: order of sections and example blocks."""
    heads = [x for x in text.split("\n") if x.startswith("## ")]
    faults = []
    if len(heads) < 2 or heads[1] != GUIDE_SECOND:
        faults.append("second section is not: " + GUIDE_SECOND)
    words = ("std_dev", "near_limit", "first order", "Correlated inputs")
    faults.extend("guide lacks: " + word for word in words if word not in text)
    blocks = text.count("```rust\n")
    if blocks == 0 or text.count("<!-- example: ") != blocks:
        faults.append("each Rust block of the guide needs an example marker")
    return faults


def link_faults(text: str, fname: str) -> list[str]:
    """Return a fault when a page speaks of uncertain numbers and does not link the guide page."""
    if fname == GUIDE or "uncertain" not in text.lower() or GUIDE in text:
        return []
    return ["page speaks of uncertainty but does not link " + GUIDE]


def check_user_page(
    text: str, fname: str, names: list[str], paras: dict[str, str]
) -> list[str]:
    """Run every check on one user page."""
    faults = page_faults(text, fname) + link_faults(text, fname)
    if fname == GUIDE:
        return faults + guide_faults(text)
    if fname == "under-construction.md" or PREP in text.split("\n"):
        return faults
    return faults + check_functions_present(text, names, paras, fname)


def check_functions_present(
    text: str, names: list[str], paras: dict[str, str], fname: str
) -> list[str]:
    """Check that the page documents each function with the exact plain words."""
    faults, secs, excused = [], sections(text), set()
    for m in re.finditer(r"^Not in this language: (.*)$", text, re.MULTILINE):
        excused.update(norm(x.strip().strip("`.")) for x in m.group(1).split(","))
    for n in names:
        key = norm(n)
        sec = secs.get(key, secs.get("new" + key))  # Go constructors
        if sec is None and key not in excused and fname not in NO_FUNCTIONS:
            faults.append(f"function {n} has no section and is not excused")
        elif sec is not None and paras.get(n) and paras[n] not in text:
            faults.append(f"plain words of {n} differ from functions.md")
    return faults


def main(root: Path) -> int:
    """Check all user pages under root; print each fault; return the exit code."""
    names = root_functions(read(root / "src/lib.rs"))
    # Generated forms share the section of their plain function.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)\(", read(path), re.MULTILINE)
    }
    names = [name for name in names if name not in generated]
    page = "docs/pages/functions.md"
    canonical = read(root / page)
    faults, paras = check_functions_page(canonical, names)
    canonical_sections = sections(canonical)
    rust_only = {
        n for n in names
        if any(mark in canonical_sections.get(norm(n), "") for mark in
               ("**Bindings:** Rust only.", "**Bindings:** Rust and native Go."))
    }
    bad = required_page_faults(root) + [(page, f) for f in faults]
    files = [root / f for f in TOP_PAGES]
    files += sorted((root / "docs").glob("*.md")) + sorted((root / "docs/pages").glob("*.md"))
    files.append(root / "docs/guide" / GUIDE)
    for path in files:
        if not path.is_file():
            continue
        text = read(path)
        if "<!-- user-page -->" not in text.split("\n"):
            continue
        rel = str(path.relative_to(root))
        applicable = (
            names if rel in {"README.md", "go/README.md", page}
            else [n for n in names if n not in rust_only]
        )
        bad += [(rel, x) for x in check_user_page(text, path.name, applicable, paras)]
    for name, fault in bad:
        print(f"check_pages: {name}: {fault}")
    return 1 if bad else 0


def self_test() -> int:
    """Prove that each fault case is caught."""
    names = ["rafter_length", "slope"]
    fn = (
        "## Group\n\n### rafter_length\n\n**In plain words:** Tells length.\n\n"
        "**Inputs:** x\n\n### slope\n\n**In plain words:** Tells slope.\n"
    )
    page = (
        "# X\n\n" + LANGUAGES_LINE + "\n\n### RafterLength\n\n"
        "**In plain words:** Tells length.\n\nNot in this language: slope\n\n"
        "## Release notes\n\nNone.\n\n" + FOOTER + "\n"
    )
    found, paras = check_functions_page(fn, names)
    assert not found
    assert len(paras) == 2
    assert not check_user_page(page, "README.md", names, paras)
    legacy = page.replace(
        "[Java](" + BASE + "java/README.md)",
        "[Java (under construction)](" + UC + "java)",
    )
    assert not check_user_page(legacy, "README.md", names, paras)
    broken = legacy.replace(UC + "java)", UC + "wrong-java)")
    assert check_user_page(broken, "README.md", names, paras)
    found, _ = check_functions_page(fn.replace("### slope", "### other"), names)
    assert any("no ### header" in x for x in found)
    found, _ = check_functions_page(fn.replace("**In plain words:** Tells slope.", ""), names)
    assert any("In plain words" in x for x in found)
    cases = {
        "Languages": page.replace(LANGUAGES_LINE, "**Languages:** none"),
        "footer": page.replace("Kevin J. Rice, who", "someone, who"),
        "Release notes": page.replace("## Release notes", "## News"),
        "banned": page.replace("None.", "See PLAN.md."),
        "differ": page.replace("Tells length.", "Gives length."),
        "no section": page.replace("### RafterLength", "### Other"),
        "excuse": page.replace("Not in this language: slope", ""),
        "registry availability": page.replace("None.", "The package is not on NuGet yet."),
    }
    for key, bad in cases.items():
        assert check_user_page(bad, "README.md", names, paras), key
    ok = page.replace("\n\n" + FOOTER, "\n\n## Technical notes\n\nPLAN.md\n\n" + FOOTER)
    assert not check_user_page(ok, "README.md", names, paras)
    assert check_user_page("x", "under-construction.md", names, paras)
    guide = (
        "# G\n\n" + LANGUAGES_LINE + "\n\n## One\n\n" + GUIDE_SECOND
        + "\n\nstd_dev near_limit first order\n\n"
        + "## Correlated inputs\n\n<!-- example: a -->\n```rust\nx\n```\n\n"
        + "## Release notes\n\nNone.\n\n" + FOOTER + "\n"
    )
    assert not check_user_page(guide, GUIDE, names, paras)
    other = guide.replace(GUIDE_SECOND, "## Other")
    assert check_user_page(other, GUIDE, names, paras)
    unmarked = guide.replace("<!-- example: a -->", "")
    assert check_user_page(unmarked, GUIDE, names, paras)
    silent = page.replace("None.", "uncertain")
    assert check_user_page(silent, "README.md", names, paras)
    linked = page.replace("None.", "uncertain " + GUIDE)
    assert not check_user_page(linked, "README.md", names, paras)
    assert "fortran/README.md" in TOP_PAGES
    assert all(p + "/README.md" in TOP_PAGES for p in ("kotlin", "php", "swift", "vb"))
    prep = page.replace("### RafterLength", "### Other").replace("Not in this language: slope", "")
    prep = prep.replace("# X\n", "# X\n\n" + PREP + "\n", 1)
    assert not check_user_page(prep, "README.md", names, paras)
    assert check_user_page(prep.replace(PREP, ""), "README.md", names, paras)
    gap = page.replace("Not in this language: slope", "Not in this language: other")
    assert any("slope has no section" in x for x in check_user_page(gap, "README.md", names, paras))
    assert root_functions("pub use a::{b, Type, c};\npub use d::e;\n") == ["b", "c", "e"]
    print("check_pages self-test ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(main(Path(__file__).resolve().parent.parent))
