"""Checks the user pages (standard library only). Run `--self-test` to test the checker."""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANGS = "**Languages:** [Rust](https://github.com/ricemath/ricemath-graph-invariants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-graph-invariants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-graph-invariants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-graph-invariants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-graph-invariants/blob/main/docs/pages/under-construction.md#vb)"
FOOTER = """---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-graph-invariants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->"""
MARKER = "<!-- user-page -->"
BANNED = ("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap")
SPECIAL = ("functions.md", "under-construction.md")
PLAIN = re.compile(r"\*\*In plain words:\*\*[ \t]*(.*?)(?:\n[ \t]*\n|\Z)", re.DOTALL)
HEAD = re.compile(r"^###[ \t]+(.+?)[ \t]*$", re.MULTILINE)
NOT_IN = re.compile(r"^Not in this language:[ \t]*(.+)$", re.MULTILINE)
USE = re.compile(r"^pub use (\w+)::(\{[^}]*\}|\w+);", re.MULTILINE | re.DOTALL)


def norm(name):
    """Compares names without case, without `_`, without backticks and `()`."""
    return re.sub(r"[_`()\s]|^.*::", "", name).lower()


def keys(name):
    n = norm(name)
    return {n, n[3:]} if n.startswith("new") else {n}


def root_functions(lib_text):
    """Gives the names of the public functions that the crate root re-exports."""
    found = []
    for m in USE.finditer(lib_text):
        for item in m.group(2).strip("{}").split(","):
            item = item.strip()
            if item and item[0].islower():
                found.append(item)
    return found


def sections(text):
    """Maps each `###` header to its In plain words paragraph (or None)."""
    parts = HEAD.split(text)
    out = {}
    for title, body in zip(parts[1::2], parts[2::2]):
        body = re.split(r"^##[ \t]", body, flags=re.MULTILINEULTILINE)[0]
        m = PLAIN.search(body)
        out[title] = " ".join(m.group(1).split()) if m else None
    return out


def check_functions(text, fns):
    """Each root function has a header and a plain-words paragraph."""
    found = {k: v for t, v in sections(text).items() for k in keys(t)}
    errors = []
    for fn in fns:
        if norm(fn) not in found:
            errors.append(f"functions.md: no ### header for {fn}")
        elif not found[norm(fn)]:
            errors.append(f"functions.md: no In plain words paragraph for {fn}")
    return errors


def check_common(name, text):
    """Checks the Languages line, the footer, the release notes and banned text."""
    errors = []
    if LANGS not in text:
        errors.append(f"{name}: the Languages line is missing or changed")
    if FOOTER not in text:
        errors.append(f"{name}: the footer is missing or changed")
    if Path(name).name not in SPECIAL and "\n## Release notes" not in "\n" + text:
        errors.append(f"{name}: ## Release notes is missing")
    body = text.rsplit("\n## Technical notes", 1)[0]
    errors += [f"{name}: banned text '{b}'" for b in BANNED if b in body]
    return errors


def check_page(name, text, ref, fns):
    """Checks one page. Gives a list of faults; no marker gives no fault."""
    if MARKER not in text:
        return []
    errors = check_common(name, text)
    if Path(name).name in SPECIAL:
        return errors
    refs = {k: v for t, v in ref.items() for k in keys(t)}
    documented = set()
    for title, para in sections(text).items():
        hit = [k for k in keys(title) if k in refs]
        if hit:
            documented.add(hit[0])
            if para != refs[hit[0]]:
                errors.append(f"{name}: the In plain words paragraph of {title} differs from functions.md")
    skipped = set()
    for line in NOT_IN.findall(text):
        for item in re.split(r"[,\s]+", line.strip()):
            skipped |= keys(item)
    errors += [f"{name}: no section for {fn}" for fn in fns
               if norm(fn) not in documented and norm(fn) not in skipped]
    return errors


def run():
    fns = root_functions((ROOT / "src/lib.rs").read_text())
    ftext = (ROOT / "docs/pages/functions.md").read_text()
    errors = check_functions(ftext, fns)
    ref = sections(ftext)
    paths = [ROOT / p for p in ("README.md", "python/README.md", "wasm/js/README.md", "go/README.md")]
    paths += sorted((ROOT / "docs").glob("*.md")) + sorted((ROOT / "docs/pages").glob("*.md"))
    for p in paths:
        if p.is_file():
            errors += check_page(str(p.relative_to(ROOT)), p.read_text(), ref, fns)
    for e in errors:
        print("check_pages:", e)
    print(f"check_pages: {len(fns)} functions, {len(errors)} faults")
    return 1 if errors else 0


def self_test():
    fns = ["rafter_length", "roof_area"]
    ref_text = "### rafter_length\n\n**In plain words:** Cuts a rafter.\n\n**Inputs:** x\n\n### roof_area\n\n**In plain words:** Gives the area.\n"
    ref = sections(ref_text)
    assert check_functions(ref_text, fns) == []
    assert check_functions("### rafter_length\n\n**In plain words:** A.\n", fns)
    assert check_functions("### rafter_length\n\nx\n\n### roof_area\n\n**In plain words:** B.\n", fns)
    good = (f"{MARKER}\n{LANGS}\n## Release notes\n### RafterLength\n\n**In plain words:** Cuts a   rafter.\n\n"
            f"### rafterLength2\n\n### roof_area\n\n**In plain words:** Gives the area.\n\n{FOOTER}\n")
    assert check_page("p.md", good, ref, fns) == [], check_page("p.md", good, ref, fns)
    assert check_page("p.md", good.replace(MARKER, ""), ref, fns) == []
    go = good.replace("### RafterLength", "### NewRafterLength")
    assert check_page("go.md", go, ref, fns) == []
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
    skip = good.replace("### roof_area", "### other") + "\nNot in this language: RoofArea\n"
    assert check_page("p.md", skip, ref, fns) == []
    assert root_functions("pub use error::Error;\npub use a::{f_one, Type, f_two};\n") == ["f_one", "f_two"]
    print("check_pages: self-test passed")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv[1:] else run())
