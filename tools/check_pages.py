"""Checks the user pages (standard library only). Run `--self-test` to test the checker."""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-graph-invariants/blob/main/"
RAW = (
    "Rust=README.md;Go=go/README.md;Python=python/README.md;"
    "JavaScript and TypeScript=wasm/js/README.md;C=docs/c-api.md;"
    "R=r/README.md;Perl=docs/perl.md;Java=java/README.md;"
    "Ada=docs/ada.md;COBOL=cobol/README.md;"
    "Kotlin=kotlin/README.md;"
    "Fortran=fortran/README.md;MATLAB and Octave=docs/matlab.md;"
    "C# and .NET=csharp/README.md;Excel=docs/excel.md;"
    "PHP=php/README.md;Swift=swift/README.md;"
    "Visual Basic=vb/README.md"
)
LINKS = RAW.split(";")
LANGS = "**Languages:** " + " | ".join(
    f"[{k}]({BASE}{v})" for k, v in (x.split("=") for x in LINKS)
)
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    "<!-- user-page -->"
)
MARKER = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
BANNED = (
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
)
SPECIAL = ("functions.md", "under-construction.md", "bibliography.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", re.DOTALL)
HEAD = re.compile(r"^###[ \t]+(.+?)[ \t]*$", re.MULTILINE)
NOT_IN = re.compile(r"^Not in this language:[ \t]*(.+)$", re.MULTILINE)
ABSENT = re.compile(
    r"not (?:yet )?(?:on|in) (?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b", re.IGNORECASE
)
USE = re.compile(r"^pub use (\w+)::(\{[^}]*\}|\w+);", re.MULTILINE | re.DOTALL)


def norm(name: str) -> str:
    """Compare names without case, without `_`, without backticks and `()`."""
    return re.sub(r"[_`()\s]|^.*::", "", name).lower()


def keys(name: str) -> set[str]:
    """Give the name keys, with and without a `New` prefix."""
    n = norm(name)
    return {n, n[3:]} if n.startswith("new") else {n}


def root_functions(lib_text: str) -> list[str]:
    """Give the names of the public functions that the crate root re-exports."""
    found = []
    for m in USE.finditer(lib_text):
        for raw in m.group(2).strip("{}").split(","):
            item = raw.strip()
            if item and item[0].islower():
                found.append(item)
    return found


def sections(text: str) -> dict[str, str | None]:
    """Map each `###` header to its In plain words paragraph (or None)."""
    parts = HEAD.split(text)
    out = {}
    for title, raw in zip(parts[1::2], parts[2::2], strict=False):
        body = re.split(r"^##[ \t]", raw, flags=re.MULTILINE)[0]
        m = PLAIN.search(body)
        out[title] = " ".join(m.group(1).split()) if m else None
    return out


def check_functions(text: str, fns: list[str]) -> list[str]:
    """Each root function has a header and a plain-words paragraph."""
    found = {k: v for t, v in sections(text).items() for k in keys(t)}
    errors = []
    for fn in fns:
        if norm(fn) not in found:
            errors.append(f"functions.md: no ### header for {fn}")
        elif not found[norm(fn)]:
            errors.append(f"functions.md: no In plain words paragraph for {fn}")
    return errors


FENCE = re.compile(r"^\s*`{3,}(.*)$")


def check_fences(name: str, text: str) -> list[str]:
    """Each block closes with a bare fence line; no fence opens in a block; no open end."""
    errors = []
    opened = None
    for no, line in enumerate(text.split("\n"), 1):
        m = FENCE.match(line)
        if not m:
            continue
        rest = m.group(1).strip()
        if opened is None:
            opened = no
        elif rest:
            errors.append(
                f"{name}:{no}: fence with text inside the block opened at line {opened}",
            )
            opened = None
        else:
            opened = None
    if opened is not None:
        errors.append(
            f"{name}:{opened}: the code block does not close (page ends in an open block)",
        )
    return errors


def check_common(name: str, text: str) -> list[str]:
    """Check the Languages line, the footer, the release notes and banned text."""
    errors = []
    if LANGS not in text:
        errors.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{name}: the footer is missing or changed")
    if Path(name).name not in SPECIAL and "\n## Release notes" not in "\n" + text:
        errors.append(f"{name}: ## Release notes is missing")
    body = text.rsplit("\n## Technical notes", 1)[0]
    errors += [f"{name}: banned text '{b}'" for b in BANNED if b in body]
    errors += [f"{name}: registry absence '{m.group(0)}' (write the install command instead)"
               for m in ABSENT.finditer(body)]
    return errors


