"""Check and write the bibliography register of the public functions.

Usage: python3 -I tools/bibliography.py (--check | --write) [--root DIR]

The register is in docs/bibliography/ (works.toml, functions.toml, first-gaps.txt, modules.txt,
README.md), the method sections are in docs/methods/<module>.md and the gap list is
docs/missing-citations.txt (`name<TAB>reason`). `--check` prints one line for each fault, with the
name and what to write, and exits 1 when there is a fault. `--write` makes
docs/bibliography/works.bib and docs/pages/bibliography.md from the register; `--check`
writes them too and does not compare them.
"""

import pathlib
import re
import sys
import tomllib

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
PLAIN = {
    "direct": "read directly",
    "via": "read through another work",
    "none": "not read; the page and the equation are not checked",
}
FN = re.compile(r"^pub (?:const )?fn (\w+)", re.MULTILINE)


def load(path: pathlib.Path) -> dict:
    """Return the TOML table of a file, or an empty table when the file is absent."""
    if not path.exists():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def lines_of(path: pathlib.Path) -> list[str]:
    """Return the lines of a text file without blank lines and `#` comment lines."""
    if not path.exists():
        return []
    text = path.read_text(encoding="utf-8").splitlines()
    return [x for x in text if x.strip() and not x.lstrip().startswith("#")]


def gap_names(root: pathlib.Path) -> dict[str, str]:
    """Return the gap list: name to reason."""
    out: dict[str, str] = {}
    for line in lines_of(root / "docs/missing-citations.txt"):
        name, _, reason = line.partition("\t")
        out[name.split("#", 1)[0].strip()] = reason.strip()
    return out


def public_functions(root: pathlib.Path) -> dict[str, str]:
    """Return the public free functions of the covered modules: name to module."""
    found: dict[str, str] = {}
    for line in lines_of(root / "docs/bibliography/modules.txt"):
        module = line.strip()
        path = root / "src" / f"{module}.rs"
        if path.exists():
            for name in FN.findall(path.read_text(encoding="utf-8")):
                found[name] = module
    return found


def source_text(root: pathlib.Path) -> str:
    """Return the text of all files in src/."""
    # Generated number forms inherit the citation of their plain function.
    return "\n".join(
        p.read_text(encoding="utf-8")
        for p in sorted((root / "src").rglob("*.rs"))
        if "generated" not in p.relative_to(root / "src").parts
        or p.relative_to(root / "src").as_posix() == "generated/uncertain_rest.rs"
    )


def section(root: pathlib.Path, method: str) -> str | None:
    """Return the text of the method section named by `docs/methods/<m>.md#<heading>`, or None."""
    path, _, heading = method.partition("#")
    file = root / path
    if not heading or not file.is_file():
        return None
    text = file.read_text(encoding="utf-8")
    parts = re.split(r"^## ", text, flags=re.MULTILINE)
    for part in parts[1:]:
        title, _, body = part.partition("\n")
        if title.strip().lower().replace(" ", "-") == heading:
            return body
    return None


def usable(ref: dict) -> bool:
    """Return True when a ref has a locator and a direct or via read."""
    loc = str(ref.get("locator", "")).strip()
    return bool(loc) and loc != "missing" and ref.get("read") in ("direct", "via")


