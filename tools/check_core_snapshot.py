"""Check the vendored copy of ricemath-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT names one file. A missing, extra, changed or
linked file is an error, and the message names the file.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_listed(snap: Path) -> dict[str, str]:
    """Return {path: sha256} from the SNAPSHOT lines."""
    listed = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] == "file" and len(parts) == 3:
            listed[parts[2]] = parts[1]
    return listed


def check_listed(folder: Path, listed: dict[str, str]) -> list[str]:
    """Check each listed file: link, missing or changed."""
    errors = []
    for name, digest in sorted(listed.items()):
        path = folder / name
        if path.is_symlink():
            errors.append(f"{name}: is a link")
        elif not path.is_file():
            errors.append(f"{name}: is missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            errors.append(f"{name}: is changed")
    return errors


def check_extra(folder: Path, listed: dict[str, str], known: list[str]) -> list[str]:
    """Find links and files that SNAPSHOT does not list."""
    errors = []
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if full.is_symlink():
            if not any(e.startswith(rel + ":") for e in known):
                errors.append(f"{rel}: is a link")
        elif full.is_file() and rel != "SNAPSHOT" and rel not in listed:
            errors.append(f"{rel}: is not in SNAPSHOT")
    return errors


def check(folder: str | Path) -> list[str]:
    """Return a list of error texts for the folder."""
    folder = Path(folder)
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    listed = read_listed(snap)
    errors = check_listed(folder, listed)
    return errors + check_extra(folder, listed, errors)


def damage(case: str, copy: Path) -> None:
    """Apply one kind of damage to a copy."""
    target = copy / "src" / "rules.rs"
    if case == "change":
        with target.open("ab") as f:
            f.write(b"x")
    elif case == "remove":
        target.unlink()
    elif case == "extra":
        (copy / "src" / "extra.rs").write_text("\n", encoding="utf-8")
    else:
        target.unlink()
        target.symlink_to(copy / "src" / "lib.rs")


def self_test() -> bool:
    """Change, remove, add and link a file in copies below target/; each must fail."""
    base = ROOT / "target" / "core-snapshot-selftest"
    if base.is_dir():
        shutil.rmtree(base)
    base.mkdir(parents=True)
    ok = True
    for case in ("change", "remove", "extra", "link"):
        copy = base / case
        shutil.copytree(DEFAULT, copy)
        damage(case, copy)
        errors = check(copy)
        if not any("rules.rs" in e or "extra.rs" in e for e in errors):
            print(f"self-test: case {case} was not found")
            ok = False
    if check(DEFAULT):
        print("self-test: the real folder is not clean")
        ok = False
    shutil.rmtree(base)
    return ok


def main(argv: list[str]) -> int:
    """Run the check or the self-test; return the exit code."""
    if argv[1:] == ["--self-test"]:
        if self_test():
            print("check_core_snapshot: self-test ok")
            return 0
        return 1
    folder = argv[1] if len(argv) > 1 else DEFAULT
    errors = check(folder)
    for e in errors:
        print(f"check_core_snapshot: {e}")
    if errors:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
