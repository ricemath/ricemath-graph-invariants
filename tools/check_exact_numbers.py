# Exact numbers use integer fractions; cited marks data, exact-ok marks limits or constant tables.
"""Check Rust decimal literals without rounding their decimal values."""

from __future__ import annotations

import re
import sys
from fractions import Fraction
from itertools import groupby
from pathlib import Path
from typing import TYPE_CHECKING, NamedTuple

if TYPE_CHECKING:
    from collections.abc import Iterator

NUMBER = re.compile(
    r"(?:0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+)(?:[iu]\d+|usize|isize)?"
    r"|[0-9][0-9_]*(?:\.(?![.A-Za-z_])[0-9_]*)?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:_?(?:f32|f64|[iu]\d+|usize|isize))?"
)
RAW = re.compile(r'(?:br|cr|r)(#{0,255})"')
QUOTED = re.compile(r'''(?:b|c)?"(?:\\[\s\S]|[^"\\])*"''')
CHAR = re.compile(r"(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'")
WORD = re.compile(r"[^\W\d]\w*")


class Token(NamedTuple):
    """A Rust token and its one-based source line."""

    kind: str
    text: str
    line: int


def block_end(text: str, start: int) -> int:
    """Skip a Rust block comment, including any nested comments."""
    depth = 1
    position = start + 2
    while position < len(text) and depth:
        pair = text[position : position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def hidden_end(text: str, start: int) -> int | None:
    """Find the end of a comment, string or character, but not a lifetime."""
    if text.startswith("/*", start):
        return block_end(text, start)
    if match := RAW.match(text, start):
        delimiter = '"' + match[1]
        end = text.find(delimiter, match.end())
        return len(text) if end < 0 else end + len(delimiter)
    for pattern in (QUOTED, CHAR):
        if match := pattern.match(text, start):
            return match.end()
    return None


def tokens(text: str) -> Iterator[Token]:
    """Read code tokens and line comments, stopping before test-only code."""
    position = 0
    line = 1
    while position < len(text):
        end = token_end(text, position)
        fragment = text[position:end]
        line_start = text.rfind("\n", 0, position) + 1
        if fragment.strip() == "#[cfg(test)]" and not text[line_start:position].strip():
            return
        if fragment.startswith("//"):
            yield Token("comment", fragment[2:].strip(), line)
        elif fragment[0].isdigit():
            yield Token("number", fragment, line)
        line += fragment.count("\n")
        position = end


def token_end(text: str, start: int) -> int:
    """Find one lexical unit without treating tuple fields as decimals."""
    if text.startswith(("//", "#[cfg(test)]"), start):
        end = text.find("\n", start)
        end = len(text) if end < 0 else end
        if text.startswith("//", start) or text[start:end].strip() == "#[cfg(test)]":
            return end
    if end := hidden_end(text, start):
        return end
    if text.startswith("..", start):
        return start + 2
    if text[start] == ".":
        match = re.match(r"\.[0-9_]+", text[start:])
        return start + len(match[0]) if match else start + 1
    for pattern in (NUMBER, WORD):
        if match := pattern.match(text, start):
            return match.end()
    return start + 1


def is_exact(literal: str) -> bool:
    """Test a decimal's reduced denominator with integer arithmetic only."""
    if literal.lower().startswith(("0x", "0o", "0b")):
        return True
    value = re.sub(r"(?:f32|f64|[iu]\d+|usize|isize)$", "", literal).replace("_", "")
    denominator = Fraction(value).denominator
    return denominator & (denominator - 1) == 0


def read_mark(comment: str) -> tuple[str, str] | None:
    """Recognize only marks at the beginning of a line comment."""
    match = re.match(r"(cited|exact-ok)(-begin)?:\s*(.*)$", comment)
    if match:
        return match[1] + (match[2] or ""), match[3].strip()
    if comment in {"cited-end", "exact-ok-end"}:
        return comment, "end"
    return None


def check_text(text: str, path: str) -> list[str]:
    """Return exact-number diagnostics for in-memory Rust source."""
    errors: list[str] = []
    active: set[str] = set()
    for line, items in groupby(tokens(text), key=lambda token: token.line):
        group = list(items)
        marked = False
        for token in group:
            mark = read_mark(token.text) if token.kind == "comment" else None
            if mark:
                kind, reason = mark
                if not reason:
                    errors.append(f"{path}:{line}: empty {kind} mark; provide text after the colon")
                elif kind.endswith("-begin"):
                    active.add(kind.removesuffix("-begin"))
                elif kind.endswith("-end"):
                    active.discard(kind.removesuffix("-end"))
                else:
                    marked = True
        errors.extend(
            f"{path}:{line}: literal {token.text} is not exact; use a fraction or mark"
            for token in group
            if token.kind == "number" and not (marked or active or is_exact(token.text))
        )
    return errors


def self_test() -> None:
    """Exercise each required Rust spelling and annotation in memory."""
    expected = "sample.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    assert check_text("fn f() {\n0.3333333333333333;\n}", "sample.rs") == [expected]
    for source in passing_cases():
        assert not check_text(source, "sample.rs"), source
    for source in failing_cases():
        assert check_text(source, "sample.rs"), source
    for literal in (
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
    ):
        diagnostic = f"sample.rs:2: literal {literal} is not exact; use a fraction or mark"
        assert check_text(f"/* line one\nline two */ {literal};", "sample.rs") == [diagnostic]
    print("check_exact_numbers self-test: ok")


def passing_cases() -> tuple[str, ...]:
    """List valid numbers, marks and lexical contexts independently."""
    return (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1',
        '"0.1"',
        "// 0.1",
        "/* 0.1 /* 0.2 */ 0.3 */",
        'r#"0.3"#',
        '/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "  #[cfg(test)]  \r\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "'x'; '\\''; '\\u{0030}'; b'0'; b\"0.1\"; br##\"0.1\"##",
        'r###"0.1\n#[cfg(test)]\n0.2"###; 1.0',
        "/* #[cfg(test)] */ 1.0",
        "1usize; 7i128; 0xff_u8; 1.; 1..=2; pair.0.1; 0.000_976_562_5",
    )


def failing_cases() -> tuple[str, ...]:
    """List forbidden decimals and ineffective or empty marks."""
    return (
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
        "// exact-ok-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin: formula\n0.3\n// exact-ok-end\n0.3",
        '"#[cfg(test)]"; 0.1',
        "/* #[cfg(test)] */ 0.1",
        "1; #[cfg(test)]\n0.1",
        "#[cfg(test)] const X: f64 = 0.1;",
        "1; #[cfg(test)] 0.1;",
        '"// cited: not a comment"; 0.1',
        "/* // cited: not a line comment */ 0.1",
        'r#"// cited-begin: not a comment"#; 0.1',
        '"0.1"; 0.3',
        "/* 0.1 /* 0.2 */ 0.3 */ 0.1",
        'r#"0.3"#; 0.1',
        "// 0.1\n0.1",
        "fn f<'a>(x: &'a f64) { 0.1; }",
        "1..2; 0.1; 1.max(2)",
    )


def check_scope() -> list[str]:
    """Check every listed path, rejecting missing files rather than skipping them."""
    errors: list[str] = []
    for name in Path("tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = Path(name)
        if not path.is_file():
            errors.append(f"{name}: not a file")
        else:
            errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    return errors


def main() -> int:
    """Run the in-memory tests or validate the configured source scope."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if sys.argv[1:]:
        print("usage: check_exact_numbers.py [--self-test]", file=sys.stderr)
        return 1
    try:
        errors = check_scope()
    except OSError as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