def complete(root: pathlib.Path, funcs: dict, name: str, seen: frozenset = frozenset()) -> bool:
    """Return True when the function is complete by the rule of docs/bibliography/README.md."""
    entry = funcs.get(name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(root, funcs, str(entry.get("of", "")), seen | {name})
    body = section(root, str(entry.get("method", "")))
    if kind in ("definition", "derived"):
        word = "Definition" if kind == "definition" else "Derivation"
        return body is not None and word in body
    refs = entry.get("refs", [])
    return len(refs) > 0 and any(usable(r) for r in refs)


def spec_citations(root: pathlib.Path) -> list[tuple[str, list[str], str | None, str]]:
    """Return (spec file, functions, work key or None, read) for each citation of each spec."""
    found: list[tuple[str, list[str], str | None, str]] = []
    for path in sorted((root / "spec").glob("*.yaml")):
        text = path.read_text(encoding="utf-8")
        m = re.search(r"^functions: \[([^\]]*)\]", text, re.MULTILINE)
        c = re.search(r"^citations:\n(.*?)(?=^\S)", text, re.MULTILINE | re.DOTALL)
        if not (m and c):
            continue
        names = [n.strip() for n in m.group(1).split(",") if n.strip()]
        for block in re.split(r"^\s+- source:", c.group(1), flags=re.MULTILINE)[1:]:
            work = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            read = re.search(r"^\s+read:\s*(\S+)", block, re.MULTILINE)
            found.append(
                (
                    path.name,
                    names,
                    work.group(1) if work else None,
                    read.group(1) if read else "none",
                )
            )
    return found


def ref_faults(name: str, entry: dict, works: dict) -> list[str]:
    """Return the faults of the refs of one entry."""
    out: list[str] = []
    for ref in entry.get("refs", []):
        key = ref.get("work")
        if key not in works:
            out.append(
                f"{name}: ref names work {key!r} that is not in works.toml; write the work first"
            )
        if ref.get("read") not in READS:
            out.append(f"{name}: ref read must be direct, via or none")
        if ref.get("role") not in ROLES:
            out.append(f"{name}: ref role must be one of {sorted(ROLES)}")
        if ref.get("read") == "via" and ref.get("via") not in works:
            out.append(f"{name}: read via needs `via` = the key of the work that was read")
        if ref.get("read") in ("direct", "via") and not str(ref.get("locator", "")).strip():
            out.append(
                f"{name}: a direct or via ref needs a locator; write the page or equation read"
            )
    return out


def entry_faults(root: pathlib.Path, funcs: dict, works: dict, src: str) -> list[str]:
    """Return the faults of each entry of functions.toml."""
    out: list[str] = []
    for name, entry in sorted(funcs.items()):
        base = name.split("::")[-1]
        if base != "*" and not re.search(rf"\bfn {re.escape(base)}\b", src):
            out.append(f"{name}: no function of this name in src/; remove the entry")
        if entry.get("kind") not in KINDS:
            out.append(f"{name}: kind must be one of {sorted(KINDS)}")
        elif entry["kind"] == "same-as":
            if entry.get("of") not in funcs:
                out.append(f"{name}: same-as needs `of` = the name of an entry")
        else:
            if section(root, str(entry.get("method", ""))) is None:
                out.append(f"{name}: method heading is missing; write `## <heading>` in the file")
            out += ref_faults(name, entry, works)
    return out


def gap_faults(root: pathlib.Path, funcs: dict, public: dict[str, str]) -> list[str]:
    """Return the faults between the gap list, first-gaps.txt and the entries."""
    gaps = gap_names(root)
    first = {x.strip() for x in lines_of(root / "docs/bibliography/first-gaps.txt")}
    out: list[str] = []
    out += [
        f"{name}: public function of {module} with no entry in "
        f"docs/bibliography/functions.toml and not in the gap list; "
        f"write the entry and a section in docs/methods/{module}.md"
        for name, module in sorted(public.items())
        if name not in funcs and name not in gaps
    ]
    for name in sorted(funcs):
        done = complete(root, funcs, name)
        if done and name in gaps:
            out.append(f"{name}: is complete and is still in docs/missing-citations.txt; remove it")
        if not done and name not in gaps:
            out.append(
                f"{name}: is not complete; add `name<TAB>reason` to docs/missing-citations.txt"
            )
    for name, reason in sorted(gaps.items()):
        if name not in first:
            out.append(
                f"{name}: in the gap list and not in first-gaps.txt; the list only gets shorter"
            )
        if name not in funcs and name not in public:
            out.append(f"{name}: in the gap list and no entry or function of this name")
        if not reason:
            out.append(f"{name}: the gap line needs a reason after a tab")
    return out


def spec_faults(funcs: dict, works: dict, specs: list) -> list[str]:
    """Return the faults of the `work:` keys of the spec citations."""
    best: dict[tuple[str, str], int] = {}
    for fname, entry in funcs.items():
        for ref in entry.get("refs", []):
            k = (fname, ref.get("work"))
            best[k] = max(best.get(k, 0), READS.get(ref.get("read"), 0))
    out: list[str] = []
    for spec, names, key, read in specs:
        if key is None:
            continue
        if key not in works:
            out.append(f"spec/{spec}: citation names work {key!r} that is not in works.toml")
            continue
        out.extend(
            f"spec/{spec}: read {read} for {f} is more than the register says; lower it"
            for f in names
            if READS.get(read, 0) > best.get((f, key), 0)
        )
    return out


def faults(root: pathlib.Path) -> list[str]:
    """Return one line for each fault of the register."""
    works = load(root / "docs/bibliography/works.toml")
    funcs = load(root / "docs/bibliography/functions.toml")
    out = gap_faults(root, funcs, public_functions(root))
    out += entry_faults(root, funcs, works, source_text(root))
    out += spec_faults(funcs, works, spec_citations(root))
    return out


def bib_key(key: str) -> str:
    """Return a BibTeX-safe key."""
    return re.sub(r"[^A-Za-z0-9_:-]", "_", key)


def bib_entry(key: str, w: dict) -> str:
    """Return the BibTeX entry of one work."""
    kinds = {"paper": "article", "book": "book", "report": "techreport"}
    kind = kinds.get(str(w.get("kind", "")), "misc")
    pairs = [
        ("author", " and ".join(w.get("authors", []))),
        ("title", w.get("title", "")),
        ("year", str(w.get("year", ""))),
        ("journal", w.get("container", "")),
        ("volume", str(w.get("volume", ""))),
        ("pages", str(w.get("pages", ""))),
        ("publisher", w.get("publisher", "")),
        ("doi", w.get("doi", "")),
        ("url", w.get("url", "")),
    ]
    body = ",\n".join(f"  {k} = {{{v}}}" for k, v in pairs if v)
    return f"@{kind}{{{bib_key(key)},\n{body}\n}}\n"


def rendered(works: dict, funcs: dict) -> dict[str, str]:
    """Return the generated files: path to text."""
    bib: list[str] = []
    page = [
        "# Bibliography",
        "",
        "Each work that a function names, the functions that use it and what was read.",
        "",
    ]
    users: dict[str, list[tuple[str, str]]] = {}
    for fname, entry in sorted(funcs.items()):
        for ref in entry.get("refs", []):
            users.setdefault(ref.get("work", ""), []).append((fname, ref.get("read", "none")))
    for key, w in sorted(works.items()):
        bib.append(bib_entry(key, w))
        authors = ", ".join(w.get("authors", []))
        page += [
            f"## {w.get('title', key)} ({w.get('year', '')})",
            "",
            f"Authors: {authors}. Kind: {w.get('kind', '')}. Checked: {w.get('checked', 'no')}.",
            "",
        ]
        page += [f"- `{fname}`: {PLAIN.get(read, read)}" for fname, read in users.get(key, [])]
        page.append("")
    return {
        "docs/bibliography/works.bib": "\n".join(bib),
        "docs/pages/bibliography.md": "\n".join(page),
    }


def write(root: pathlib.Path) -> None:
    """Write the generated files; they are not in git, so no check compares them."""
    works = load(root / "docs/bibliography/works.toml")
    funcs = load(root / "docs/bibliography/functions.toml")
    for rel, text in rendered(works, funcs).items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding="utf-8")


def main(argv: list[str]) -> int:
    """Run the command; return the exit code."""
    root = pathlib.Path(__file__).resolve().parent.parent
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1]).resolve()
    if "--write" in argv:
        write(root)
        return 0
    write(root)
    found = faults(root)
    for line in found:
        sys.stdout.write(line + "\n")
    if found:
        return 1
    sys.stdout.write("bibliography ok\n")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