def check_page(name: str, text: str, ref: dict, fns: list) -> list[str]:
    """Check one page. Give a list of faults; no marker gives no fault."""
    if MARKER not in text:
        return []
    errors = check_common(name, text)
    if Path(name).name in SPECIAL or PREP in text:
        return errors
    refs = {k: v for t, v in ref.items() for k in keys(t)}
    documented = set()
    for title, para in sections(text).items():
        hit = [k for k in keys(title) if k in refs]
        if hit:
            documented.add(hit[0])
            if para != refs[hit[0]]:
                errors.append(
                    f"{name}: the In plain words paragraph of {title} differs from functions.md",
                )
    skipped = set()
    for line in NOT_IN.findall(text):
        for item in re.split(r"[,\s]+", line.strip()):
            skipped |= keys(item)
    errors += [
        f"{name}: no section for {fn}"
        for fn in fns
        if norm(fn) not in documented and norm(fn) not in skipped
    ]
    return errors


def run() -> int:
    """Check all pages and print the faults."""
    fns = root_functions((ROOT / "src/lib.rs").read_text())
    ftext = (ROOT / "docs/pages/functions.md").read_text()
    errors = check_functions(ftext, fns)
    ref = sections(ftext)
    names = ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md")
    names += ("fortran/README.md", "java/README.md", "csharp/README.md", "cobol/README.md")
    names += ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
    paths = [ROOT / p for p in names]
    paths += sorted((ROOT / "docs").glob("*.md")) + sorted((ROOT / "docs/pages").glob("*.md"))
    for p in paths:
        if p.is_file():
            rel = str(p.relative_to(ROOT))
            errors += check_fences(rel, p.read_text())
            errors += check_page(rel, p.read_text(), ref, fns)
    for e in errors:
        print("check_pages:", e)
    print(f"check_pages: {len(fns)} functions, {len(errors)} faults")
    return 1 if errors else 0


def self_test() -> int:
    """Test the checker on small pages."""
    fns = ["rafter_length", "roof_area"]
    ref_text = (
        "### rafter_length\n\n**In plain words:** Cuts a rafter.\n\n**Inputs:** x\n\n"
        "### roof_area\n\n**In plain words:** Gives the area.\n"
    )
    ref = sections(ref_text)
    assert not check_functions(ref_text, fns)
    assert check_functions("### rafter_length\n\n**In plain words:** A.\n", fns)
    no_plain = "### rafter_length\n\nx\n\n### roof_area\n\n**In plain words:** B.\n"
    assert check_functions(no_plain, fns)
    good = (
        f"{MARKER}\n{LANGS}\n## Release notes\n### RafterLength\n\n"
        "**In plain words:** Cuts a   rafter.\n\n"
        "### rafterLength2\n\n### roof_area\n\n**In plain words:** Gives the area.\n\n"
        f"{FOOTER}\n"
    )
    assert not check_page("p.md", good, ref, fns), check_page("p.md", good, ref, fns)
    assert not check_page("p.md", good.replace(MARKER, ""), ref, fns)
    go = good.replace("### RafterLength", "### NewRafterLength")
    assert not check_page("go.md", go, ref, fns)
    cases = {
        "missing function": good.replace("### roof_area", "### other"),
        "changed plain words": good.replace("Gives the area.", "Gives area."),
        "missing footer": good.replace(FOOTER, ""),
        "missing languages": good.replace(LANGS, ""),
        "no release notes": good.replace("## Release notes", "## Notes"),
        "banned text": good + "\nSee PLAN.md\n",
    }
    for label, text in cases.items():
        assert check_page("p.md", text, ref, fns), label
    assert not check_page("p.md", good + "\n## Technical notes\nPLAN.md\n", ref, fns)
    absent = good + "\nThe package is not on NuGet yet.\n"
    errors = check_page("vb/README.md", absent, ref, fns)
    assert any("vb/README.md" in e and "NuGet" in e for e in errors), errors
    assert check_page("p.md", good + "\nNot in PyPI today.\n", ref, fns)
    assert not check_page("p.md", good + "\nWhen it is in NuGet, run it.\n", ref, fns)
    skip = good.replace("### roof_area", "### other") + "\nNot in this language: RoofArea\n"
    assert not check_page("p.md", skip, ref, fns)
    prep = good.replace(MARKER, f"{MARKER}\n{PREP}", 1).replace("### roof_area", "### other")
    assert not check_page("p.md", prep, ref, fns), "in preparation page"
    assert check_page("p.md", prep.replace(PREP, ""), ref, fns), "page without the line"
    assert check_page("p.md", prep.replace(FOOTER, ""), ref, fns), "prep page needs footer"
    good_fence = "Text.\n\n```matlab\nx = 1;\n```\n\n```text\n1\n```\n\nEnd.\n"
    assert not check_fences("g.md", good_fence), "good fences"
    assert check_fences("u.md", "```text\n1\n"), "block does not close at end"
    assert check_fences("t.md", "```text\n1\n``` extra\n"), "closing fence with text"
    assert check_fences("o.md", "```text\n1\n```text\n2\n```\n"), "fence opens inside a block"
    lib = "pub use error::Error;\npub use a::{f_one, Type, f_two};\n"
    assert root_functions(lib) == ["f_one", "f_two"]
    print("check_pages: self-test passed")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv[1:] else run())
