#!/usr/bin/env python3
"""Check the vendored copy of ricemath-core against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT names one file. A missing, extra, changed or
linked file is an error, and the message names the file.
"""
import hashlib
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def check(folder):
    """Return a list of error texts for the folder."""
    errors = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: SNAPSHOT is missing"]
    listed = {}
    with open(snap, encoding="utf-8") as f:
        for line in f:
            parts = line.rstrip("\n").split(" ", 2)
            if parts[0] == "file" and len(parts) == 3:
                digest, name = parts[1].split(" ")[0], parts[2]
                listed[name] = digest
    for name, digest in sorted(listed.items()):
        path = os.path.join(folder, name)
        if os.path.islink(path):
            errors.append(f"{name}: is a link")
        elif not os.path.isfile(path):
            errors.append(f"{name}: is missing")
        else:
            with open(path, "rb") as f:
                if hashlib.sha256(f.read()).hexdigest() != digest:
                    errors.append(f"{name}: is changed")
    for dirpath, dirnames, filenames in os.walk(folder):
        for entry in dirnames + filenames:
            full = os.path.join(dirpath, entry)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                if not any(e.startswith(rel + ":") for e in errors):
                    errors.append(f"{rel}: is a link")
            elif os.path.isfile(full) and rel != "SNAPSHOT" and rel not in listed:
                errors.append(f"{rel}: is not in SNAPSHOT")
    return errors


def self_test():
    """Change, remove, add and link a file in copies below target/; each must fail."""
    base = os.path.join(ROOT, "target", "core-snapshot-selftest")
    if os.path.isdir(base):
        shutil.rmtree(base)
    os.makedirs(base)
    ok = True
    cases = ("change", "remove", "extra", "link")
    for case in cases:
        copy = os.path.join(base, case)
        shutil.copytree(DEFAULT, copy)
        target = os.path.join(copy, "src", "rules.rs")
        if case == "change":
            with open(target, "ab") as f:
                f.write(b"x")
        elif case == "remove":
            os.remove(target)
        elif case == "extra":
            with open(os.path.join(copy, "src", "extra.rs"), "w", encoding="utf-8") as f:
                f.write("\n")
        else:
            os.remove(target)
            os.symlink(os.path.join(copy, "src", "lib.rs"), target)
        errors = check(copy)
        if not any("rules.rs" in e or "extra.rs" in e for e in errors):
            print(f"self-test: case {case} was not found")
            ok = False
    if check(DEFAULT):
        print("self-test: the real folder is not clean")
        ok = False
    shutil.rmtree(base)
    return ok


def main(argv):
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
