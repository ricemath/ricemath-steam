"""Check the user pages: function sections, plain words, Languages line, footer, banned text."""
import glob
import os
import re
import sys

BASE = "https://github.com/ricemath/ricemath-steam/blob/main/"
UC = BASE + "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", BASE + "README.md"), ("Go", BASE + "go/README.md"),
    ("Python", BASE + "python/README.md"),
    ("JavaScript and TypeScript", BASE + "wasm/js/README.md"),
    ("C", BASE + "docs/c-api.md"), ("R (under construction)", UC + "r"),
    ("Perl", BASE + "docs/perl.md"), ("Java (under construction)", UC + "java"),
    ("Ada (under construction)", UC + "ada"), ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", BASE + "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"), ("Excel", BASE + "docs/excel.md"),
    ("PHP (under construction)", UC + "php"), ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({u})" for n, u in LANGS)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    "[MIT licence](" + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
NO_FUNCTIONS = ("functions.md", "under-construction.md")
PLAIN = "**In plain words:**"


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def norm(name):
    return re.sub(r"[^a-z0-9]", "", name.lower())


def root_functions(lib_text):
    names = []
    for m in re.finditer(r"^pub use [\w:]*?(?:\{([^}]*)\}|(\w+));", lib_text, re.MULTILINE):
        for item in (m.group(1) or m.group(2)).split(","):
            item = item.strip()
            if item and item[0].islower():
                names.append(item)
    return names


def sections(text):
    """Map normalized header name -> section text, for each ### header."""
    out = {}
    parts = re.split(r"^### (.*)$", text, flags=re.MULTILINE)
    for i in range(1, len(parts), 2):
        body = re.split(r"^#{1,2} ", parts[i + 1], flags=re.MULTILINE)[0]
        out[norm(parts[i].replace("()", ""))] = body
    return out


def plain_paragraph(body):
    i = body.find(PLAIN)
    if i < 0:
        return None
    para = body[i:].split("\n\n")[0].strip()
    return para if len(para) > len(PLAIN) + 1 else None


def check_functions_page(text, names):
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


def page_faults(text, fname):
    faults = []
    if LANGUAGES_LINE not in text.split("\n"):
        faults.append("Languages line missing or changed")
    if FOOTER not in text:
        faults.append("footer missing or changed")
    if fname not in NO_FUNCTIONS and "\n## Release notes" not in "\n" + text:
        faults.append("## Release notes missing")
    body = text.split("\n## Technical notes")[0]
    return faults + ["banned text: " + b for b in BANNED if b in body]


def check_user_page(text, fname, names, paras):
    faults = page_faults(text, fname)
    if fname == "under-construction.md":
        return faults
    return faults + check_functions_present(text, names, paras, fname)


def check_functions_present(text, names, paras, fname):
    faults, secs, excused = [], sections(text), set()
    for m in re.finditer(r"^Not in this language: (.*)$", text, re.MULTILINE):
        excused.update(norm(x.strip().strip("`.")) for x in m.group(1).split(","))
    for n in names:
        key = norm(n)
        sec = secs.get(key, secs.get("new" + key))  # Go constructors
        if sec is None and key not in excused and fname != "functions.md":
            faults.append(f"function {n} has no section and is not excused")
        elif sec is not None and paras.get(n) and paras[n] not in text:
            faults.append(f"plain words of {n} differ from functions.md")
    return faults


def main(root):
    names = root_functions(read(os.path.join(root, "src/lib.rs")))
    faults, paras = check_functions_page(read(os.path.join(root, "docs/pages/functions.md")), names)
    bad = [("docs/pages/functions.md", f) for f in faults]
    files = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    files += sorted(glob.glob(os.path.join(root, "docs/*.md")) + glob.glob(os.path.join(root, "docs/pages/*.md")))
    for f in files:
        p = f if os.path.isabs(f) else os.path.join(root, f)
        if not os.path.isfile(p):
            continue
        text = read(p)
        if "<!-- user-page -->" not in text.split("\n"):
            continue
        rel = os.path.relpath(p, root)
        bad += [(rel, x) for x in check_user_page(text, os.path.basename(p), names, paras)]
    for page, fault in bad:
        print(f"check_pages: {page}: {fault}")
    return 1 if bad else 0


def self_test():
    names = ["rafter_length", "slope"]
    fn = "## Group\n\n### rafter_length\n\n**In plain words:** Tells length.\n\n**Inputs:** x\n\n### slope\n\n**In plain words:** Tells slope.\n"
    page = "# X\n\n" + LANGUAGES_LINE + "\n\n### RafterLength\n\n**In plain words:** Tells length.\n\nNot in this language: slope\n\n## Release notes\n\nNone.\n\n" + FOOTER + "\n"
    f, paras = check_functions_page(fn, names)
    assert f == [] and len(paras) == 2, f
    assert check_user_page(page, "README.md", names, paras) == []
    f2, _ = check_functions_page(fn.replace("### slope", "### other"), names)
    assert any("no ### header" in x for x in f2)
    f3, _ = check_functions_page(fn.replace("**In plain words:** Tells slope.", ""), names)
    assert any("In plain words" in x for x in f3)
    cases = {
        "Languages": page.replace(LANGUAGES_LINE, "**Languages:** none"),
        "footer": page.replace("Kevin J. Rice, who", "someone, who"),
        "Release notes": page.replace("## Release notes", "## News"),
        "banned": page.replace("None.", "See PLAN.md."),
        "differ": page.replace("Tells length.", "Gives length."),
        "no section": page.replace("### RafterLength", "### Other"),
        "excuse": page.replace("Not in this language: slope", ""),
    }
    for key, bad in cases.items():
        res = check_user_page(bad, "README.md", names, paras)
        assert any(key.lower() in x.lower() for x in res) or key in ("no section", "excuse"), (key, res)
        assert res, key
    ok = page.replace("\n\n" + FOOTER, "\n\n## Technical notes\n\nPLAN.md\n\n" + FOOTER)
    assert check_user_page(ok, "README.md", names, paras) == []
    assert check_user_page("x", "under-construction.md", names, paras)
    assert root_functions("pub use a::{b, Type, c};\npub use d::e;\n") == ["b", "c", "e"]
    print("check_pages self-test ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    sys.exit(main(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
