# Exact numbers: integer ratios, one rounding; cited marks measurements, exact-ok marks limits.
# Use cited[-begin/-end] for sources; exact-ok[-begin/-end] for limits or constant tables.
"""Check Rust decimal tokens without rounding their decimal values to binary floats."""

import argparse
import re
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TOKEN = re.compile(
    r'(?P<raw>(?:br|cr|r)(?P<hash>\#*)"[\s\S]*?"(?P=hash))'
    r'|(?P<string>(?:b|c)?"(?:\\[\s\S]|[^"\\])*")'
    r"|(?P<char>b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])')"
    r"|(?P<block>/\*)|(?P<comment>//[^\n]*)"
    r"|(?P<ident>[^\W\d]\w*)"
    r"|(?P<number>0[xob][0-9a-fA-F_]+(?:[iu](?:8|16|32|64|128|size))?"
    r"|[0-9][0-9_]*(?:\.(?![.\w])|\.[0-9][0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:_?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size)))?)"
    r"|(?P<other>\.\.=|\.\.|\S)",
)


def block_end(text: str, start: int) -> int:
    """Find the end of a possibly nested block comment."""
    depth = 1
    cursor = start + 2
    while depth and cursor < len(text):
        pair = text[cursor : cursor + 2]
        if pair in {"/*", "*/"}:
            depth += 1 if pair == "/*" else -1
            cursor += 2
        else:
            cursor += 1
    return cursor


def lex(text: str) -> tuple[str, dict[int, str], dict[int, list[str]]]:
    """Mask comments and quoted tokens, preserving line positions and number tokens."""
    code = list(text)
    comments: dict[int, str] = {}
    numbers: dict[int, list[str]] = {}
    cursor, line = 0, 1
    previous = ""
    while match := TOKEN.search(text, cursor):
        line += text[cursor : match.start()].count("\n")
        kind = match.lastgroup
        end = block_end(text, match.start()) if kind == "block" else match.end()
        value = text[match.start() : end]
        if kind in {"raw", "string", "char", "block", "comment"}:
            if kind == "comment":
                comments[line] = value[2:].strip()
            code[match.start() : end] = ["\n" if c == "\n" else " " for c in value]
        else:
            if kind == "number" and previous != ".":
                numbers.setdefault(line, []).append(value)
            previous = value
        line += value.count("\n")
        cursor = end
    return "".join(code), comments, numbers


def is_inexact(literal: str) -> bool:
    """Test the exact decimal rational's denominator without binary rounding."""
    if literal.startswith(("0x", "0o", "0b")):
        return False
    value = re.sub(r"_?(?:f(?:32|64)|[iu](?:8|16|32|64|128|size))$", "", literal)
    if not any(c in value for c in ".eE") and not re.search(r"f(?:32|64)$", literal):
        return False
    denominator = Fraction(value.replace("_", "")).denominator
    return bool(denominator & (denominator - 1))


def mark(comment: str) -> tuple[str, str]:
    """Recognize only a directive at the start of a real line comment."""
    directive, separator, reason = comment.partition(":")
    if separator and directive in {"cited", "exact-ok", "cited-begin", "exact-ok-begin"}:
        return directive, reason.strip()
    if comment in {"cited-end", "exact-ok-end"}:
        return comment, "end"
    return "", ""


def check_text(text: str, path: str) -> list[str]:
    """Return exact-number diagnostics for Rust source text."""
    code, comments, numbers = lex(text)
    errors: list[str] = []
    active: set[str] = set()
    for line, content in enumerate(code.splitlines(), 1):
        if content.strip() == "#[cfg(test)]":
            break
        directive, reason = mark(comments.get(line, ""))
        if directive and not reason:
            errors.append(f"{path}:{line}: empty {directive} mark")
        elif directive.endswith("-begin"):
            active.add(directive.removesuffix("-begin"))
        elif directive.endswith("-end"):
            active.discard(directive.removesuffix("-end"))
        allowed = bool(active) or (directive in {"cited", "exact-ok"} and bool(reason))
        errors.extend(
            f"{path}:{line}: literal {literal} is not exact; use a fraction or mark"
            for literal in numbers.get(line, [])
            if is_inexact(literal) and not allowed
        )
    return errors


def self_test() -> None:
    """Exercise the required passing and failing Rust forms in memory."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.2 */ 0.3 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\n'; '\\u{0030}'; b'0'; 0.125_f64; 0.5f32",
        'r###"0.1 /* // cited: */"###; br#"0.2"#; b"0.3"; c"0.4"',
        '"escaped \\" 0.1"; /* outer\n/* inner */ 0.2 */ 0.5',
        "// #[cfg(test)]\n0.125",
        "// cited-begin: x\n0.1\n// cited-end\n0.125",
        "// exact-ok-begin: table formula\n0.1\n// exact-ok-end\n0.125",
        "// cited-begin: x\n// exact-ok-begin: table formula\n// cited-end\n0.1",
        "1..2.0; 1..=2.0; 0.5..1.0; pair.0..1.0",
    )
    failures = (
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: x\n0.2\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// exact-ok-begin: table formula\n0.1\n// exact-ok-end\n0.2",
        "1..0.1",
        "1..=0.1",
        "0.5..0.1",
        "pair.0..0.1",
        '"// cited: x"; 0.1',
        'r#"#[cfg(test)]"#;\n0.1',
        "/* #[cfg(test)] */\n0.1",
        "'x'; 0.1",
        "/* outer\n/* inner */ // cited: x */ 0.1",
    )
    for text in passes:
        assert not check_text(text, "case.rs"), text
    for text in failures:
        assert check_text(text, "case.rs"), text
    assert check_text("\n0.3333333333333333", "case.rs") == [
        "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_scope(root: Path) -> list[str]:
    """Check each scope path, reporting absent files as errors."""
    errors: list[str] = []
    for name in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name:
            continue
        path = root / name
        if not path.is_file():
            errors.append(f"{name}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the memory suite or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except OSError as error:
        print(f"check_exact_numbers: {error}")
        return 1
    if errors:
        print("\n".join(errors))
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
